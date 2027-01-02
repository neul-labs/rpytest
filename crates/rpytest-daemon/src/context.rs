//! Repository context management - handles inventory, collection, and state.

use crate::collector::NativeCollector;
use crate::error::Result;
use crate::executor::{create_executor, create_pooled_executor, ExecutorConfig, TestExecutor};
use crate::fixtures::FixtureManager;
use crate::flakiness::FlakinessTracker;
use crate::models::{ExecutionMode, RerunConfig, RunSummary, TestNode, TestOutcome, TestResult};
use crate::scheduler::TestScheduler;
use crate::storage::DaemonStorage;
use parking_lot::Mutex as PLMutex;
use rpytest_core::inventory::TestFilter;
use rpytest_core::protocol::{FlakinessInfo, FlakinessReport};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};
use tracing::{info, warn};

/// Find a Python interpreter that has pytest installed.
fn find_python_with_pytest(repo_path: &Path) -> PathBuf {
    // 1. Check VIRTUAL_ENV environment variable
    if let Ok(venv) = std::env::var("VIRTUAL_ENV") {
        let venv_python = PathBuf::from(&venv).join("bin").join("python");
        if venv_python.exists() {
            return venv_python;
        }
    }

    // 2. Check for local .venv directory in repo
    let local_venv = repo_path.join(".venv").join("bin").join("python");
    if local_venv.exists() {
        return local_venv;
    }

    // 3. Check for venv directory in repo
    let venv_dir = repo_path.join("venv").join("bin").join("python");
    if venv_dir.exists() {
        return venv_dir;
    }

    // 4. Check PYTHON_PATH env var
    if let Ok(python_path) = std::env::var("PYTHON_PATH") {
        return PathBuf::from(python_path);
    }

    // 5. Fall back to python3
    PathBuf::from("python3")
}

/// Represents a single test node.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestNodeInternal {
    pub node_id: String,
    pub file_path: String,
    pub name: String,
    pub class_name: Option<String>,
    pub line_number: u32,
    pub markers: Vec<String>,
    pub skip: bool,
    pub xfail: bool,
}

/// Execution state for the repository context.
///
/// Currently only supports fixed executor modes. Hybrid auto-switching to
/// pooled mode was removed because it caused test isolation failures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExecutionState {
    /// Running with a single fixed executor mode.
    Fixed { mode: ExecutionMode },
}

impl ExecutionState {
    /// Returns true if the state is using the pooled executor.
    pub fn is_pooled(&self) -> bool {
        matches!(
            self,
            ExecutionState::Fixed {
                mode: ExecutionMode::Pooled
            }
        )
    }

    /// Returns the current execution mode for display/logging purposes.
    pub fn current_mode(&self) -> ExecutionMode {
        match self {
            ExecutionState::Fixed { mode } => *mode,
        }
    }
}

/// Represents a repository execution context.
#[derive(Debug)]
pub struct RepoContext {
    /// Unique context ID
    pub context_id: String,
    /// Repository root path
    pub repo_path: PathBuf,
    /// Python interpreter path
    pub python_path: PathBuf,
    /// Test inventory (node_id -> TestNode)
    inventory: Arc<Mutex<HashMap<String, TestNode>>>,
    /// Inventory hash for cache validation
    pub inventory_hash: String,
    /// Duration history (node_id -> list of durations)
    duration_history: Arc<Mutex<HashMap<String, Vec<u64>>>>,
    /// Outcome history (node_id -> list of outcome strings)
    outcome_history: Arc<Mutex<HashMap<String, Vec<String>>>>,
    /// Scheduler for test ordering
    scheduler: Arc<Mutex<TestScheduler>>,
    /// Test executor (supports both embedded and subprocess modes)
    executor: Arc<PLMutex<Box<dyn TestExecutor>>>,
    /// Execution state machine
    execution_state: ExecutionState,
    /// Native test collector
    native_collector: NativeCollector,
    /// Flakiness tracker
    flakiness_tracker: Arc<Mutex<FlakinessTracker>>,
    /// Fixture manager (planned feature)
    #[allow(dead_code)]
    fixture_manager: Arc<Mutex<FixtureManager>>,
    /// Re-run configuration (planned feature)
    #[allow(dead_code)]
    rerun_config: RerunConfig,
    /// Storage backend
    storage: Option<DaemonStorage>,
    /// Use native collection
    use_native: bool,
    /// Collection time
    pub last_collection_time: f64,
    /// Total runs
    total_runs: u32,
}

impl RepoContext {
    /// Create a new context.
    ///
    /// # Arguments
    /// * `context_id` - Unique identifier for this context
    /// * `repo_path` - Path to the repository root
    /// * `python_path` - Optional path to Python interpreter (auto-detected if None)
    /// * `storage` - Optional storage backend for persistence
    /// * `execution_mode` - Execution mode (Embedded, Subprocess, Pooled, or Auto)
    pub async fn new(
        context_id: &str,
        repo_path: &Path,
        python_path: Option<PathBuf>,
        storage: Option<DaemonStorage>,
        execution_mode: ExecutionMode,
    ) -> Result<Self> {
        let python_path = python_path.unwrap_or_else(|| find_python_with_pytest(repo_path));

        let storage_path = repo_path.join(".rpytest");

        let flakiness_tracker = FlakinessTracker::new(Some(storage_path.join("flakiness.json")));

        // Create executor and determine initial execution state
        let (executor, execution_state): (Box<dyn TestExecutor>, ExecutionState) =
            match execution_mode {
                ExecutionMode::Pooled => {
                    let worker_count = num_cpus::get();
                    info!(
                        "Creating pooled executor with {} workers in {}",
                        worker_count,
                        repo_path.display()
                    );
                    let executor = create_pooled_executor(
                        python_path.clone(),
                        Some(worker_count),
                        repo_path.to_path_buf(),
                    )
                    .await?;
                    (
                        executor,
                        ExecutionState::Fixed {
                            mode: ExecutionMode::Pooled,
                        },
                    )
                }
                ExecutionMode::Auto => {
                    // Auto mode: use subprocess for reliable test isolation.
                    // Pooled mode is available via --execution-mode pooled for projects
                    // that don't share state between workers.
                    info!(
                        "Auto mode: using subprocess executor (use --execution-mode pooled for warm workers)"
                    );
                    let executor =
                        create_executor(ExecutionMode::Subprocess, python_path.clone(), repo_path)?;
                    (
                        executor,
                        ExecutionState::Fixed {
                            mode: ExecutionMode::Subprocess,
                        },
                    )
                }
                other => {
                    let executor = create_executor(other, python_path.clone(), repo_path)?;
                    let mode = match executor.execution_mode() {
                        "embedded" => ExecutionMode::Embedded,
                        "pooled" => ExecutionMode::Pooled,
                        _ => ExecutionMode::Subprocess,
                    };
                    (executor, ExecutionState::Fixed { mode })
                }
            };

        info!(
            "Created context {} with {} executor (state: {:?})",
            context_id,
            executor.execution_mode(),
            execution_state
        );

        Ok(RepoContext {
            context_id: context_id.to_string(),
            repo_path: repo_path.to_path_buf(),
            python_path,
            inventory: Arc::new(Mutex::new(HashMap::new())),
            inventory_hash: String::new(),
            duration_history: Arc::new(Mutex::new(HashMap::new())),
            outcome_history: Arc::new(Mutex::new(HashMap::new())),
            scheduler: Arc::new(Mutex::new(TestScheduler::new())),
            executor: Arc::new(PLMutex::new(executor)),
            execution_state,
            native_collector: NativeCollector::new(repo_path),
            flakiness_tracker: Arc::new(Mutex::new(flakiness_tracker)),
            fixture_manager: Arc::new(Mutex::new(FixtureManager::new())),
            rerun_config: RerunConfig::default(),
            storage,
            use_native: true,
            last_collection_time: 0.0,
            total_runs: 0,
        })
    }

    /// Collect tests using cached inventory or in-process collection.
    pub fn collect(&mut self, force: bool) -> Result<(usize, u64)> {
        let start_time = SystemTime::now();
        let start_secs = start_time
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_secs_f64();

        // Check if we can use cached inventory
        if !force {
            if let Some(ref storage) = self.storage {
                let cached_inventory = storage.get_all_inventory()?;
                if !cached_inventory.is_empty() {
                    let mut inventory = self.inventory.lock().unwrap();
                    for node in cached_inventory {
                        inventory.insert(node.node_id.clone(), node);
                    }
                    self.inventory_hash = self.compute_hash();
                    self.last_collection_time = start_secs;
                    let duration_ms =
                        start_time.elapsed().unwrap_or(Duration::ZERO).as_millis() as u64;
                    return Ok((inventory.len(), duration_ms));
                }
            }
        }

        // Collect using native collector
        if self.use_native {
            let collection = self.native_collector.collect_detailed()?;
            let mut nodes: Vec<TestNode> = collection
                .nodes
                .into_iter()
                .map(|test| TestNode {
                    node_id: test.node_id,
                    file_path: test.file_path,
                    name: test.name,
                    class_name: test.class_name,
                    line_number: test.line_number,
                    markers: test.markers,
                    skip: test.skip,
                    xfail: test.xfail,
                })
                .collect();

            // Let pytest name the tests static collection is not sure about.
            let targets = match &collection.whole_suite_reason {
                Some(reason) => {
                    info!("Collecting the whole suite with pytest: {}", reason);
                    Some(Vec::new())
                }
                None if !collection.pytest_files.is_empty() => {
                    info!(
                        "Collecting {} files with pytest because their test IDs depend on runtime values",
                        collection.pytest_files.len()
                    );
                    Some(collection.pytest_files)
                }
                None => None,
            };
            if let Some(targets) = targets {
                if std::env::var_os("RPYTEST_FAKE_PYTEST").is_some() {
                    warn!("RPYTEST_FAKE_PYTEST is set: keeping static test IDs");
                } else {
                    match crate::pytest_collect::collect(
                        &self.python_path,
                        &self.repo_path,
                        &targets,
                    ) {
                        Ok(pytest_nodes) => {
                            if targets.is_empty() {
                                nodes = pytest_nodes;
                            } else {
                                let files: std::collections::HashSet<&str> =
                                    targets.iter().map(String::as_str).collect();
                                nodes.retain(|node| !files.contains(node.file_path.as_str()));
                                nodes.extend(pytest_nodes);
                            }
                        }
                        Err(e) => warn!(
                            "pytest collection failed, so test IDs from static collection are used and may not match pytest's: {}",
                            e
                        ),
                    }
                }
            }

            let mut inventory = self.inventory.lock().unwrap();
            inventory.clear();
            for node in nodes {
                inventory.insert(node.node_id.clone(), node);
            }

            // Save to storage using batch operation (much faster than individual saves)
            if let Some(ref storage) = self.storage {
                storage.clear_inventory()?;
                let nodes: Vec<TestNode> = inventory.values().cloned().collect();
                storage.save_test_nodes_batch(&nodes)?;
            }
        } else {
            // Fall back to pytest collection (not implemented in pure Rust yet)
            warn!("Pytest collection not yet implemented in pure Rust daemon");
        }

        self.inventory_hash = self.compute_hash();
        self.last_collection_time = start_secs;

        let duration_ms = start_time.elapsed().unwrap_or(Duration::ZERO).as_millis() as u64;

        info!(
            "Collected {} tests in {}ms",
            self.inventory.lock().unwrap().len(),
            duration_ms
        );

        Ok((self.inventory.lock().unwrap().len(), duration_ms))
    }

    /// Get all test node IDs.
    pub fn get_node_ids(&self) -> Vec<String> {
        self.inventory.lock().unwrap().keys().cloned().collect()
    }

    /// Get all test nodes.
    pub fn get_inventory(&self) -> Vec<TestNode> {
        self.inventory.lock().unwrap().values().cloned().collect()
    }

    /// Get test node by ID.
    pub fn get_test_node(&self, node_id: &str) -> Option<TestNode> {
        self.inventory.lock().unwrap().get(node_id).cloned()
    }

    /// Filter tests by keyword.
    pub fn filter_by_keyword(&self, keyword: &str) -> Vec<TestNode> {
        self.filter_tests(Some(keyword), None).unwrap_or_default()
    }

    /// Filter tests by marker.
    pub fn filter_by_marker(&self, marker: &str) -> Vec<TestNode> {
        self.filter_tests(None, Some(marker)).unwrap_or_default()
    }

    pub(crate) fn filter_tests(
        &self,
        keyword: Option<&str>,
        marker: Option<&str>,
    ) -> std::result::Result<Vec<TestNode>, String> {
        let filter = TestFilter::parse(keyword, marker)?;
        Ok(self
            .inventory
            .lock()
            .unwrap()
            .values()
            .filter(|n| filter.matches(&n.node_id, std::slice::from_ref(&n.name), &n.markers))
            .cloned()
            .collect())
    }

    /// Run tests and return results.
    pub async fn run_tests(
        &mut self,
        node_ids: &[String],
        workers: Option<u32>,
        maxfail: Option<u32>,
    ) -> Result<RunSummary> {
        self.run_tests_with_junit(node_ids, workers, maxfail, None, None, false)
            .await
    }

    pub(crate) async fn run_tests_with_junit(
        &mut self,
        node_ids: &[String],
        workers: Option<u32>,
        maxfail: Option<u32>,
        junit_dir: Option<PathBuf>,
        tb: Option<String>,
        runxfail: bool,
    ) -> Result<RunSummary> {
        self.total_runs += 1;

        // Configure executor
        let mut config = ExecutorConfig::new();
        config.workers = workers;
        config.maxfail = maxfail;
        let report_skips = junit_dir.is_some();
        config.junit_dir = junit_dir;
        config.extra_args = pytest_extra_args(tb, runxfail);
        {
            let mut executor = self.executor.lock();
            executor.configure(config);
        }

        // Separate pre-skipped tests from runnable tests
        let (runnable_node_ids, pre_skipped_node_ids): (Vec<String>, Vec<String>) = {
            let inventory = self.inventory.lock().unwrap();
            let mut runnable = Vec::with_capacity(node_ids.len());
            let mut pre_skipped = Vec::new();

            for node_id in node_ids {
                if let Some(node) = inventory.get(node_id) {
                    // Let pytest record the actual skip reason in its JUnit report.
                    if node.skip && !report_skips {
                        pre_skipped.push(node_id.clone());
                    } else {
                        runnable.push(node_id.clone());
                    }
                } else {
                    // Node not in inventory - run it anyway (might be a new test)
                    runnable.push(node_id.clone());
                }
            }
            (runnable, pre_skipped)
        };

        // Update scheduler with latest durations
        {
            let durations: Vec<(String, u64)> = {
                let history = self.duration_history.lock().unwrap();
                history
                    .iter()
                    .filter_map(|(node_id, durations)| {
                        durations.last().map(|d| (node_id.clone(), *d))
                    })
                    .collect()
            };

            let mut scheduler = self.scheduler.lock().unwrap();
            for (node_id, duration) in durations {
                scheduler.update_duration(&node_id, duration);
            }
        }

        // Run tests (excluding pre-skipped ones)
        let executor = self.executor.clone();
        let start_time = SystemTime::now();
        let (results, report) = {
            let executor = executor.lock();
            let results = executor.run_tests(&runnable_node_ids).await;
            (results, executor.take_report())
        };

        // Process results
        let mut passed = 0;
        let mut failed = 0;
        let mut skipped = 0;
        let mut errors = 0;

        for result in &results {
            // Update duration history
            {
                let mut durations = self.duration_history.lock().unwrap();
                let entry = durations.entry(result.node_id.clone()).or_default();
                entry.push(result.duration_ms);
                if entry.len() > 10 {
                    *entry = entry[entry.len() - 10..].to_vec();
                }
            }

            // Update outcome history
            {
                let mut outcomes = self.outcome_history.lock().unwrap();
                let entry = outcomes.entry(result.node_id.clone()).or_default();
                entry.push(result.outcome.clone().into());
            }

            // Update flakiness tracker
            {
                let mut tracker = self.flakiness_tracker.lock().unwrap();
                tracker.record_outcome(
                    &result.node_id,
                    result.outcome.clone(),
                    result.message.as_deref(),
                );
            }

            // Update scheduler
            {
                let mut scheduler = self.scheduler.lock().unwrap();
                scheduler.update_duration(&result.node_id, result.duration_ms);
            }

            // Count outcomes
            match result.outcome {
                TestOutcome::Passed => passed += 1,
                TestOutcome::Failed => failed += 1,
                TestOutcome::Skipped => skipped += 1,
                TestOutcome::Error => errors += 1,
                TestOutcome::Xfail => {
                    // Expected failure that failed - don't count as passed or failed
                }
                TestOutcome::Xpass => {
                    // Expected failure that passed - don't count as passed to match pytest behavior
                }
            }
        }

        // Add pre-skipped tests (those with skip marker from collection) to skipped count
        skipped += pre_skipped_node_ids.len();

        // Save state
        self.save_state()?;

        let duration_ms = start_time.elapsed().unwrap_or(Duration::ZERO).as_millis() as u64;

        let mut all_results = results.clone();
        all_results.extend(pre_skipped_node_ids.into_iter().map(|node_id| TestResult {
            node_id,
            outcome: TestOutcome::Skipped,
            duration_ms: 0,
            message: None,
            stdout: None,
            stderr: None,
        }));
        let problems = results
            .into_iter()
            .filter(|r| matches!(r.outcome, TestOutcome::Failed | TestOutcome::Error))
            .collect();

        Ok(RunSummary {
            total: passed + failed + skipped + errors,
            passed,
            failed,
            skipped,
            errors,
            duration_ms,
            problems,
            results: all_results,
            report,
        })
    }

    /// Save context state to storage.
    fn save_state(&self) -> Result<()> {
        if let Some(ref storage) = self.storage {
            // Save flakiness data (uses buffered writes)
            let mut tracker = self.flakiness_tracker.lock().unwrap();
            tracker.flush_if_dirty()?;

            // Save duration history in a single batch operation
            let durations = self.duration_history.lock().unwrap();
            let histories: Vec<(&str, &[u64])> = durations
                .iter()
                .map(|(id, d)| (id.as_str(), d.as_slice()))
                .collect();
            storage.save_duration_history_batch(&histories)?;
        }
        Ok(())
    }

    /// Compute inventory hash.
    fn compute_hash(&self) -> String {
        let inventory = self.inventory.lock().unwrap();
        let mut ids: Vec<&String> = inventory.keys().collect();
        ids.sort();

        let mut hasher = Sha256::default();
        for id in ids {
            hasher.update(id.as_bytes());
        }

        hex::encode(hasher.finalize())
    }

    /// Get scheduler status.
    pub fn get_scheduler_status(&self) -> serde_json::Value {
        let scheduler = self.scheduler.lock().unwrap();
        serde_json::json!({
            "tracked_tests": scheduler.tracked_count(),
            "default_duration_ms": scheduler.default_duration_ms,
        })
    }

    /// Get the typed flakiness report for all tracked tests.
    pub fn get_flakiness_report(&self) -> FlakinessReport {
        let tracker = self.flakiness_tracker.lock().unwrap();
        let flaky_tests = tracker
            .get_flaky_tests()
            .into_iter()
            .map(Self::serialize_flakiness_record)
            .collect();
        let unstable_tests = tracker
            .get_unstable_tests()
            .into_iter()
            .map(Self::serialize_flakiness_record)
            .collect();

        FlakinessReport {
            flaky_tests,
            unstable_tests,
            stable_count: tracker.stable_count(),
            total_tracked: tracker.total_tracked(),
        }
    }

    fn serialize_flakiness_record(record: &crate::models::FlakinessRecord) -> FlakinessInfo {
        let failure_count = record
            .outcomes
            .iter()
            .filter(|outcome| outcome.as_str() == "failed" || outcome.as_str() == "error")
            .count();
        let failure_rate = if record.outcomes.is_empty() {
            0.0
        } else {
            failure_count as f64 / record.outcomes.len() as f64
        };

        FlakinessInfo {
            node_id: record.node_id.clone(),
            failure_rate,
            flaky_streak: record.flaky_streak,
            total_runs: record.total_runs,
            consecutive_failures: record.consecutive_failures,
            consecutive_passes: record.consecutive_passes,
        }
    }

    #[cfg(test)]
    pub(crate) fn record_flakiness_outcome_for_test(&self, node_id: &str, outcome: TestOutcome) {
        self.flakiness_tracker
            .lock()
            .unwrap()
            .record_outcome(node_id, outcome, None);
    }

    /// Get the current execution state.
    pub fn execution_state(&self) -> &ExecutionState {
        &self.execution_state
    }

    /// Get the current execution mode.
    pub fn execution_mode(&self) -> ExecutionMode {
        self.execution_state.current_mode()
    }
}

/// Arguments the request adds to pytest's command line, for every execution mode.
fn pytest_extra_args(tb: Option<String>, runxfail: bool) -> Vec<String> {
    let mut extra_args = Vec::new();
    if let Some(style) = tb {
        extra_args.push(format!("--tb={}", style));
    }
    if runxfail {
        extra_args.push("--runxfail".to_string());
    }
    extra_args
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_flakiness_history_has_zero_failure_rate() {
        let record = crate::models::FlakinessRecord {
            node_id: "test_empty".to_string(),
            outcomes: Vec::new(),
            consecutive_failures: 0,
            consecutive_passes: 0,
            flaky_streak: 0,
            total_runs: 0,
            last_failure_message: None,
            stability: crate::models::StabilityState::Unknown,
        };

        let info = RepoContext::serialize_flakiness_record(&record);
        assert_eq!(info.failure_rate, 0.0);
    }

    #[test]
    fn runxfail_is_added_to_pytest_args() {
        assert!(pytest_extra_args(None, false).is_empty());
        assert_eq!(
            pytest_extra_args(None, true),
            vec!["--runxfail".to_string()]
        );
        assert_eq!(
            pytest_extra_args(Some("short".to_string()), true),
            vec!["--tb=short".to_string(), "--runxfail".to_string()]
        );
        assert_eq!(
            pytest_extra_args(Some("line".to_string()), false),
            vec!["--tb=line".to_string()]
        );
    }
}
