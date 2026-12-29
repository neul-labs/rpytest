//! Integration tests for rpytest CLI.

use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

/// Create a temporary test project with a simple test file.
fn create_test_project() -> TempDir {
    let temp = TempDir::new().expect("Failed to create temp dir");

    // Create a simple test file
    let test_content = r#"
def test_pass():
    """A passing test."""
    assert True

def test_also_pass():
    """Another passing test."""
    assert 1 + 1 == 2
"#;

    fs::write(temp.path().join("test_simple.py"), test_content).expect("Failed to write test file");

    temp
}

#[test]
fn test_version_flag() {
    let mut cmd = Command::cargo_bin("rpytest").unwrap();
    cmd.arg("--version");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("rpytest"));
}

#[test]
fn test_help_flag() {
    let mut cmd = Command::cargo_bin("rpytest").unwrap();
    cmd.arg("--help");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("drop-in replacement for pytest"));
}

#[test]
fn invalid_filter_is_a_usage_error() {
    for (flag, expr) in [("-k", "unit and"), ("-m", "(unit or api")] {
        Command::cargo_bin("rpytest")
            .unwrap()
            .args([flag, expr])
            .assert()
            .code(4)
            .stderr(predicate::str::contains(flag));
    }
}

#[test]
fn test_verbose_flag() {
    let mut cmd = Command::cargo_bin("rpytest").unwrap();
    cmd.args(["--help", "-v"]);
    cmd.assert().success();
}

// Note: Full integration tests that require the Python daemon
// are best run manually with the daemon running.
// These tests verify CLI parsing and basic functionality.

#[test]
fn test_collect_only_flag_parsing() {
    // Just verify the flag is parsed correctly (doesn't require daemon)
    let mut cmd = Command::cargo_bin("rpytest").unwrap();
    cmd.args(["--collect-only", "--help"]);
    cmd.assert().success();
}

#[test]
fn test_rootdir_flag_parsing() {
    let temp = create_test_project();

    // Just verify the flag is parsed correctly
    let mut cmd = Command::cargo_bin("rpytest").unwrap();
    cmd.args(["--rootdir", temp.path().to_str().unwrap(), "--help"]);
    cmd.assert().success();
}

#[test]
fn test_keyword_and_marker_flags() {
    let mut cmd = Command::cargo_bin("rpytest").unwrap();
    cmd.args(["-k", "test_pass", "-m", "slow", "--help"]);
    cmd.assert().success();
}

#[test]
fn test_output_format_flags() {
    let mut cmd = Command::cargo_bin("rpytest").unwrap();
    cmd.args(["--tb", "short", "-q", "--no-header", "--help"]);
    cmd.assert().success();
}

#[test]
fn test_worker_flags() {
    let mut cmd = Command::cargo_bin("rpytest").unwrap();
    cmd.args(["-n", "4", "--help"]);
    cmd.assert().success();
}

#[test]
fn test_failed_first_flags() {
    let mut cmd = Command::cargo_bin("rpytest").unwrap();
    cmd.args(["--ff", "--lf", "--help"]);
    cmd.assert().success();
}

// Integration test that requires daemon - marked as ignored by default
#[test]
#[ignore = "Requires the compiled rpytest-daemon and Python with pytest"]
fn json_run_emits_one_document_with_all_test_results() {
    let temp = create_test_project();
    fs::write(
        temp.path().join("test_failure.py"),
        "def test_failure():\n    assert 1 == 2\n",
    )
    .unwrap();
    let runtime = TempDir::new().unwrap();
    let output = Command::cargo_bin("rpytest")
        .unwrap()
        .current_dir(temp.path())
        .env("XDG_RUNTIME_DIR", runtime.path())
        .args(["--json", "--rootdir", temp.path().to_str().unwrap()])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(1));
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["summary"]["total"], 3);
    assert_eq!(report["summary"]["passed"], 2);
    assert_eq!(report["summary"]["failed"], 1);
    assert_eq!(report["tests"].as_array().unwrap().len(), 3);
    assert!(String::from_utf8_lossy(&output.stdout).starts_with("{\n"));
}

#[test]
#[ignore = "Requires the compiled rpytest-daemon and Python with pytest"]
fn json_collect_only_emits_node_ids_without_human_stdout() {
    let temp = create_test_project();
    let runtime = TempDir::new().unwrap();
    let output = Command::cargo_bin("rpytest")
        .unwrap()
        .current_dir(temp.path())
        .env("XDG_RUNTIME_DIR", runtime.path())
        .args([
            "--collect-only",
            "--json",
            "--rootdir",
            temp.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["total"], 2);
    assert_eq!(report["tests"].as_array().unwrap().len(), 2);
    assert!(report["tests"][0].as_str().unwrap().contains("test_"));
}

#[test]
#[ignore = "Requires daemon to be running"]
fn test_collect_only_with_daemon() {
    let temp = create_test_project();

    let mut cmd = Command::cargo_bin("rpytest").unwrap();
    cmd.args(["--collect-only", "--rootdir", temp.path().to_str().unwrap()]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("test_pass"))
        .stdout(predicate::str::contains("test_also_pass"));
}

#[test]
#[ignore = "Requires daemon to be running"]
fn collect_applies_both_filters() {
    let temp = create_test_project();
    fs::write(
        temp.path().join("test_api.py"),
        "import pytest\n@pytest.mark.slow\ndef test_api(): pass\n",
    )
    .unwrap();

    Command::cargo_bin("rpytest")
        .unwrap()
        .current_dir(temp.path())
        .args([
            "--collect-only",
            "-k",
            "(pass or api) and not also",
            "-m",
            "not slow",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("::test_pass"))
        .stdout(predicate::str::contains("::test_also_pass").not())
        .stdout(predicate::str::contains("::test_api").not());
}

#[test]
#[ignore = "Requires daemon to be running"]
fn test_run_with_daemon() {
    let temp = create_test_project();

    let mut cmd = Command::cargo_bin("rpytest").unwrap();
    cmd.args(["--rootdir", temp.path().to_str().unwrap()]);

    // Output goes to stderr (UI output)
    cmd.assert()
        .success()
        .stderr(predicate::str::contains("passed"));
}

#[test]
#[ignore = "Requires daemon to be running"]
fn test_no_tests_selected_exits_5() {
    let temp = create_test_project();

    let mut cmd = Command::cargo_bin("rpytest").unwrap();
    cmd.args([
        "-k",
        "does_not_exist_anywhere",
        "--rootdir",
        temp.path().to_str().unwrap(),
    ]);

    // pytest exits with 5 (NO_TESTS_COLLECTED) when nothing is selected.
    cmd.assert().code(5);
}

#[test]
#[cfg(unix)]
#[ignore = "Requires pytest and the compiled rpytest-daemon on PATH"]
fn junit_matches_pytest() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let daemon = which::which("rpytest-daemon").unwrap();
    let python = which::which("python3")
        .or_else(|_| which::which("python"))
        .unwrap();
    let status = std::process::Command::new(python)
        .arg(root.join("tests/junit_golden.py"))
        .arg(assert_cmd::cargo::cargo_bin("rpytest"))
        .arg(daemon)
        .arg(root.join("../../example_tests/test_example.py"))
        .status()
        .unwrap();
    assert!(status.success());
}

/// `--daemon-stop` must end the daemon process, not only report that it did.
#[test]
#[cfg(unix)]
#[ignore = "Requires the compiled rpytest-daemon"]
fn daemon_stop_ends_the_daemon() {
    // A runtime directory of its own, so other tests' daemon is untouched.
    let runtime = TempDir::new().unwrap();
    let project = create_test_project();
    let rpytest = |args: &[&str]| {
        Command::cargo_bin("rpytest")
            .unwrap()
            .current_dir(project.path())
            .env("XDG_RUNTIME_DIR", runtime.path())
            .args(args)
            .output()
            .unwrap()
    };

    rpytest(&["--collect-only"]);
    let pid: i32 = fs::read_to_string(runtime.path().join("rpytest.pid"))
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    let alive = |pid: i32| unsafe { libc::kill(pid, 0) == 0 };
    assert!(alive(pid));

    let output = rpytest(&["--daemon-stop"]);
    assert!(output.status.success(), "{:?}", output);
    assert!(!alive(pid), "daemon {} is still running", pid);

    let output = rpytest(&["--daemon-stop"]);
    assert!(String::from_utf8_lossy(&output.stderr).contains("No daemon is running"));
}

/// Log lines must not reach stdout, where results and JSON are written.
#[test]
#[ignore = "Requires the compiled rpytest-daemon"]
fn logs_stay_off_stdout() {
    let temp = create_test_project();
    let output = Command::cargo_bin("rpytest")
        .unwrap()
        .current_dir(temp.path())
        .args(["--collect-only", "-v"])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("test_pass"), "{}", stdout);
    assert!(!stdout.contains("INFO"), "{}", stdout);
    assert!(!stdout.contains("Connect"), "{}", stdout);
}

/// Node IDs printed by a command, one per line, sorted.
fn node_ids(stdout: &[u8]) -> Vec<String> {
    let mut ids: Vec<String> = String::from_utf8_lossy(stdout)
        .lines()
        .map(str::trim)
        .filter(|line| line.contains("::"))
        .map(str::to_string)
        .collect();
    ids.sort();
    ids
}

#[test]
#[ignore = "Requires pytest and the compiled rpytest-daemon"]
fn collected_ids_match_pytest() {
    let temp = TempDir::new().unwrap();
    fs::write(
        temp.path().join("test_static.py"),
        r#"
import pytest

@pytest.mark.parametrize("s", ["a" * 3, "a string longer than thirty characters!", "héllo", "a[b]/c::d"])
def test_strings(s):
    pass

@pytest.mark.parametrize("x", [1, 2], ids=["one", "two"])
@pytest.mark.parametrize("v", [[1], {"a": 1}, pytest.param(3, id="three")])
def test_ids(x, v):
    pass
"#,
    )
    .unwrap();
    fs::write(
        temp.path().join("test_dynamic.py"),
        r#"
import pytest

VALUES = [object(), "x" * 40]

@pytest.mark.parametrize("v", VALUES)
def test_names(v):
    pass

@pytest.mark.parametrize("v", [1, 1, len])
def test_duplicates(v):
    pass
"#,
    )
    .unwrap();

    let python = which::which("python3")
        .or_else(|_| which::which("python"))
        .unwrap();
    let pytest = std::process::Command::new(python)
        .current_dir(temp.path())
        .args([
            "-m",
            "pytest",
            "--collect-only",
            "-q",
            "-p",
            "no:cacheprovider",
        ])
        .output()
        .unwrap();
    let expected = node_ids(&pytest.stdout);
    assert_eq!(expected.len(), 15, "{:?}", expected);

    let output = Command::cargo_bin("rpytest")
        .unwrap()
        .current_dir(temp.path())
        .arg("--collect-only")
        .output()
        .unwrap();
    assert_eq!(node_ids(&output.stdout), expected);
}
