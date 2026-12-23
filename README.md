# rpytest

[![Crates.io](https://img.shields.io/crates/v/rpytest.svg)](https://crates.io/crates/rpytest)
[![npm](https://img.shields.io/npm/v/rpytest.svg)](https://www.npmjs.com/package/rpytest)
[![PyPI](https://img.shields.io/pypi/v/rpytest.svg)](https://pypi.org/project/rpytest/)
[![License](https://img.shields.io/crates/l/rpytest.svg)](https://github.com/neul-labs/rpytest#license)
[![Documentation](https://img.shields.io/badge/docs-neullabs.com-blue)](https://docs.neullabs.com/rpytest)

**Run your pytest suite faster. Change nothing.**

rpytest is a Rust-powered, drop-in replacement for `pytest` that eliminates startup and collection overhead while keeping your existing tests, fixtures, and plugins completely untouched.

**[Website](https://rpytest.neullabs.com)** · **[Documentation](https://docs.neullabs.com/rpytest)** · **[GitHub](https://github.com/neul-labs/rpytest)**

```bash
# Install and run - that's it
pip install rpytest
rpytest
```

## Why rpytest?

| Metric | pytest | rpytest | Improvement |
|--------|--------|---------|-------------|
| Wall clock (480 tests) | 2.91s | 1.55s | **1.9x faster** |
| CLI memory usage | 35.8 MB | 6.2 MB | **5.8x less** |

The speed comes from a persistent daemon that keeps Python warm between runs. No more paying interpreter startup costs on every invocation.

## Installation

```bash
# Via pip (recommended)
pip install rpytest

# Via Homebrew (macOS / Linux)
brew tap neul-labs/tap
brew install rpytest

# Via npm
npm install -g rpytest

# Via cargo (installs both the CLI and the daemon)
cargo install rpytest rpytest-daemon

# From source
git clone https://github.com/neul-labs/rpytest.git
cd rpytest
cargo install --path crates/rpytest
cargo install --path crates/rpytest-daemon
```

> **Note:** rpytest requires the `rpytest-daemon` binary to function. Both packages
> must be installed when using `cargo install`. Release archives, Homebrew, pip and
> npm include the daemon from the release after 0.1.3; with 0.1.3 or earlier, also
> run `cargo install rpytest-daemon`. rpytest looks for the daemon next to its own
> binary first, then on `PATH`.

The daemon runs pytest in subprocesses and does not need `libpython`, so the
default build works with any Python 3 that has pytest installed. The optional
in-process executor (`--execution-mode embedded`) is behind the
`embedded-python` feature:

```bash
cargo install rpytest-daemon --features embedded-python
```

That build links `libpython` through PyO3, so it needs the Python development
library when compiling (for example `python3-dev` on Debian and Ubuntu). On
Linux the build records the interpreter's library directory as an rpath, so the
daemon starts without `LD_LIBRARY_PATH`. If you later move or remove that
Python, rebuild the daemon.

## Usage

rpytest mirrors pytest's CLI exactly. If you know pytest, you know rpytest.

```bash
# Run all tests
rpytest

# Run specific tests
rpytest tests/test_api.py::test_login

# Filter by keyword or marker
rpytest -k "auth" -m "not slow"

# Parallel execution (pytest-xdist compatible, no plugin needed)
rpytest -n auto

# Watch mode for TDD
rpytest --watch

# Verify identical behavior to pytest
rpytest --verify-dropin
```

## Key Features

### Instant Startup
The first run spawns a background daemon. Every subsequent run is a fast RPC call—no interpreter startup, no re-importing your test modules.

### Full pytest Compatibility
- The common pytest flags work as in pytest: test paths and node IDs, `-k`, `-m`,
  `-x`, `--maxfail`, `-v`/`-q`, `--tb`, `--collect-only` and `--junitxml`
- Some flags are accepted but not acted on yet, and rpytest warns when you pass
  one: `--lf`, `--ff`, `--nf`, `--showlocals`, `-r`, `--ignore`, `--ignore-glob`,
  `--override-ini`, `-p`, `--durations`, `--durations-min`, `--capture`, `--pdb`,
  `--trace`, `--reruns`, `--reruns-delay`, `--only-rerun-flaky`, `--flaky-report`,
  `--shard`, `--total-shards`, `--shard-strategy`, `--reuse-fixtures`,
  `--fixture-max-age` and arguments after `--`
- Your plugins, fixtures, and conftest.py files run unchanged
- `pytest.ini`, `pyproject.toml`, and `tox.ini` configs are respected
- Exit codes and JUnit XML match pytest exactly

### Built-in Parallelism
```bash
rpytest -n 4  # Run on 4 workers
rpytest -n auto  # Auto-detect based on CPU cores
```

No pytest-xdist required. Duration-aware load balancing included.

### Watch Mode
```bash
rpytest --watch
```

File changes trigger automatic re-runs of affected tests.

### Flakiness Detection
```bash
rpytest --reruns 3  # Auto-retry failed tests
rpytest --flaky-report  # See which tests are flaky
```

### Sharding for CI
```bash
rpytest --shard 0 --total-shards 4  # Perfect for parallel CI jobs
```

## How It Works

1. **First run**: Spawns a Python daemon that collects your test suite once
2. **Subsequent runs**: Rust CLI filters tests and dispatches to warm Python workers
3. **Results stream back** in real-time for instant feedback

The daemon persists between runs, so repeated invocations (TDD loops, CI retries, `--last-failed`) skip all the startup work.

## Daemon Management

```bash
rpytest --daemon-status  # Check health
rpytest --daemon-stop    # Stop the daemon
rpytest --cleanup        # Clean stale contexts
```

## Drop-in Guarantee

Run the verification harness to confirm identical behavior:

```bash
rpytest --verify-dropin
```

This runs both pytest and rpytest on your suite and compares collection counts, pass/fail results, and exit codes.

## Configuration

rpytest reads your existing pytest configuration—no new config files needed:
- `pytest.ini`
- `pyproject.toml` (`[tool.pytest.ini_options]`)
- `tox.ini`
- `setup.cfg`

## Documentation

Full documentation at [docs.neullabs.com/rpytest](https://docs.neullabs.com/rpytest)

## Contributing

New contributors are welcome. Pick a [good first issue](https://github.com/neul-labs/rpytest/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22), comment "I'd like to take this", and see [CONTRIBUTING.md](CONTRIBUTING.md) for how to build, test and open a PR.

Contributions welcome!

```bash
git clone https://github.com/neul-labs/rpytest.git
cd rpytest
cargo build
cargo test
```

## Part of the Neul Labs toolchain

Explore the rest of the Neul Labs developer tools:

| Project | Description |
| --- | --- |
| [rjest](https://github.com/neul-labs/rjest) | A blazing-fast, Jest-compatible test runner with a warm Rust daemon. |
| [rninja](https://github.com/neul-labs/rninja) | Drop-in Ninja replacement with built-in caching. |
| [gity](https://github.com/neul-labs/gity) | Make large Git repositories feel instant. |
| [stkd](https://github.com/neul-labs/stkd) | Stacked diffs for GitHub and GitLab. |
| [grite](https://github.com/neul-labs/grite) | The issue tracker that lives in your repo. Built for AI agents. |

Learn more at [neullabs.com](https://www.neullabs.com).

## License

Licensed under the [MIT License](LICENSE).
