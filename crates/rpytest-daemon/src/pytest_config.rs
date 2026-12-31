//! The parts of a project's pytest configuration that decide which files are
//! collected and how their tests are named.
//!
//! Static collection only follows pytest's defaults. When the configuration
//! changes discovery or naming in ways it does not model, `needs_pytest`
//! says so and the caller lets pytest collect the whole suite.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Settings read from the first pytest configuration file in the rootdir.
#[derive(Debug, Default, Clone)]
pub struct PytestConfig {
    /// Values by key. List values from TOML are joined with spaces.
    values: HashMap<String, Vec<String>>,
    /// Name of the file the settings came from, for log messages.
    pub source: Option<String>,
}

/// Settings that change discovery or naming in ways static collection does
/// not reproduce.
const UNMODELLED_KEYS: &[&str] = &[
    "python_files",
    "python_classes",
    "python_functions",
    "norecursedirs",
    "collect_imported_tests",
    "disable_test_id_escaping_and_forfeit_all_rights_to_community_support",
    "consider_namespace_packages",
];

/// `addopts` options that do not change which tests exist or their IDs.
const NEUTRAL_OPTIONS: &[&str] = &[
    "-q",
    "--quiet",
    "-v",
    "--verbose",
    "-r",
    "--strict-markers",
    "--strict-config",
    "--strict",
    "--tb",
    "-l",
    "--showlocals",
    "-s",
    "--capture",
    "-x",
    "--exitfirst",
    "--maxfail",
    "--durations",
    "--durations-min",
    "--color",
    "--code-highlight",
    "--no-header",
    "--no-summary",
    "-W",
    "--pythonwarnings",
    "--disable-warnings",
    "--disable-pytest-warnings",
    "--import-mode",
    "--runxfail",
    "--show-capture",
    "--full-trace",
    "--basetemp",
    "--cache-clear",
    "--junitxml",
    "--junit-xml",
    "--junit-prefix",
    "--log-level",
    "--log-format",
    "--log-date-format",
    "--log-cli-level",
    "--log-cli-format",
    "--log-cli-date-format",
    "--log-file",
    "--log-file-level",
    "--log-file-format",
    "--log-file-date-format",
    "--cov",
    "--cov-report",
    "--cov-config",
    "--cov-branch",
    "--cov-fail-under",
    "--cov-append",
    "--cov-context",
    "--hypothesis-seed",
    "--no-cov",
    "--no-cov-on-fail",
    "-n",
    "--numprocesses",
    "--dist",
    "--maxprocesses",
    "--timeout",
    "--timeout-method",
    "--asyncio-mode",
    "--html",
    "--self-contained-html",
    "--reruns",
    "--reruns-delay",
    "--instafail",
];

/// Neutral options whose value may be given as the next argument.
const OPTIONS_WITH_VALUE: &[&str] = &[
    "-r",
    "--tb",
    "--capture",
    "--maxfail",
    "--durations",
    "--durations-min",
    "--color",
    "--code-highlight",
    "-W",
    "--pythonwarnings",
    "--import-mode",
    "--show-capture",
    "--basetemp",
    "--junitxml",
    "--junit-xml",
    "--junit-prefix",
    "--log-level",
    "--log-format",
    "--log-date-format",
    "--log-cli-level",
    "--log-cli-format",
    "--log-cli-date-format",
    "--log-file",
    "--log-file-level",
    "--log-file-format",
    "--log-file-date-format",
    "--cov",
    "--cov-report",
    "--cov-config",
    "--cov-fail-under",
    "--cov-context",
    "--hypothesis-seed",
    "-n",
    "--numprocesses",
    "--dist",
    "--maxprocesses",
    "--timeout",
    "--timeout-method",
    "--asyncio-mode",
    "--html",
    "--reruns",
    "--reruns-delay",
];

impl PytestConfig {
    /// Read the configuration pytest would use for `rootdir`, checking the
    /// files in pytest's order.
    pub fn load(rootdir: &Path) -> Self {
        for (name, section) in [
            ("pytest.ini", "pytest"),
            (".pytest.ini", "pytest"),
            ("pyproject.toml", ""),
            ("tox.ini", "pytest"),
            ("setup.cfg", "tool:pytest"),
        ] {
            let Ok(text) = std::fs::read_to_string(rootdir.join(name)) else {
                continue;
            };
            let values = if name == "pyproject.toml" {
                parse_pyproject(&text)
            } else {
                parse_ini_section(&text, section)
            };
            // pytest.ini is the config file even when the section is empty.
            if let Some(values) = values {
                return PytestConfig {
                    values,
                    source: Some(name.to_string()),
                };
            }
            if name.ends_with("pytest.ini") {
                return PytestConfig {
                    values: HashMap::new(),
                    source: Some(name.to_string()),
                };
            }
        }
        PytestConfig::default()
    }

    /// `testpaths`, split into entries.
    pub fn testpaths(&self) -> Vec<String> {
        self.values
            .get("testpaths")
            .map(|vals| {
                vals.iter()
                    .flat_map(|v| v.split_whitespace())
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// A reason the whole suite must be collected by pytest, if any.
    pub fn needs_pytest(&self) -> Option<String> {
        for key in UNMODELLED_KEYS {
            if self.values.contains_key(*key) {
                return Some(format!("`{}` is set", key));
            }
        }
        if self.testpaths().iter().any(|p| p.contains(['*', '?', '['])) {
            return Some("`testpaths` uses a glob".to_string());
        }
        let addopts: Vec<String> = self
            .values
            .get("addopts")
            .map(|vals| vals.iter().flat_map(|v| split_args(v)).collect())
            .unwrap_or_default();
        if let Some(option) = unmodelled_option(&addopts) {
            return Some(format!("`addopts` contains `{}`", option));
        }
        if let Ok(env) = std::env::var("PYTEST_ADDOPTS") {
            if let Some(option) = unmodelled_option(&split_args(&env)) {
                return Some(format!("PYTEST_ADDOPTS contains `{}`", option));
            }
        }
        None
    }

    /// Whether extra CLI/plugin arguments require pytest's own collection.
    pub fn needs_pytest_with_args(&self, args: &[String]) -> Option<String> {
        self.needs_pytest().or_else(|| {
            unmodelled_option(args).map(|option| format!("command line contains `{}`", option))
        })
    }
}

/// The first argument that may change which tests exist or their IDs.
fn unmodelled_option(args: &[String]) -> Option<String> {
    let mut expects_value = false;
    for arg in args {
        if !arg.starts_with('-') {
            if expects_value {
                expects_value = false;
                continue;
            }
            // A positional argument selects paths.
            return Some(arg.clone());
        }
        let name = arg.split('=').next().unwrap_or(arg);
        // Short options can carry their value: `-ra`, `-n4`, `-Werror`, `-vv`.
        let base = if !name.starts_with("--") && name.len() > 2 {
            &name[..2]
        } else {
            name
        };
        if !NEUTRAL_OPTIONS.contains(&base) {
            return Some(arg.clone());
        }
        expects_value = base == name && !arg.contains('=') && OPTIONS_WITH_VALUE.contains(&base);
    }
    None
}

/// Split an option string the way `shlex.split` does for simple cases.
fn split_args(text: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut in_token = false;
    let mut quote: Option<char> = None;
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => current.push(c),
            None if c == '\'' || c == '"' => {
                quote = Some(c);
                in_token = true;
            }
            None if c == '\\' => {
                if let Some(next) = chars.next() {
                    current.push(next);
                }
                in_token = true;
            }
            None if c.is_whitespace() => {
                if in_token {
                    args.push(std::mem::take(&mut current));
                    in_token = false;
                }
            }
            None => {
                current.push(c);
                in_token = true;
            }
        }
    }

    if in_token {
        args.push(current);
    }
    args
}

/// Read `[section]` of an INI file, joining continuation lines.
fn parse_ini_section(text: &str, section: &str) -> Option<HashMap<String, Vec<String>>> {
    let mut values: HashMap<String, Vec<String>> = HashMap::new();
    let mut in_section = false;
    let mut found = false;
    let mut last_key: Option<String> = None;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_section = &trimmed[1..trimmed.len() - 1] == section;
            found |= in_section;
            last_key = None;
            continue;
        }
        if !in_section || trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';')
        {
            continue;
        }
        if line.starts_with(char::is_whitespace) {
            if let Some(key) = &last_key {
                values
                    .entry(key.clone())
                    .or_default()
                    .push(trimmed.to_string());
            }
            continue;
        }
        if let Some((key, value)) = trimmed.split_once(['=', ':']) {
            let key = key.trim().to_string();
            let value = value.trim();
            let entry = values.entry(key.clone()).or_default();
            if !value.is_empty() {
                entry.push(value.to_string());
            }
            last_key = Some(key);
        }
    }
    found.then_some(values)
}

/// Read `[tool.pytest.ini_options]`, or pytest 9's native `[tool.pytest]`.
fn parse_pyproject(text: &str) -> Option<HashMap<String, Vec<String>>> {
    let doc: toml::Value = text.parse().ok()?;
    let pytest = doc.get("tool")?.get("pytest")?;
    let table = match pytest.get("ini_options") {
        Some(ini) => ini.as_table()?,
        None => pytest.as_table()?,
    };
    let mut values = HashMap::new();
    for (key, value) in table {
        let entries = match value {
            toml::Value::String(s) => vec![s.clone()],
            toml::Value::Array(items) => items
                .iter()
                .map(|item| match item {
                    toml::Value::String(s) => s.clone(),
                    other => other.to_string(),
                })
                .collect(),
            other => vec![other.to_string()],
        };
        values.insert(key.clone(), entries);
    }
    Some(values)
}

/// pytest's default `norecursedirs` patterns, plus virtualenv detection.
pub fn is_ignored_dir(path: &Path) -> bool {
    let Some(name) = path.file_name().map(|n| n.to_string_lossy()) else {
        return false;
    };
    name.starts_with('.')
        || name.ends_with(".egg")
        || matches!(
            name.as_ref(),
            "_darcs"
                | "build"
                | "CVS"
                | "dist"
                | "node_modules"
                | "venv"
                | "{arch}"
                | "__pycache__"
        )
        || path.join("pyvenv.cfg").is_file()
        || path.join("bin").join("activate").is_file()
        || path.join("Scripts").join("activate").is_file()
}

/// The paths pytest starts collecting from when run without arguments.
pub fn collection_roots(rootdir: &Path, config: &PytestConfig) -> Vec<PathBuf> {
    let roots: Vec<PathBuf> = config
        .testpaths()
        .iter()
        .map(|p| rootdir.join(p))
        .filter(|p| p.exists())
        .collect();
    if roots.is_empty() {
        vec![rootdir.to_path_buf()]
    } else {
        roots
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(file: &str, text: &str) -> PytestConfig {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(file), text).unwrap();
        PytestConfig::load(dir.path())
    }

    #[test]
    fn reads_pyproject_ini_options() {
        let cfg = config(
            "pyproject.toml",
            "[tool.pytest.ini_options]\naddopts = \"-ra -q --strict-markers\"\ntestpaths = [\"tests\"]\n",
        );
        assert_eq!(cfg.testpaths(), ["tests"]);
        assert_eq!(cfg.needs_pytest(), None);
    }

    #[test]
    fn reads_ini_files_with_continuation_lines() {
        let cfg = config(
            "setup.cfg",
            "[metadata]\nname = x\n[tool:pytest]\ntestpaths =\n    tests\n    more\n",
        );
        assert_eq!(cfg.testpaths(), ["tests", "more"]);
        let cfg = config("tox.ini", "[pytest]\npython_files = check_*.py\n");
        assert!(cfg.needs_pytest().is_some());
    }

    #[test]
    fn selection_options_in_addopts_need_pytest() {
        for addopts in [
            "-m 'not slow'",
            "-k foo",
            "--doctest-modules",
            "-p no:randomly",
            "--ignore=tests/x",
            "tests",
        ] {
            let cfg = config("pytest.ini", &format!("[pytest]\naddopts = {}\n", addopts));
            assert!(cfg.needs_pytest().is_some(), "{addopts}");
        }
        for addopts in [
            "-ra -q",
            "-n auto --dist loadscope",
            "-W error --tb=short -vv",
            "--cov src --cov-report term",
        ] {
            let cfg = config("pytest.ini", &format!("[pytest]\naddopts = {}\n", addopts));
            assert_eq!(cfg.needs_pytest(), None, "{addopts}");
        }
    }

    #[test]
    fn plugin_arguments_force_pytest_collection_only_when_not_neutral() {
        let config = PytestConfig::default();
        assert_eq!(
            config.needs_pytest_with_args(&["--cov=src".to_string()]),
            None
        );
        assert_eq!(
            config.needs_pytest_with_args(&["--timeout=30".to_string()]),
            None
        );
        assert!(config
            .needs_pytest_with_args(&["--ds=settings".to_string()])
            .is_some());
    }

    #[test]
    fn default_norecursedirs() {
        let dir = tempfile::tempdir().unwrap();
        for name in [".git", "build", "dist", "pkg.egg", "node_modules", "venv"] {
            assert!(is_ignored_dir(&dir.path().join(name)), "{name}");
        }
        let env = dir.path().join("myenv");
        std::fs::create_dir(&env).unwrap();
        std::fs::write(env.join("pyvenv.cfg"), "").unwrap();
        assert!(is_ignored_dir(&env));
        assert!(!is_ignored_dir(&dir.path().join("tests")));
    }
}
