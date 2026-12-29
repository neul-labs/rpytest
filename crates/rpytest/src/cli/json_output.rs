//! Stable machine-readable output for CLI runs and test collection.

use rpytest_core::protocol::TestResultInfo;
use serde::Serialize;

#[derive(Debug, Serialize)]
struct RunSummary {
    total: usize,
    passed: usize,
    failed: usize,
    skipped: usize,
    errors: usize,
    duration_ms: u64,
}

#[derive(Debug, Serialize)]
struct RunReport<'a> {
    schema_version: u8,
    summary: RunSummary,
    tests: &'a [TestResultInfo],
}

#[derive(Debug, Serialize)]
struct CollectionReport<'a> {
    schema_version: u8,
    total: usize,
    tests: &'a [String],
}

/// Serialize a completed test run as one JSON document.
pub fn run_report(
    total: usize,
    passed: usize,
    failed: usize,
    skipped: usize,
    errors: usize,
    duration_ms: u64,
    tests: &[TestResultInfo],
) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(&RunReport {
        schema_version: 1,
        summary: RunSummary {
            total,
            passed,
            failed,
            skipped,
            errors,
            duration_ms,
        },
        tests,
    })
}

/// Serialize collected test node IDs as one JSON document.
pub fn collection_report(tests: &[String]) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(&CollectionReport {
        schema_version: 1,
        total: tests.len(),
        tests,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn run_report_contains_summary_and_all_test_outcomes() {
        let tests = vec![
            TestResultInfo {
                node_id: "tests/test_api.py::test_ok".into(),
                outcome: "passed".into(),
                duration_ms: 12,
                message: None,
            },
            TestResultInfo {
                node_id: "tests/test_api.py::test_bad".into(),
                outcome: "failed".into(),
                duration_ms: 4,
                message: Some("assert 1 == 2".into()),
            },
        ];

        let payload: Value =
            serde_json::from_str(&run_report(2, 1, 1, 0, 0, 16, &tests).unwrap()).unwrap();

        assert_eq!(payload["schema_version"], 1);
        assert_eq!(payload["summary"]["total"], 2);
        assert_eq!(payload["summary"]["passed"], 1);
        assert_eq!(payload["summary"]["failed"], 1);
        assert_eq!(payload["summary"]["skipped"], 0);
        assert_eq!(payload["summary"]["errors"], 0);
        assert_eq!(payload["summary"]["duration_ms"], 16);
        assert_eq!(payload["tests"].as_array().unwrap().len(), 2);
        assert_eq!(payload["tests"][0]["outcome"], "passed");
        assert_eq!(payload["tests"][1]["message"], "assert 1 == 2");
    }

    #[test]
    fn collection_report_contains_node_ids_and_count() {
        let tests = vec![
            "tests/test_api.py::test_get".to_string(),
            "tests/test_api.py::test_post".to_string(),
        ];
        let payload: Value = serde_json::from_str(&collection_report(&tests).unwrap()).unwrap();

        assert_eq!(payload["schema_version"], 1);
        assert_eq!(payload["total"], 2);
        assert_eq!(payload["tests"][0], "tests/test_api.py::test_get");
        assert_eq!(payload["tests"][1], "tests/test_api.py::test_post");
    }

    #[test]
    fn empty_collection_is_still_valid_json() {
        let payload: Value = serde_json::from_str(&collection_report(&[]).unwrap()).unwrap();
        assert_eq!(payload["total"], 0);
        assert_eq!(payload["tests"].as_array().unwrap().len(), 0);
    }
}
