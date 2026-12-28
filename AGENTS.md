# AGENTS.md

Guidance for coding agents (and humans) working on rpytest, a Rust-powered runner for existing pytest suites.

## Commands

These mirror `.github/workflows/ci.yml`.

```sh
cargo fmt --all -- --check          # format check (fix with: cargo fmt --all)
cargo clippy --all-targets --all-features
cargo build --all-targets
cargo test --all                    # Rust unit and integration tests
```

Integration tests that need a real Python environment are marked `#[ignore]` and run separately:

```sh
pip install pytest msgpack
pip install -e packages/pypi/
cargo build
PATH="$PWD/target/debug:$PATH" cargo test --package rpytest -- --ignored
```

Python wrapper package tests: `cd packages/pypi && python -m pytest -v`.

CI tests on stable and on Rust 1.75 (the `rust-version` in `Cargo.toml`), so avoid language features newer than 1.75. The `rpytest-daemon` crate's `embedded-python` feature (pyo3) is opt-in; it needs the Python 3 development library, and `cargo clippy --all-features` turns it on.

## Layout

- `crates/rpytest`: the `rpytest` CLI
  - `src/cli/args.rs`: pytest-compatible flags (with unit tests)
  - `src/main.rs`: command dispatch, run and collect paths, exit codes
  - `src/daemon/`: talking to and managing the daemon
  - `src/watch/`, `src/editor/`, `src/verify/`, `src/benchmark/`: watch mode, editor JSON-RPC, pytest compatibility check, benchmark command
- `crates/rpytest-daemon`: long-running daemon: test collection (`collector.rs`), execution (`executor.rs`, `pool.rs`, `embedded.rs`), scheduling, fixtures, flakiness tracking
- `crates/rpytest-core`: shared protocol messages, test inventory and storage
- `crates/rpytest-ipc`: transport and message framing between CLI and daemon
- `packages/pypi`, `packages/npm`: installer wrappers published by the release workflow
- `example_tests/`, `benchmark_suite/`: Python test suites used for manual checks and benchmarks
- `documentation/`: the user docs site (MkDocs)

## Conventions

- rpytest is meant to be a drop-in for pytest. Flags, node IDs, outcomes and exit codes should match pytest; when they cannot yet, say so in `documentation/docs/guide/cli.md`.
- Exit codes live in `crates/rpytest/src/exit_codes.rs`: 0 all passed, 1 test failures or errors, 2 the daemon returned an error, 3 unexpected daemon response, 4 invalid command-line usage, 5 no tests collected or selected. `RPYTEST_FAKE_PYTEST` is a test-only environment variable used by the executor tests.
- Some documented flags are parsed but not yet implemented (see the issues on the board). Do not add new flags to `args.rs` without wiring them up.
- Add unit tests next to the code in a `#[cfg(test)] mod tests` block; end-to-end tests go in `crates/rpytest/tests/`.

## Do not touch

- Benchmark figures and performance claims in `README.md` and `BENCHMARK.md`, unless the change comes with a reproducible benchmark run.
- `.github/workflows/release.yml`, version numbers, and `packages/` publishing metadata: releases are handled by the maintainers.
- `LICENSE`.

## Picking work

- Open work is on the roadmap board: https://github.com/orgs/neul-labs/projects/1
- Issues labelled `agent-ready` name the files involved and have "Done when" criteria. Start there.
- Comment on the issue to claim it, keep the PR to one issue, and say in the PR that an agent helped.
- See `CONTRIBUTING.md` for the PR flow.
