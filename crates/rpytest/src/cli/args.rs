//! Command-line argument definitions with pytest parity.

use std::path::PathBuf;

use clap::{ArgAction, CommandFactory, Parser};
use std::ffi::OsString;

use crate::config::Config;

/// Rust-powered, drop-in replacement for pytest.
#[derive(Parser, Debug, Clone)]
#[command(
    name = "rpytest",
    version,
    about = "Rust-powered, drop-in replacement for pytest",
    after_help = "Use --option=value for unknown long plugin flags, or -- before arbitrary pytest arguments.",
    disable_version_flag = true
)]
pub struct Cli {
    // === Test Selection ===
    /// Test paths, modules, or node IDs to run.
    #[arg(value_name = "PATH")]
    pub paths: Vec<String>,

    /// Only run tests matching the given keyword expression.
    /// Example: -k "auth and not slow"
    #[arg(short = 'k', long = "keyword", value_name = "EXPR")]
    pub keyword: Option<String>,

    /// Only run tests matching the given marker expression.
    /// Example: -m "not slow"
    #[arg(short = 'm', long = "marker", value_name = "EXPR")]
    pub marker: Option<String>,

    // === Execution Control ===
    /// Exit instantly on first error or failed test (same as --maxfail=1).
    ///
    /// As in pytest, whichever of -x and --maxfail comes last wins.
    #[arg(short = 'x', long = "exitfirst", overrides_with = "maxfail")]
    pub exitfirst: bool,

    /// Exit after first N failures or errors.
    #[arg(long = "maxfail", value_name = "N", overrides_with = "exitfirst")]
    pub maxfail: Option<u32>,

    /// Run the last failed tests first.
    #[arg(long = "ff", visible_alias = "failed-first")]
    pub failed_first: bool,

    /// Run only the tests that failed in the last run.
    #[arg(long = "lf", visible_alias = "last-failed")]
    pub last_failed: bool,

    /// Run new tests first, then the rest.
    #[arg(long = "nf", visible_alias = "new-first")]
    pub new_first: bool,

    /// Number of parallel workers. Use "auto" for automatic detection.
    #[arg(long = "workers", short = 'n', value_name = "N")]
    pub workers: Option<String>,

    // === Output Control ===
    /// Increase verbosity (-v, -vv, -vvv).
    #[arg(short = 'v', long = "verbose", action = ArgAction::Count)]
    pub verbose: u8,

    /// Decrease verbosity (-q, -qq).
    #[arg(short = 'q', long = "quiet", action = ArgAction::Count)]
    pub quiet: u8,

    /// Traceback print mode (auto/long/short/line/native/no).
    #[arg(
        long = "tb",
        value_name = "STYLE",
        value_parser = ["auto", "long", "short", "line", "native", "no"]
    )]
    pub tb: Option<String>,

    /// Report xfail-marked tests as if they were not marked.
    #[arg(long = "runxfail")]
    pub runxfail: bool,

    /// Don't show the pytest header.
    #[arg(long = "no-header")]
    pub no_header: bool,

    /// Show local variables in tracebacks.
    #[arg(short = 'l', long = "showlocals")]
    pub showlocals: bool,

    /// Summary report: (f)ailed, (E)rror, (s)kipped, (x)failed, (X)passed, (p)assed, (a)ll.
    #[arg(short = 'r', value_name = "CHARS")]
    pub report_summary: Option<String>,

    // === Collection ===
    /// Only collect tests, don't execute them.
    #[arg(long = "collect-only", visible_alias = "co")]
    pub collect_only: bool,

    /// Ignore paths during collection.
    #[arg(long = "ignore", value_name = "PATH")]
    pub ignore: Vec<PathBuf>,

    /// Ignore paths matching glob pattern.
    #[arg(long = "ignore-glob", value_name = "PATTERN")]
    pub ignore_glob: Vec<String>,

    // === Configuration ===
    /// Load configuration from this file.
    #[arg(short = 'c', long = "config-file", value_name = "FILE")]
    pub config: Option<PathBuf>,

    /// Set the root directory for test discovery.
    #[arg(long = "rootdir", value_name = "DIR")]
    pub rootdir: Option<PathBuf>,

    /// Override ini option: "option=value".
    #[arg(short = 'o', long = "override-ini", value_name = "OPTION=VALUE")]
    pub override_ini: Vec<String>,

    // === Plugins ===
    /// Early-load a plugin module.
    #[arg(short = 'p', value_name = "PLUGIN")]
    pub plugins: Vec<String>,

    // === Output Formats ===
    /// Output machine-readable JSON format (for AI agents and automation).
    #[arg(long = "json", visible_alias = "machine")]
    pub json: bool,

    /// Create JUnit XML report at the given path.
    #[arg(long = "junitxml", value_name = "PATH")]
    pub junitxml: Option<PathBuf>,

    /// Prepend a prefix to JUnit test class names.
    #[arg(long = "junit-prefix", alias = "junitprefix")]
    pub junit_prefix: Option<String>,

    /// Show N slowest test durations (0 for all).
    #[arg(long = "durations", value_name = "N")]
    pub durations: Option<u32>,

    /// Minimum duration in seconds to include in slowest list.
    #[arg(long = "durations-min", value_name = "SECS")]
    pub durations_min: Option<f64>,

    // === Capture ===
    /// Per-test capturing method (fd/sys/no/tee-sys).
    #[arg(long = "capture", short = 's', value_name = "METHOD")]
    pub capture: Option<String>,

    // === Debugging ===
    /// Start the interactive Python debugger on errors.
    #[arg(long = "pdb")]
    pub pdb: bool,

    /// Start debugger on test start.
    #[arg(long = "trace")]
    pub trace: bool,

    // === rpytest Extensions ===
    /// Watch mode: re-run tests on file changes.
    #[arg(long = "watch")]
    pub watch: bool,

    /// Verify drop-in compatibility with pytest.
    #[arg(long = "verify-dropin")]
    pub verify_dropin: bool,

    /// Show inventory status.
    #[arg(long = "inventory-status")]
    pub inventory_status: bool,

    /// Show rpytest version.
    #[arg(long = "version", short = 'V')]
    pub version: bool,

    // === Phase 5: Flakiness & Auto-Rerun ===
    /// Rerun failed tests up to N times to detect flakiness.
    #[arg(long = "reruns", value_name = "N")]
    pub reruns: Option<u32>,

    /// Delay in milliseconds between reruns.
    #[arg(long = "reruns-delay", value_name = "MS")]
    pub reruns_delay: Option<u32>,

    /// Only rerun tests that are known to be flaky.
    #[arg(long = "only-rerun-flaky")]
    pub only_rerun_flaky: bool,

    /// Show flakiness report after test run.
    #[arg(long = "flaky-report")]
    pub flaky_report: bool,

    // === Phase 5: Sharding ===
    /// Run only tests in shard N (0-indexed).
    #[arg(long = "shard", value_name = "INDEX")]
    pub shard: Option<u32>,

    /// Total number of shards for distributed testing.
    #[arg(long = "total-shards", value_name = "N")]
    pub total_shards: Option<u32>,

    /// Sharding strategy (hash, round_robin, duration_balanced).
    #[arg(
        long = "shard-strategy",
        value_name = "STRATEGY",
        value_parser = ["hash", "round_robin", "duration_balanced"],
        default_value = "duration_balanced"
    )]
    pub shard_strategy: String,

    // === Phase 5: Fixture Reuse ===
    /// Enable session fixture reuse between runs.
    #[arg(long = "reuse-fixtures")]
    pub reuse_fixtures: bool,

    /// Maximum age for reused fixtures in seconds.
    #[arg(long = "fixture-max-age", value_name = "SECS", default_value = "600")]
    pub fixture_max_age: u32,

    // === Phase 7: Daemon Management ===
    /// Run as daemon (start the Rust test execution service).
    #[arg(long = "daemon")]
    pub daemon: bool,

    /// Show daemon status and health information.
    #[arg(long = "daemon-status")]
    pub daemon_status: bool,

    /// Stop the running daemon.
    #[arg(long = "daemon-stop")]
    pub daemon_stop: bool,

    /// Daemon idle timeout in seconds (auto-stop after inactivity, 0 = no timeout).
    #[arg(
        long = "daemon-idle-timeout",
        value_name = "SECS",
        default_value = "300"
    )]
    pub daemon_idle_timeout: u64,

    /// Override the daemon storage directory.
    #[arg(long = "daemon-storage", value_name = "DIR")]
    pub daemon_storage: Option<PathBuf>,

    /// Execution mode for test runner (embedded=PyO3, subprocess=spawn python, pooled=warm workers, auto=try embedded first).
    #[arg(
        long = "execution-mode",
        value_name = "MODE",
        value_parser = ["embedded", "subprocess", "pooled", "auto"],
        default_value = "auto"
    )]
    pub execution_mode: String,

    /// Clean up stale test contexts and caches.
    #[arg(long = "cleanup")]
    pub cleanup: bool,

    /// Maximum age in seconds for stale context cleanup (default: 3600).
    #[arg(long = "cleanup-max-age", value_name = "SECS", default_value = "3600")]
    pub cleanup_max_age: u64,

    // === Passthrough ===
    /// Additional pytest arguments (unknown long flags may also use --option=value).
    #[arg(last = true, allow_hyphen_values = true)]
    pub passthrough: Vec<String>,
}

impl Cli {
    /// Parse rpytest's flags while preserving unknown long options for pytest.
    ///
    /// Unknown options with values should use `--option=value`; without `=`,
    /// the following token is ambiguous with an rpytest positional path.
    pub fn parse_with_unknown_options() -> Self {
        Self::parse_args(std::env::args_os())
    }

    fn parse_args<I, T>(args: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Into<OsString> + Clone,
    {
        let command = Self::command();
        let mut cli_args = Vec::new();
        let mut pytest_args = Vec::new();
        let mut after_separator = false;

        for arg in args.into_iter().map(Into::into) {
            if after_separator {
                pytest_args.push(arg.to_string_lossy().into_owned());
                continue;
            }

            let text = arg.to_string_lossy();
            if text == "--" {
                after_separator = true;
                continue;
            }

            if let Some(long) = text.strip_prefix("--") {
                let name = long.split('=').next().unwrap_or(long);
                let known = command
                    .get_arguments()
                    .any(|argument| argument.get_long() == Some(name));
                if !known && name != "help" && name != "version" {
                    pytest_args.push(text.into_owned());
                    continue;
                }
            }

            cli_args.push(arg);
        }

        let mut cli = Self::try_parse_from(cli_args).unwrap_or_else(|error| error.exit());
        cli.passthrough.extend(pytest_args);
        cli
    }

    /// The failure limit to send with a run: `-x` means `--maxfail=1`.
    ///
    /// `-x` and `--maxfail` override each other, so only the last one given
    /// is set, as pytest keeps the last value it parses for both.
    pub fn effective_maxfail(&self) -> Option<u32> {
        if self.exitfirst {
            Some(1)
        } else {
            self.maxfail
        }
    }

    /// Flags that are parsed but not acted on yet, by the name a user types.
    ///
    /// A flag left at its default is not listed. This is the one place that
    /// knows which flags are only accepted for compatibility; `main` warns
    /// about each one that is set.
    pub fn unimplemented_flags(&self) -> Vec<&'static str> {
        let checks: [(&'static str, bool); 21] = [
            ("--lf", self.last_failed),
            ("--ff", self.failed_first),
            ("--nf", self.new_first),
            ("--showlocals", self.showlocals),
            ("-r", self.report_summary.is_some()),
            ("--ignore", !self.ignore.is_empty()),
            ("--ignore-glob", !self.ignore_glob.is_empty()),
            ("--override-ini", !self.override_ini.is_empty()),
            ("-p", !self.plugins.is_empty()),
            ("--durations", self.durations.is_some()),
            ("--durations-min", self.durations_min.is_some()),
            ("--capture", self.capture.is_some()),
            ("--pdb", self.pdb),
            ("--trace", self.trace),
            ("--only-rerun-flaky", self.only_rerun_flaky),
            ("--flaky-report", self.flaky_report),
            ("--shard", self.shard.is_some()),
            ("--total-shards", self.total_shards.is_some()),
            (
                "--shard-strategy",
                self.shard_strategy != "duration_balanced",
            ),
            ("--reuse-fixtures", self.reuse_fixtures),
            ("--fixture-max-age", self.fixture_max_age != 600),
        ];
        checks
            .into_iter()
            .filter_map(|(name, set)| set.then_some(name))
            .collect()
    }

    /// Pytest arguments supplied after `--` or as unknown `--option=value` flags.
    /// Also forwards the already-parsed rerun options supported by pytest-rerunfailures.
    pub fn pytest_args(&self) -> Vec<String> {
        let mut args = self.passthrough.clone();
        if let Some(reruns) = self.reruns {
            args.push(format!("--reruns={}", reruns));
        }
        if let Some(delay) = self.reruns_delay {
            args.push(format!("--reruns-delay={}", delay));
        }
        args
    }

    /// Merge CLI arguments with configuration file settings.
    /// CLI arguments take precedence over config.
    pub fn merge_with_config(&self, config: &Config) -> Self {
        let mut merged = self.clone();

        // Add testpaths from config if no paths specified on CLI
        if merged.paths.is_empty() && !config.testpaths.is_empty() {
            merged.paths = config
                .testpaths
                .iter()
                .map(|p| p.display().to_string())
                .collect();
        }

        // Apply addopts from config (these go to passthrough)
        // Note: In a full implementation, we'd parse addopts and apply
        // them to the appropriate fields. For now, just add to passthrough.
        for opt in &config.addopts {
            if !merged.passthrough.contains(opt) {
                merged.passthrough.push(opt.clone());
            }
        }

        merged
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_basic_args() {
        let cli = Cli::try_parse_from(["rpytest"]).unwrap();
        assert!(cli.paths.is_empty());
        assert!(!cli.exitfirst);
    }

    #[test]
    fn exitfirst_means_maxfail_one() {
        for flag in ["-x", "--exitfirst"] {
            let cli = Cli::try_parse_from(["rpytest", flag]).unwrap();
            assert_eq!(cli.effective_maxfail(), Some(1), "{flag}");
        }
    }

    #[test]
    fn no_failure_limit_by_default() {
        let cli = Cli::try_parse_from(["rpytest"]).unwrap();
        assert_eq!(cli.effective_maxfail(), None);
    }

    #[test]
    fn maxfail_alone_is_kept() {
        let cli = Cli::try_parse_from(["rpytest", "--maxfail=3"]).unwrap();
        assert_eq!(cli.effective_maxfail(), Some(3));
    }

    #[test]
    fn last_of_exitfirst_and_maxfail_wins() {
        let cli = Cli::try_parse_from(["rpytest", "-x", "--maxfail", "3"]).unwrap();
        assert_eq!(cli.effective_maxfail(), Some(3));

        let cli = Cli::try_parse_from(["rpytest", "--maxfail", "3", "-x"]).unwrap();
        assert_eq!(cli.effective_maxfail(), Some(1));

        let cli = Cli::try_parse_from(["rpytest", "--maxfail=5", "-x", "--maxfail=2"]).unwrap();
        assert_eq!(cli.effective_maxfail(), Some(2));
    }

    #[test]
    fn parse_keyword_filter() {
        let cli = Cli::try_parse_from(["rpytest", "-k", "test_auth"]).unwrap();
        assert_eq!(cli.keyword, Some("test_auth".to_string()));
    }

    #[test]
    fn parse_marker_filter() {
        let cli = Cli::try_parse_from(["rpytest", "-m", "slow"]).unwrap();
        assert_eq!(cli.marker, Some("slow".to_string()));
    }

    #[test]
    fn parse_combined_flags() {
        let cli = Cli::try_parse_from([
            "rpytest",
            "-k",
            "auth",
            "-m",
            "not slow",
            "-x",
            "--maxfail",
            "3",
            "-vvv",
        ])
        .unwrap();

        assert_eq!(cli.keyword, Some("auth".to_string()));
        assert_eq!(cli.marker, Some("not slow".to_string()));
        // --maxfail 3 comes after -x, so it wins, as in pytest.
        assert!(!cli.exitfirst);
        assert_eq!(cli.maxfail, Some(3));
        assert_eq!(cli.effective_maxfail(), Some(3));
        assert_eq!(cli.verbose, 3);
    }

    #[test]
    fn parse_paths() {
        let cli = Cli::try_parse_from(["rpytest", "tests/", "test_foo.py::test_bar"]).unwrap();
        assert_eq!(cli.paths, vec!["tests/", "test_foo.py::test_bar"]);
    }

    #[test]
    fn parse_collect_only() {
        let cli = Cli::try_parse_from(["rpytest", "--collect-only"]).unwrap();
        assert!(cli.collect_only);

        let cli = Cli::try_parse_from(["rpytest", "--co"]).unwrap();
        assert!(cli.collect_only);
    }

    #[test]
    fn parse_last_failed() {
        let cli = Cli::try_parse_from(["rpytest", "--lf"]).unwrap();
        assert!(cli.last_failed);

        let cli = Cli::try_parse_from(["rpytest", "--last-failed"]).unwrap();
        assert!(cli.last_failed);
    }

    #[test]
    fn parse_failed_first() {
        let cli = Cli::try_parse_from(["rpytest", "--ff"]).unwrap();
        assert!(cli.failed_first);

        let cli = Cli::try_parse_from(["rpytest", "--failed-first"]).unwrap();
        assert!(cli.failed_first);
    }

    #[test]
    fn parse_verbosity() {
        let cli = Cli::try_parse_from(["rpytest", "-v"]).unwrap();
        assert_eq!(cli.verbose, 1);

        let cli = Cli::try_parse_from(["rpytest", "-vv"]).unwrap();
        assert_eq!(cli.verbose, 2);

        let cli = Cli::try_parse_from(["rpytest", "-q"]).unwrap();
        assert_eq!(cli.quiet, 1);

        let cli = Cli::try_parse_from(["rpytest", "-qq"]).unwrap();
        assert_eq!(cli.quiet, 2);
    }

    #[test]
    fn parse_tb_style() {
        let cli = Cli::try_parse_from(["rpytest", "--tb=short"]).unwrap();
        assert_eq!(cli.tb, Some("short".to_string()));
    }

    #[test]
    fn parse_runxfail() {
        let cli = Cli::try_parse_from(["rpytest", "--runxfail"]).unwrap();
        assert!(cli.runxfail);
        assert!(cli.unimplemented_flags().is_empty());
        let cli = Cli::try_parse_from(["rpytest"]).unwrap();
        assert!(!cli.runxfail);
    }

    #[test]
    fn parse_junitxml() {
        let cli = Cli::try_parse_from(["rpytest", "--junitxml", "report.xml"]).unwrap();
        assert_eq!(cli.junitxml, Some(PathBuf::from("report.xml")));
    }

    #[test]
    fn parse_passthrough() {
        let cli =
            Cli::try_parse_from(["rpytest", "-k", "auth", "--", "--some-plugin-flag", "value"])
                .unwrap();

        assert_eq!(cli.keyword, Some("auth".to_string()));
        assert_eq!(cli.passthrough, vec!["--some-plugin-flag", "value"]);
    }

    #[test]
    fn unknown_long_options_are_forwarded_without_separator() {
        let cli = Cli::parse_args(["rpytest", "--cov=src", "tests/"]);
        assert_eq!(cli.passthrough, vec!["--cov=src"]);
        assert_eq!(cli.paths, vec![PathBuf::from("tests/")]);
        assert!(cli.unimplemented_flags().is_empty());
    }

    #[test]
    fn unknown_and_separator_arguments_are_combined_in_order() {
        let cli = Cli::parse_args([
            "rpytest",
            "--cov=src",
            "--",
            "--timeout=30",
            "--hypothesis-seed=123",
        ]);
        assert_eq!(
            cli.passthrough,
            vec!["--cov=src", "--timeout=30", "--hypothesis-seed=123"]
        );
        assert!(cli.unimplemented_flags().is_empty());
    }

    #[test]
    fn parsed_rerun_options_are_forwarded_to_pytest() {
        let cli =
            Cli::try_parse_from(["rpytest", "--reruns", "2", "--reruns-delay", "100"]).unwrap();
        assert_eq!(cli.pytest_args(), vec!["--reruns=2", "--reruns-delay=100"]);
        assert!(cli.unimplemented_flags().is_empty());
    }

    #[test]
    fn parse_rootdir() {
        let cli = Cli::try_parse_from(["rpytest", "--rootdir", "/path/to/project"]).unwrap();
        assert_eq!(cli.rootdir, Some(PathBuf::from("/path/to/project")));
    }

    #[test]
    fn parse_config_file() {
        let cli = Cli::try_parse_from(["rpytest", "-c", "custom_pytest.ini"]).unwrap();
        assert_eq!(cli.config, Some(PathBuf::from("custom_pytest.ini")));
    }

    #[test]
    fn parse_ignore() {
        let cli = Cli::try_parse_from([
            "rpytest",
            "--ignore",
            "tests/slow",
            "--ignore",
            "tests/integration",
        ])
        .unwrap();

        assert_eq!(
            cli.ignore,
            vec![
                PathBuf::from("tests/slow"),
                PathBuf::from("tests/integration")
            ]
        );
    }

    #[test]
    fn parse_workers() {
        let cli = Cli::try_parse_from(["rpytest", "--workers", "4"]).unwrap();
        assert_eq!(cli.workers, Some("4".to_string()));

        let cli = Cli::try_parse_from(["rpytest", "-n", "auto"]).unwrap();
        assert_eq!(cli.workers, Some("auto".to_string()));
    }

    #[test]
    fn parse_rpytest_extensions() {
        let cli = Cli::try_parse_from(["rpytest", "--watch"]).unwrap();
        assert!(cli.watch);

        let cli = Cli::try_parse_from(["rpytest", "--verify-dropin"]).unwrap();
        assert!(cli.verify_dropin);
    }

    #[test]
    fn parse_execution_mode() {
        // Default is auto
        let cli = Cli::try_parse_from(["rpytest"]).unwrap();
        assert_eq!(cli.execution_mode, "auto");

        // Embedded mode
        let cli = Cli::try_parse_from(["rpytest", "--execution-mode", "embedded"]).unwrap();
        assert_eq!(cli.execution_mode, "embedded");

        // Subprocess mode
        let cli = Cli::try_parse_from(["rpytest", "--execution-mode", "subprocess"]).unwrap();
        assert_eq!(cli.execution_mode, "subprocess");

        // Auto mode (explicit)
        let cli = Cli::try_parse_from(["rpytest", "--execution-mode", "auto"]).unwrap();
        assert_eq!(cli.execution_mode, "auto");
    }

    #[test]
    fn parse_execution_mode_invalid() {
        // Invalid mode should fail
        let result = Cli::try_parse_from(["rpytest", "--execution-mode", "invalid"]);
        assert!(result.is_err());
    }

    #[test]
    fn parse_override_ini() {
        let cli =
            Cli::try_parse_from(["rpytest", "-o", "addopts=-v", "-o", "testpaths=tests"]).unwrap();

        assert_eq!(cli.override_ini, vec!["addopts=-v", "testpaths=tests"]);
    }

    fn next_seed(seed: &mut u64) -> u64 {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        *seed
    }

    fn maybe_pick(seed: &mut u64, pool: &[&str]) -> Option<String> {
        let choice = (next_seed(seed) % (pool.len() as u64 + 1)) as usize;
        if choice == pool.len() {
            None
        } else {
            Some(pool[choice].to_string())
        }
    }

    fn random_bool(seed: &mut u64) -> bool {
        next_seed(seed) & 1 == 1
    }

    #[test]
    fn fuzzy_cli_flag_sets() {
        let keywords = ["auth", "billing", "critical", "slow"];
        let markers = ["slow", "fast", "db"];
        let ignore_paths = ["tests/slow", "tests/integration", "tests/api"];
        let base_paths = ["unit", "integration", "e2e"];
        let mut seed = 0x1234_5678_9abc_def0;

        for _case in 0..128 {
            let mut args = Vec::new();

            if let Some(k) = maybe_pick(&mut seed, &keywords) {
                args.push("-k".into());
                args.push(k);
            }

            if let Some(m) = maybe_pick(&mut seed, &markers) {
                args.push("-m".into());
                args.push(m);
            }

            if random_bool(&mut seed) {
                args.push("-x".into());
            }

            if random_bool(&mut seed) {
                let maxfail = (next_seed(&mut seed) % 5) as u32 + 1;
                args.push("--maxfail".into());
                args.push(maxfail.to_string());
            }

            match next_seed(&mut seed) % 3 {
                0 => {}
                1 => {
                    args.push("--workers".into());
                    args.push(((next_seed(&mut seed) % 4) + 1).to_string());
                }
                _ => {
                    args.push("-n".into());
                    args.push("auto".into());
                }
            }

            if let Some(root) = maybe_pick(&mut seed, &base_paths) {
                args.push("--rootdir".into());
                args.push(format!("/tmp/{}", root));
            }

            if random_bool(&mut seed) {
                let config_name =
                    base_paths[(next_seed(&mut seed) % base_paths.len() as u64) as usize];
                args.push("-c".into());
                args.push(format!("{}.ini", config_name));
            }

            if random_bool(&mut seed) {
                let ignore =
                    ignore_paths[(next_seed(&mut seed) % ignore_paths.len() as u64) as usize];
                args.push("--ignore".into());
                args.push(ignore.into());
            }

            if random_bool(&mut seed) {
                let glob_base =
                    base_paths[(next_seed(&mut seed) % base_paths.len() as u64) as usize];
                args.push("--ignore-glob".into());
                args.push(format!("{}*.py", glob_base));
            }

            if random_bool(&mut seed) {
                args.push("--junitxml".into());
                args.push(format!("reports/report_{}.xml", next_seed(&mut seed) % 10));
            }

            if random_bool(&mut seed) {
                args.push("--collect-only".into());
            }
            if random_bool(&mut seed) {
                args.push("--lf".into());
            }
            if random_bool(&mut seed) {
                args.push("--ff".into());
            }
            if random_bool(&mut seed) {
                args.push("--nf".into());
            }

            let verbose = (next_seed(&mut seed) % 3) as usize;
            for _ in 0..verbose {
                args.push("-v".into());
            }

            let quiet = (next_seed(&mut seed) % 3) as usize;
            for _ in 0..quiet {
                args.push("-q".into());
            }

            if random_bool(&mut seed) {
                args.push("--no-header".into());
            }
            if random_bool(&mut seed) {
                args.push("--showlocals".into());
            }
            if random_bool(&mut seed) {
                args.push("--cleanup".into());
            }
            if random_bool(&mut seed) {
                args.push("--watch".into());
            }
            if random_bool(&mut seed) {
                args.push("--verify-dropin".into());
            }

            let path_count = (next_seed(&mut seed) % 3) as usize;
            for _ in 0..path_count {
                let base = base_paths[(next_seed(&mut seed) % base_paths.len() as u64) as usize];
                args.push(format!(
                    "tests/{}_case{}.py",
                    base,
                    next_seed(&mut seed) % 50
                ));
            }

            let mut argv = vec!["rpytest".to_string()];
            argv.extend(args);
            Cli::try_parse_from(argv).expect("fuzzy CLI args should parse");
        }
    }

    #[test]
    fn unimplemented_flags_empty_by_default() {
        let cli = Cli::try_parse_from(["rpytest", "tests/", "-x", "-k", "foo"]).unwrap();
        assert!(cli.unimplemented_flags().is_empty());
    }

    #[test]
    fn unimplemented_flags_lists_each_set_flag_once() {
        let cli = Cli::try_parse_from([
            "rpytest",
            "--lf",
            "--tb",
            "short",
            "--junitxml",
            "out.xml",
            "--ignore",
            "a",
            "--ignore",
            "b",
            "--reruns",
            "2",
        ])
        .unwrap();
        assert_eq!(cli.unimplemented_flags(), vec!["--lf", "--ignore"]);
    }

    #[test]
    fn unimplemented_flags_ignores_defaults_but_not_changed_values() {
        let cli = Cli::try_parse_from([
            "rpytest",
            "--shard-strategy",
            "duration_balanced",
            "--fixture-max-age",
            "600",
        ])
        .unwrap();
        assert!(cli.unimplemented_flags().is_empty());

        let cli = Cli::try_parse_from([
            "rpytest",
            "--shard-strategy",
            "hash",
            "--fixture-max-age",
            "60",
            "--",
            "--some-plugin-flag",
        ])
        .unwrap();
        assert_eq!(
            cli.unimplemented_flags(),
            vec!["--shard-strategy", "--fixture-max-age"]
        );
    }
}
