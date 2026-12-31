//! The subprocess executor against a real pytest.
//!
//! This lives in its own test binary: unit tests in the library set
//! `RPYTEST_FAKE_PYTEST` for the whole process, which would replace pytest here.

use rpytest_daemon::{ExecutorConfig, PythonExecutor, TestExecutor, TestOutcome};
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;
use tokio::process::Command as AsyncCommand;

async fn pytest_available(python: &PathBuf) -> bool {
    let available = AsyncCommand::new(python)
        .args(["-m", "pytest", "--version"])
        .output()
        .await
        .is_ok_and(|output| output.status.success());
    available && std::env::var_os("RPYTEST_FAKE_PYTEST").is_none()
}

/// One unknown node ID must not turn the whole batch into errors.
#[tokio::test]
async fn unknown_ids_are_reported_alone() {
    let python = PathBuf::from("python");
    if !pytest_available(&python).await {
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

/// `--tb` reaches pytest, and pytest's ERRORS and FAILURES sections are kept
/// in that style.
#[tokio::test]
async fn failure_report_follows_tb() {
    let python = PathBuf::from("python");
    if !pytest_available(&python).await {
        return;
    }

    let dir = TempDir::new().unwrap();
    fs::write(
        dir.path().join("test_tb.py"),
        "import pytest\n\n@pytest.fixture\ndef broken():\n    raise RuntimeError('setup broke')\n\ndef test_fail():\n    value = 41\n    assert value == 42\n\ndef test_error(broken):\n    pass\n\ndef test_ok():\n    pass\n",
    )
    .unwrap();
    let node_ids: Vec<String> = [
        "test_tb.py::test_fail",
        "test_tb.py::test_error",
        "test_tb.py::test_ok",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();

    let run = |tb: Option<&str>| {
        let mut executor =
            PythonExecutor::new(python.clone()).with_working_dir(dir.path().to_path_buf());
        let mut config = ExecutorConfig::new();
        if let Some(style) = tb {
            config.extra_args.push(format!("--tb={}", style));
        }
        executor.configure(config);
        let node_ids = node_ids.clone();
        async move {
            executor.run_tests(&node_ids).await;
            TestExecutor::take_report(&executor)
        }
    };

    // pytest's default style shows the failing source line.
    let report = run(None).await.unwrap();
    let errors = report.find(" ERRORS ").unwrap();
    let failures = report.find(" FAILURES ").unwrap();
    assert!(errors < failures, "{}", report);
    assert!(report.contains("setup broke"), "{}", report);
    assert!(report.contains("assert value == 42"), "{}", report);
    assert!(!report.contains("short test summary"), "{}", report);

    // `--tb=line` gives one line per failure.
    let report = run(Some("line")).await.unwrap();
    assert!(
        report.contains("test_tb.py:9: assert 41 == 42"),
        "{}",
        report
    );
    assert!(!report.contains("assert value == 42"), "{}", report);

    // `--tb=no` prints no sections at all.
    assert_eq!(run(Some("no")).await, None);
}

/// xfail and xpass keep their own outcomes, and a strict xfail that passes
/// fails, as in pytest.
#[tokio::test]
async fn xfail_outcomes_follow_pytest() {
    let python = PathBuf::from("python");
    if !pytest_available(&python).await {
        return;
    }

    let dir = TempDir::new().unwrap();
    fs::write(
        dir.path().join("test_xfail.py"),
        "import pytest\n\n@pytest.mark.xfail\ndef test_xfailed():\n    assert False\n\n@pytest.mark.xfail\ndef test_xpassed():\n    pass\n\n@pytest.mark.xfail(strict=True)\ndef test_strict_xpassed():\n    pass\n\ndef test_ok():\n    pass\n",
    )
    .unwrap();
    let executor = PythonExecutor::new(python).with_working_dir(dir.path().to_path_buf());
    let node_ids: Vec<String> = [
        "test_xfail.py::test_xfailed",
        "test_xfail.py::test_xpassed",
        "test_xfail.py::test_strict_xpassed",
        "test_xfail.py::test_ok",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let results = executor.run_tests(&node_ids).await;
    let outcome = |id: &str| {
        results
            .iter()
            .find(|r| r.node_id == id)
            .map(|r| r.outcome.clone())
            .unwrap()
    };
    assert_eq!(outcome("test_xfail.py::test_xfailed"), TestOutcome::Xfail);
    assert_eq!(outcome("test_xfail.py::test_xpassed"), TestOutcome::Xpass);
    assert_eq!(
        outcome("test_xfail.py::test_strict_xpassed"),
        TestOutcome::Failed
    );
    assert_eq!(outcome("test_xfail.py::test_ok"), TestOutcome::Passed);
}
