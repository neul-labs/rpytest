//! Ask pytest itself to collect tests.
//!
//! Used for files whose test IDs static collection cannot be sure of (see
//! `collector.rs`). A small plugin records every collected item's node ID,
//! line and marker names after pytest's own collection hooks have run, so the
//! IDs are exactly the ones pytest accepts when the tests are run.

use crate::error::{DaemonError, Result};
use crate::models::TestNode;
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::process::Command;
use tracing::{debug, warn};

const PLUGIN_MODULE: &str = "rpytest_collect_plugin";

const PLUGIN_SOURCE: &str = r#"
import json
import os


def pytest_collection_finish(session):
    items = []
    for item in session.items:
        lineno = item.location[1]
        cls = getattr(item, "cls", None)
        items.append(
            {
                "nodeid": item.nodeid,
                "name": getattr(item, "originalname", None) or item.name.split("[", 1)[0],
                "cls": cls.__name__ if cls is not None else None,
                "line": lineno + 1 if lineno is not None else 0,
                "markers": [mark.name for mark in item.iter_markers()],
            }
        )
    with open(os.environ["RPYTEST_COLLECT_OUTPUT"], "w", encoding="utf-8") as fh:
        json.dump(items, fh)
"#;

#[derive(Debug, Deserialize)]
struct CollectedItem {
    nodeid: String,
    name: String,
    cls: Option<String>,
    line: u32,
    markers: Vec<String>,
}

/// Removes the plugin directory when collection finishes.
struct TempDir(PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Collect `targets` (paths relative to `repo`) with pytest, or the whole
/// suite as pytest would run it when `targets` is empty.
pub fn collect(
    python: &Path,
    repo: &Path,
    targets: &[String],
    pytest_args: &[String],
) -> Result<Vec<TestNode>> {
    let dir =
        TempDir(std::env::temp_dir().join(format!("rpytest-collect-{}", uuid::Uuid::new_v4())));
    std::fs::create_dir_all(&dir.0)?;
    std::fs::write(dir.0.join(format!("{}.py", PLUGIN_MODULE)), PLUGIN_SOURCE)?;
    let output_path = dir.0.join("items.json");

    let python_path = match std::env::var_os("PYTHONPATH") {
        Some(existing) if !existing.is_empty() => {
            let mut paths = vec![dir.0.clone()];
            paths.extend(std::env::split_paths(&existing));
            std::env::join_paths(paths).map_err(|e| DaemonError::Other(e.to_string()))?
        }
        _ => dir.0.clone().into_os_string(),
    };

    let mut command = Command::new(python);
    command
        .current_dir(repo)
        .env("PYTHONPATH", python_path)
        .env("RPYTEST_COLLECT_OUTPUT", &output_path)
        .args(["-m", "pytest", "--collect-only", "-q", "-p", PLUGIN_MODULE])
        .args(pytest_args)
        .args(targets);
    debug!("Collecting with pytest: {:?}", command);
    let output = command.output().map_err(|e| {
        DaemonError::PythonExecution(format!(
            "could not run {} -m pytest: {}",
            python.display(),
            e
        ))
    })?;

    let text = match std::fs::read_to_string(&output_path) {
        Ok(text) => text,
        Err(_) => {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            let detail = stderr
                .lines()
                .chain(stdout.lines())
                .find(|line| !line.trim().is_empty())
                .unwrap_or("no output");
            return Err(DaemonError::PythonExecution(format!(
                "pytest --collect-only exited with {} before collecting: {}",
                output.status, detail
            )));
        }
    };
    if !output.status.success() && output.status.code() != Some(5) {
        // Collection errors: pytest still reports the items it collected,
        // and running those files shows the errors.
        warn!(
            "pytest --collect-only exited with {}; using the {} items it collected",
            output.status,
            text.matches("\"nodeid\"").count()
        );
    }

    let items: Vec<CollectedItem> = serde_json::from_str(&text)?;
    Ok(items.into_iter().map(into_node).collect())
}

fn into_node(item: CollectedItem) -> TestNode {
    let file_path = item
        .nodeid
        .split("::")
        .next()
        .unwrap_or(&item.nodeid)
        .to_string();
    TestNode {
        file_path,
        name: item.name,
        class_name: item.cls,
        line_number: item.line,
        skip: false,
        xfail: item.markers.iter().any(|m| m == "xfail"),
        markers: item.markers,
        node_id: item.nodeid,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_items_to_nodes() {
        let node = into_node(CollectedItem {
            nodeid: "tests/test_a.py::TestX::test_y[a/b-1]".to_string(),
            name: "test_y".to_string(),
            cls: Some("TestX".to_string()),
            line: 7,
            markers: vec!["parametrize".to_string(), "xfail".to_string()],
        });
        assert_eq!(node.file_path, "tests/test_a.py");
        assert_eq!(node.node_id, "tests/test_a.py::TestX::test_y[a/b-1]");
        assert!(node.xfail);
        assert!(!node.skip);
    }

    #[test]
    fn collect_forwards_plugin_options_to_pytest() {
        let python = PathBuf::from("python3");
        let available = Command::new(&python)
            .args(["-m", "pytest", "--version"])
            .output()
            .map(|output| output.status.success())
            .unwrap_or(false);
        if !available {
            return;
        }

        let repo = tempfile::tempdir().unwrap();
        std::fs::write(
            repo.path().join("conftest.py"),
            r#"
def pytest_addoption(parser):
    for option in ("--ds", "--cov"):
        try:
            parser.addoption(option, action="store")
        except ValueError:
            pass

def pytest_configure(config):
    assert config.getoption("--ds") == "test_settings"
    cov = config.getoption("--cov")
    assert cov == "src" or cov == ["src"]
"#,
        )
        .unwrap();
        std::fs::write(
            repo.path().join("test_settings.py"),
            "SECRET_KEY = 'test'\nINSTALLED_APPS = []\n",
        )
        .unwrap();
        std::fs::write(
            repo.path().join("test_plugin_args.py"),
            "def test_plugin_args_are_available_during_collection(): pass\n",
        )
        .unwrap();

        let args = vec!["--cov=src".to_string(), "--ds=test_settings".to_string()];
        let nodes = collect(&python, repo.path(), &[], &args).unwrap();
        assert_eq!(nodes.len(), 1);
        assert_eq!(
            nodes[0].node_id,
            "test_plugin_args.py::test_plugin_args_are_available_during_collection"
        );
    }
}
