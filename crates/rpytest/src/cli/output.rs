//! Terminal output formatting utilities.

#![allow(dead_code)]

use console::{style, Term};

/// Output handler with verbosity control.
pub struct Output {
    term: Term,
    verbose: u8,
    quiet: u8,
}

impl Output {
    /// Create a new output handler.
    pub fn new(verbose: u8, quiet: u8) -> Self {
        Self {
            term: Term::stderr(),
            verbose,
            quiet,
        }
    }

    /// Get the effective verbosity level.
    /// Positive = verbose, negative = quiet, 0 = normal.
    fn verbosity(&self) -> i8 {
        self.verbose as i8 - self.quiet as i8
    }

    /// Print a header line.
    pub fn header(&self, msg: &str) {
        if self.verbosity() >= -1 {
            let _ = self.term.write_line(&format!(
                "{} {}",
                style("===").cyan().bold(),
                style(msg).bold()
            ));
        }
    }

    /// Print an info message.
    pub fn info(&self, msg: &str) {
        if self.verbosity() >= 0 {
            let _ = self.term.write_line(msg);
        }
    }

    /// Print a detail message (verbose only).
    pub fn detail(&self, msg: &str) {
        if self.verbosity() >= 1 {
            let _ = self.term.write_line(&style(msg).dim().to_string());
        }
    }

    /// Print a debug message (very verbose only).
    pub fn debug(&self, msg: &str) {
        if self.verbosity() >= 2 {
            let _ =
                self.term
                    .write_line(&format!("{} {}", style("[DEBUG]").dim(), style(msg).dim()));
        }
    }

    /// Print a success message.
    pub fn success(&self, msg: &str) {
        if self.verbosity() >= -1 {
            let _ = self
                .term
                .write_line(&format!("{} {}", style("✓").green(), msg));
        }
    }

    /// Print a warning message.
    pub fn warn(&self, msg: &str) {
        let _ = self
            .term
            .write_line(&format!("{} {}", style("⚠").yellow(), msg));
    }

    /// Print an error message.
    pub fn error(&self, msg: &str) {
        let _ = self
            .term
            .write_line(&format!("{} {}", style("✗").red(), style(msg).red()));
    }

    /// Print a test passed indicator.
    pub fn test_passed(&self, node_id: &str) {
        if self.verbosity() >= 1 {
            let _ = self
                .term
                .write_line(&format!("{} {}", style("PASSED").green(), node_id));
        } else if self.verbosity() >= 0 {
            let _ = self.term.write_str(&style(".").green().to_string());
        }
    }

    /// Print a test failed indicator.
    pub fn test_failed(&self, node_id: &str) {
        if self.verbosity() >= 1 {
            let _ = self
                .term
                .write_line(&format!("{} {}", style("FAILED").red(), node_id));
        } else if self.verbosity() >= 0 {
            let _ = self.term.write_str(&style("F").red().to_string());
        }
    }

    /// Print a test skipped indicator.
    pub fn test_skipped(&self, node_id: &str) {
        if self.verbosity() >= 1 {
            let _ = self
                .term
                .write_line(&format!("{} {}", style("SKIPPED").yellow(), node_id));
        } else if self.verbosity() >= 0 {
            let _ = self.term.write_str(&style("s").yellow().to_string());
        }
    }

    /// Print a test error indicator.
    pub fn test_error(&self, node_id: &str) {
        if self.verbosity() >= 1 {
            let _ = self
                .term
                .write_line(&format!("{} {}", style("ERROR").red().bold(), node_id));
        } else if self.verbosity() >= 0 {
            let _ = self.term.write_str(&style("E").red().bold().to_string());
        }
    }

    /// Print a newline (used after dot-style output).
    pub fn newline(&self) {
        if self.verbosity() >= 0 {
            let _ = self.term.write_line("");
        }
    }

    /// Print pytest's ERRORS and FAILURES sections as pytest wrote them, in
    /// the `--tb` style of the run.
    pub fn failure_report(&self, report: Option<&str>) {
        let Some(report) = report else { return };
        if self.verbosity() < -1 {
            return;
        }
        for line in report.lines() {
            let _ = self.term.write_line(line);
        }
    }

    /// Print pytest's "short test summary info" for failed and errored
    /// tests: one line each, with the first line of the message, then any
    /// further message lines indented.
    pub fn short_summary(&self, problems: &[rpytest_core::protocol::TestResultInfo]) {
        if problems.is_empty() || self.verbosity() < -1 {
            return;
        }
        let _ = self.term.write_line(&format!(
            "{} {} {}",
            style("===").cyan().bold(),
            "short test summary info",
            style("===").cyan().bold()
        ));
        for line in short_summary_lines(problems) {
            let _ = self.term.write_line(&line);
        }
    }

    /// Print summary statistics.
    pub fn summary(&self, counts: RunCounts, duration_secs: f64) {
        if self.verbosity() >= -1 {
            let _ = self.term.write_line("");

            let parts: Vec<String> = counts
                .parts()
                .into_iter()
                .map(|(text, color)| {
                    let styled = match color {
                        "green" => style(text).green(),
                        "red" => style(text).red(),
                        "yellow" => style(text).yellow(),
                        _ => style(text),
                    };
                    styled.to_string()
                })
                .collect();

            let summary = if parts.is_empty() {
                "no tests ran".to_string()
            } else {
                parts.join(", ")
            };

            let _ = self.term.write_line(&format!(
                "{} {} in {:.2}s {}",
                style("===").cyan().bold(),
                summary,
                duration_secs,
                style("===").cyan().bold()
            ));
        }
    }
}

/// Outcome counts for the final summary line.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct RunCounts {
    pub passed: usize,
    pub failed: usize,
    pub skipped: usize,
    pub errors: usize,
    /// Tests marked xfail that failed, as expected.
    pub xfailed: usize,
    /// Tests marked xfail that passed. pytest reports a strict xfail that
    /// passes as failed, so it is counted in `failed`.
    pub xpassed: usize,
}

impl RunCounts {
    /// Whether the run failed. As in pytest, xfailed and xpassed tests do
    /// not fail a run.
    pub fn run_failed(&self) -> bool {
        self.failed > 0 || self.errors > 0
    }

    /// The non-zero counts as `("<n> <label>", color)`, in display order.
    fn parts(&self) -> Vec<(String, &'static str)> {
        [
            (self.passed, "passed", "green"),
            (self.failed, "failed", "red"),
            (self.skipped, "skipped", "yellow"),
            (self.xfailed, "xfailed", "yellow"),
            (self.xpassed, "xpassed", "yellow"),
            (self.errors, "errors", "red"),
        ]
        .into_iter()
        .filter(|(count, _, _)| *count > 0)
        .map(|(count, label, color)| (format!("{} {}", count, label), color))
        .collect()
    }
}

/// Lines of the short test summary, without styling.
fn short_summary_lines(problems: &[rpytest_core::protocol::TestResultInfo]) -> Vec<String> {
    let mut lines = Vec::new();
    for problem in problems {
        let label = problem.outcome.to_uppercase();
        let mut message_lines = problem
            .message
            .as_deref()
            .unwrap_or("")
            .lines()
            .filter(|line| !line.trim().is_empty());
        match message_lines.next() {
            Some(first) => lines.push(format!("{} {} - {}", label, problem.node_id, first)),
            None => lines.push(format!("{} {}", label, problem.node_id)),
        }
        lines.extend(message_lines.map(|line| format!("    {}", line)));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    fn summary_text(counts: RunCounts) -> String {
        counts
            .parts()
            .into_iter()
            .map(|(text, _)| text)
            .collect::<Vec<_>>()
            .join(", ")
    }

    #[test]
    fn summary_counts_xfailed_and_xpassed() {
        let counts = RunCounts {
            passed: 1,
            xfailed: 2,
            xpassed: 1,
            ..RunCounts::default()
        };
        assert_eq!(summary_text(counts), "1 passed, 2 xfailed, 1 xpassed");
        assert!(!counts.run_failed());
    }

    #[test]
    fn summary_puts_xfail_counts_after_skipped() {
        let counts = RunCounts {
            passed: 3,
            failed: 1,
            skipped: 2,
            errors: 1,
            xfailed: 4,
            xpassed: 1,
        };
        assert_eq!(
            summary_text(counts),
            "3 passed, 1 failed, 2 skipped, 4 xfailed, 1 xpassed, 1 errors"
        );
        assert!(counts.run_failed());
    }

    #[test]
    fn summary_leaves_out_zero_counts() {
        assert_eq!(summary_text(RunCounts::default()), "");
        let counts = RunCounts {
            xfailed: 1,
            ..RunCounts::default()
        };
        assert_eq!(summary_text(counts), "1 xfailed");
        assert!(!counts.run_failed());
    }

    #[test]
    fn strict_xpass_fails_the_run() {
        // pytest reports a strict xfail that passes as failed.
        let counts = RunCounts {
            failed: 1,
            ..RunCounts::default()
        };
        assert_eq!(summary_text(counts), "1 failed");
        assert!(counts.run_failed());
    }

    #[test]
    fn short_summary_names_each_problem_with_its_message() {
        use rpytest_core::protocol::TestResultInfo;
        let problems = vec![
            TestResultInfo {
                node_id: "t.py::test_a".into(),
                outcome: "failed".into(),
                duration_ms: 0,
                message: None,
            },
            TestResultInfo {
                node_id: "t.py::test_b[x]".into(),
                outcome: "error".into(),
                duration_ms: 0,
                message: Some(
                    "pytest could not find this test: ERROR: not found: t.py::test_b\n(no match)"
                        .into(),
                ),
            },
        ];
        assert_eq!(
            short_summary_lines(&problems),
            [
                "FAILED t.py::test_a",
                "ERROR t.py::test_b[x] - pytest could not find this test: ERROR: not found: t.py::test_b",
                "    (no match)",
            ]
        );
    }

    #[test]
    fn test_verbosity_normal() {
        let output = Output::new(0, 0);
        assert_eq!(output.verbosity(), 0);
    }

    #[test]
    fn test_verbosity_verbose() {
        let output = Output::new(1, 0);
        assert_eq!(output.verbosity(), 1);

        let output = Output::new(2, 0);
        assert_eq!(output.verbosity(), 2);
    }

    #[test]
    fn test_verbosity_quiet() {
        let output = Output::new(0, 1);
        assert_eq!(output.verbosity(), -1);

        let output = Output::new(0, 2);
        assert_eq!(output.verbosity(), -2);
    }

    #[test]
    fn test_verbosity_mixed() {
        // verbose and quiet cancel out
        let output = Output::new(2, 1);
        assert_eq!(output.verbosity(), 1);

        let output = Output::new(1, 2);
        assert_eq!(output.verbosity(), -1);

        let output = Output::new(3, 3);
        assert_eq!(output.verbosity(), 0);
    }
}
