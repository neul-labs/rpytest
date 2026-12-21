//! The subprocess executor against a real pytest.
//!
//! This lives in its own test binary: unit tests in the library set
//! `RPYTEST_FAKE_PYTEST` for the whole process, which would replace pytest here.

use rpytest_daemon::{PythonExecutor, TestOutcome};
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;
use tokio::process::Command as AsyncCommand;

/// One unknown node ID must not turn the whole batch into errors.
#[tokio::test]
async fn unknown_ids_are_reported_alone() {
    let python = PathBuf::from("python");
    let pytest_available = AsyncCommand::new(&python)
        .args(["-m", "pytest", "--version"])
        .output()
        .await
        .is_ok_and(|output| output.status.success());
    if !pytest_available || std::env::var_os("RPYTEST_FAKE_PYTEST").is_some() {
        return;
    }

    let dir = TempDir::new().unwrap();
    fs::write(
        dir.path().join("test_example.py"),
        "import pytest\n\n@pytest.mark.parametrize('x', [1, 2])\ndef test_p(x):\n    assert x == 1\n\ndef test_ok():\n    pass\n",
    )
    .unwrap();
    let executor = PythonExecutor::new(python).with_working_dir(dir.path().to_path_buf());
    let node_ids: Vec<String> = [
        "test_example.py::test_p[1]",
        "test_example.py::test_p[2]",
        "test_example.py::test_p[3]",
        "test_example.py::test_ok",
        "test_example.py::test_missing",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let results = executor.run_tests(&node_ids).await;
    let outcome = |id: &str| {
        results
            .iter()
            .find(|r| r.node_id == id)
            .map(|r| (r.outcome.clone(), r.message.clone()))
            .unwrap()
    };
    assert_eq!(results.len(), 5);
    assert_eq!(outcome("test_example.py::test_p[1]").0, TestOutcome::Passed);
    assert_eq!(outcome("test_example.py::test_p[2]").0, TestOutcome::Failed);
    assert_eq!(outcome("test_example.py::test_ok").0, TestOutcome::Passed);
    for missing in [
        "test_example.py::test_p[3]",
        "test_example.py::test_missing",
    ] {
        let (result, message) = outcome(missing);
        assert_eq!(result, TestOutcome::Error);
        let message = message.unwrap();
        assert!(message.contains("not found"), "{}", message);
    }
}
