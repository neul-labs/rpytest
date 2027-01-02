# Changelog

All notable changes to rpytest are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Earlier history is on the [documentation site](https://docs.neullabs.com/rpytest/reference/changelog/).

## [Unreleased]

### Added

- `--json` / `--machine` writes one JSON document with run totals and per-test
  results to stdout; `--collect-only` includes collected node IDs (#25)
- `--runxfail` is passed to pytest, so xfail-marked tests are reported as if
  they were not marked (#144)

### Fixed

- `--daemon-status` checks the socket the daemon actually uses, avoiding false unhealthy reports when `TMPDIR` differs from `/tmp` (#112)
- A daemon started by the CLI writes its output to `rpytest.log` in the
  runtime directory (`$XDG_RUNTIME_DIR` or the temp dir) instead of
  discarding it; connect failures and `--daemon-status` show the path (#62)
- `--daemon-stop` stops the daemon: the daemon exits on a shutdown request,
  and the CLI waits for the process (sending SIGTERM if needed) before saying
  it stopped (#63)
- `--tb` is passed to pytest instead of being ignored, and the CLI prints
  pytest's ERRORS and FAILURES sections in that style. Without `--tb`,
  pytest's default or the project's `addopts` applies. The README lists the
  flags that are accepted but not yet acted on (#64)
- Files that skip themselves at module level (`pytest.importorskip`,
  `allow_module_level=True`) and parameter values over 100 characters are
  collected by pytest, so their IDs match pytest's (#75)
- Release archives, the Homebrew formula and the pip and npm packages include
  `rpytest-daemon` next to `rpytest`, and the CLI also finds the daemon on
  `PATH` or under its platform-specific name (#21)
- Embedded-python runs no longer interleave when two start at once, which
  broke output capture with "I/O operation on closed file" (#77)
- The CLI's log lines go to stderr, so stdout carries only results; routine
  INFO lines are shown with `-v`, debug lines with `-vv` (#61)
- One unknown node ID no longer turns a whole pytest batch into errors: the
  IDs pytest could not find are reported on their own with pytest's message,
  the rest of the batch runs, and failed and errored tests are listed in a
  short test summary (#58)
- Collected test IDs match pytest's: parametrize IDs are no longer truncated or
  rewritten, non-ASCII values are escaped as pytest escapes them, and files
  whose IDs depend on runtime values are collected by pytest itself.
  Discovery follows `testpaths` and the default `norecursedirs` (#57)
- Runs and collections that take longer than 30 seconds no longer fail with
  "Operation timed out after 30s"; the CLI waits for them, and the request
  socket no longer re-sends a request after a minute (#69)
- `rpytest-daemon` builds and runs without `libpython`: the PyO3 embedded
  executor is now the opt-in `embedded-python` feature, and builds with it
  set an rpath to the interpreter's library directory on Linux (#59)

## [0.1.3] - 2026-12-18

### Added

- JUnit XML reports (`--junitxml`) for isolated and parallel runs; worker
  results are merged into one report that keeps case names, failure details
  and timestamps (#49)
- A warning on stderr naming any pytest flag that rpytest accepts but does
  not implement yet (#34)

### Fixed

- `cargo install rpytest` compiles on Windows again: `default_socket_path`
  returns a `PathBuf` there. CI now builds on `windows-latest` (#51, fixes #18)
- The subprocess executor runs pytest from the repository root, so runs no
  longer fail with "file not found" when the daemon was started from another
  directory or with `--rootdir` (#50)
- `-k` and `-m` expressions are parsed before filtering, the same way for
  cached, fresh and collect-only runs; invalid syntax is reported before
  connecting to the daemon (#44)
- Path filters match on node-ID component boundaries, so `tests/unit` no
  longer also selects `tests/unit_slow/...` (#39)
- rpytest exits with status 5 when no tests are selected, as pytest does (#33)
- `-x`/`--exitfirst` stops after the first failure; `-x` and `--maxfail`
  override each other, last one wins (#32)
- Aborted pytest subprocesses are reported as errors, and literal
  parametrization IDs are collected as pytest names them (#20)

### Changed
- Docs no longer present --lf, --ff, -c, -o, sharding or reruns as implemented.

- Python 3.10 or newer is required; Python 3.9 is end of life

## [0.1.2] - 2026-05-07

### Added

- **State Machine Architecture**
  - Explicit `WorkerState` in worker pool (Spawning → Ready → Busy → Recycling → Dead)
  - Explicit `ExecutionState` for hybrid auto mode (ColdStart → Warming → Warm)
  - Explicit `WatchState` for watch mode (Idle → Debouncing → ComputingAffected → Recollecting → Running)
  - Explicit `StabilityState` for flakiness tracking (Unknown → Stable → Unstable → Flaky → ConfirmedFlaky)
  - Explicit `LifecycleManager` for daemon lifecycle with event-driven transitions

- **Distribution**
  - npm package (`npm install -g rpytest`)
  - Homebrew tap (`brew tap neul-labs/tap && brew install rpytest`)
  - PyPI package with bundled platform binaries

### Fixed

- CI workflow paths (`daemon/` → `packages/pypi/`)
- Version alignment across Cargo, Python, and documentation
- All placeholder URLs updated to `github.com/neul-labs/rpytest`
- License changed to MIT-only throughout

[Unreleased]: https://github.com/neul-labs/rpytest/compare/v0.1.3...HEAD
[0.1.3]: https://github.com/neul-labs/rpytest/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/neul-labs/rpytest/releases/tag/v0.1.2
