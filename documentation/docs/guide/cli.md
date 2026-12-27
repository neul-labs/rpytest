# CLI Reference

Complete reference for all rpytest command-line options.

## Synopsis

```bash
rpytest [OPTIONS] [PATHS]... [-- PASSTHROUGH...]
```

## Test Selection

### Paths

```bash
rpytest                              # Run all tests
rpytest tests/                       # Run tests in directory
rpytest tests/test_auth.py           # Run specific file
rpytest tests/test_auth.py::test_login  # Run specific test
rpytest tests/test_auth.py::TestClass::test_method  # Run class method
```

### `-k`, `--keyword` EXPR

Select tests by case-insensitive substring. Both `-k` and `-m` evaluate `not` before
`and`, then `or`. Use parentheses to group terms. When you supply both filters,
a test must match both.

```bash
rpytest -k auth                      # Tests containing "auth"
rpytest -k "auth and login"          # Tests containing both
rpytest -k "auth or signup"          # Tests containing either
rpytest -k "not slow"                # Tests NOT containing "slow"
rpytest -k "auth and not integration"  # Combined
```

### `-m`, `--marker` EXPR

Select tests by exact marker name. Marker arguments are not supported.

```bash
rpytest -m slow                      # Tests marked @pytest.mark.slow
rpytest -m "not slow"                # Tests NOT marked slow
rpytest -m "(smoke or api) and not flaky"
```

## Execution Control

### `-x`, `--exitfirst`

Exit on first failure. This is the same as `--maxfail=1`; when both `-x` and
`--maxfail` are given, the last one on the command line wins, as in pytest.

```bash
rpytest -x
```

### `--maxfail` N

Exit after N failures.

```bash
rpytest --maxfail=3
```

### `-n`, `--workers` N

Number of parallel workers.

```bash
rpytest -n 4                         # 4 workers
rpytest -n auto                      # Auto-detect CPUs
rpytest -n 1                         # Sequential (single worker)
```

### `--lf`, `--last-failed`

> **Not yet implemented.** rpytest accepts this flag and prints a warning on stderr, but does not act on it yet.

Run only tests that failed in the last run.

```bash
rpytest --lf
```

### `--ff`, `--failed-first`

> **Not yet implemented.** rpytest accepts this flag and prints a warning on stderr, but does not act on it yet.

Run failed tests first, then the rest.

```bash
rpytest --ff
```

### `--nf`, `--new-first`

> **Not yet implemented.** rpytest accepts this flag and prints a warning on stderr, but does not act on it yet.

Run new tests first, then the rest.

```bash
rpytest --nf
```

### `--runxfail`

Report tests marked `xfail` as if they were not marked, as pytest does. Use it
to check whether an xfail is still needed.

```bash
rpytest --runxfail
```

### `-W`, `--pythonwarnings` ARG

Set warning filters using Python's `-W` syntax. Can be repeated; each value is
forwarded to pytest.

```bash
rpytest -W error::DeprecationWarning -W ignore::UserWarning
```

## Output Control

### `-v`, `--verbose`

Increase verbosity. Can be repeated.

```bash
rpytest -v                           # Verbose
rpytest -vv                          # Very verbose
rpytest -vvv                         # Debug level
```

### `-q`, `--quiet`

Decrease verbosity. Can be repeated.

```bash
rpytest -q                           # Quiet
rpytest -qq                          # Very quiet
```

### `--tb` STYLE

> **Not yet implemented.** rpytest accepts this flag and prints a warning on stderr, but does not act on it yet.

Traceback print mode.

| Style | Description |
|-------|-------------|
| `auto` | Default, short for many failures |
| `long` | Full traceback |
| `short` | Shorter traceback |
| `line` | Single line per failure |
| `native` | Python standard traceback |
| `no` | No traceback |

```bash
rpytest --tb=short
```

### `--no-header`

Don't show the rpytest header.

```bash
rpytest --no-header
```

### `-l`, `--showlocals`

> **Not yet implemented.** rpytest accepts this flag and prints a warning on stderr, but does not act on it yet.

Show local variables in tracebacks.

```bash
rpytest -l
```

### `-r` CHARS

> **Not yet implemented.** rpytest accepts this flag and prints a warning on stderr, but does not act on it yet.

Show summary for specified test outcomes.

| Char | Meaning |
|------|---------|
| `f` | Failed |
| `E` | Error |
| `s` | Skipped |
| `x` | Xfailed |
| `X` | Xpassed |
| `p` | Passed |
| `a` | All except passed |

```bash
rpytest -r fEs                       # Failed, Error, skipped
```

### `--durations` N

> **Not yet implemented.** rpytest accepts this flag and prints a warning on stderr, but does not act on it yet.

Show N slowest test durations.

```bash
rpytest --durations=10               # Show 10 slowest
rpytest --durations=0                # Show all
```

### `--durations-min` SECS

> **Not yet implemented.** rpytest accepts this flag and prints a warning on stderr, but does not act on it yet.

Minimum duration to include in slowest list.

```bash
rpytest --durations=0 --durations-min=1.0  # Only tests > 1s
```

## Collection

For a supported single literal parametrization, rpytest preserves unique
printable ASCII IDs without backslashes from a literal `ids` list or tuple. A row's
`pytest.param(id=...)` takes precedence. Dynamic ID generation still depends
on pytest's own collection.

### `--collect-only`, `--co`

Only collect tests, don't run them.

```bash
rpytest --collect-only
rpytest --co                         # Short alias
```

### `--ignore` PATH

> **Not yet implemented.** rpytest accepts this flag and prints a warning on stderr, but does not act on it yet.

Ignore a path during collection.

```bash
rpytest --ignore=tests/slow/
rpytest --ignore=tests/integration/ --ignore=tests/e2e/
```

### `--ignore-glob` PATTERN

> **Not yet implemented.** rpytest accepts this flag and prints a warning on stderr, but does not act on it yet.

Ignore paths matching glob pattern.

```bash
rpytest --ignore-glob="**/slow_*.py"
```

## Configuration

### `-c`, `--config-file` FILE

Load configuration from specific file.

```bash
rpytest -c custom_pytest.ini
```

### `--rootdir` DIR

Set root directory for test discovery.

```bash
rpytest --rootdir=/path/to/project
```

### `-o`, `--override-ini` OPTION=VALUE

> **Not yet implemented.** rpytest accepts this flag and prints a warning on stderr, but does not act on it yet.

Override ini configuration option.

```bash
rpytest -o "addopts=-v"
rpytest -o "testpaths=tests" -o "python_files=check_*.py"
```

## Output Formats

### `--json`, `--machine`

Write one machine-readable JSON document to stdout. Human-readable progress and test summaries stay on stderr.

A completed run uses this shape:

```json
{
  "schema_version": 1,
  "summary": {
    "total": 2,
    "passed": 1,
    "failed": 1,
    "skipped": 0,
    "errors": 0,
    "duration_ms": 16
  },
  "tests": [
    {
      "node_id": "tests/test_api.py::test_get",
      "outcome": "passed",
      "duration_ms": 12,
      "message": null
    },
    {
      "node_id": "tests/test_api.py::test_post",
      "outcome": "failed",
      "duration_ms": 4,
      "message": "assert 1 == 2"
    }
  ]
}
```

Each test record contains its node ID, outcome (`passed`, `failed`, `skipped`, `error`, `xfail`, or `xpass`), duration in milliseconds, and an optional failure message. The summary contains the run totals and duration.

Collection-only mode returns the collected node IDs without running tests:

```bash
rpytest --collect-only --json > collected.json
rpytest --json > results.json
```

Both commands emit valid JSON even when the collection is empty. The top-level `schema_version` is `1` so automation can detect future format changes.

### `--junitxml` PATH

Write a JUnit XML report for a test run, including failed and skipped tests. rpytest combines reports from all worker batches into one file and creates missing parent directories. The report retains pytest's test names, tracebacks, skip reasons, and source file and line. The suite name follows pytest's `junit_suite_name` setting for nonempty runs. Use `--junit-prefix PREFIX` to prepend a component to testcase class names.

```bash
rpytest -n 2 --junitxml=artifacts/report.xml
```

## Capture

### `--capture`, `-s` METHOD

> **Not yet implemented.** rpytest accepts this flag and prints a warning on stderr, but does not act on it yet.

Per-test capturing method.

| Method | Description |
|--------|-------------|
| `fd` | File descriptor level (default) |
| `sys` | sys.stdout/stderr level |
| `no` | No capturing |
| `tee-sys` | Capture and also output |

```bash
rpytest -s                           # No capture (same as --capture=no)
rpytest --capture=tee-sys            # Capture but also show
```

## Debugging

### `--pdb`

> **Not yet implemented.** rpytest accepts this flag and prints a warning on stderr, but does not act on it yet.

Start debugger on errors.

```bash
rpytest --pdb
```

### `--trace`

> **Not yet implemented.** rpytest accepts this flag and prints a warning on stderr, but does not act on it yet.

Start debugger at test start.

```bash
rpytest --trace
```

## Flakiness & Rerun

### `--reruns` N

> **Not yet implemented.** rpytest accepts this flag and prints a warning on stderr, but does not act on it yet.

Rerun failed tests up to N times.

```bash
rpytest --reruns=3
```

### `--reruns-delay` MS

> **Not yet implemented.** rpytest accepts this flag and prints a warning on stderr, but does not act on it yet.

Delay between reruns in milliseconds.

```bash
rpytest --reruns=3 --reruns-delay=1000
```

### `--only-rerun-flaky`

> **Not yet implemented.** rpytest accepts this flag and prints a warning on stderr, but does not act on it yet.

Only rerun tests known to be flaky.

```bash
rpytest --reruns=3 --only-rerun-flaky
```

### `--flaky-report`

> **Not yet implemented.** rpytest accepts this flag and prints a warning on stderr, but does not act on it yet.

Show flakiness report after run.

```bash
rpytest --flaky-report
```

## Sharding

### `--shard` INDEX

> **Not yet implemented.** rpytest accepts this flag and prints a warning on stderr, but does not act on it yet.

Run only tests in shard INDEX (0-indexed).

```bash
rpytest --shard=0 --total-shards=4
```

### `--total-shards` N

> **Not yet implemented.** rpytest accepts this flag and prints a warning on stderr, but does not act on it yet.

Total number of shards.

```bash
rpytest --shard=0 --total-shards=4
```

### `--shard-strategy` STRATEGY

> **Not yet implemented.** rpytest accepts this flag and prints a warning on stderr, but does not act on it yet.

Sharding strategy.

| Strategy | Description |
|----------|-------------|
| `hash` | Consistent hash-based |
| `round_robin` | Round-robin distribution |
| `duration_balanced` | Balance by test duration (default) |

```bash
rpytest --shard=0 --total-shards=4 --shard-strategy=duration_balanced
```

## Fixture Reuse

### `--reuse-fixtures`

> **Not yet implemented.** rpytest accepts this flag and prints a warning on stderr, but does not act on it yet.

Enable session fixture reuse between runs.

```bash
rpytest --reuse-fixtures
```

### `--fixture-max-age` SECS

> **Not yet implemented.** rpytest accepts this flag and prints a warning on stderr, but does not act on it yet.

Maximum age for reused fixtures (default: 600).

```bash
rpytest --reuse-fixtures --fixture-max-age=300
```

## Daemon Management

### `--daemon`

Run as daemon (foreground mode).

```bash
rpytest --daemon
```

### `--daemon-status`

Show daemon status.

```bash
rpytest --daemon-status
```

### `--daemon-stop`

Stop the running daemon.

```bash
rpytest --daemon-stop
```

### `--daemon-idle-timeout` SECS

Daemon idle timeout (default: 300).

```bash
rpytest --daemon --daemon-idle-timeout=600
```

### `--cleanup`

Clean up stale test contexts.

```bash
rpytest --cleanup
```

### `--cleanup-max-age` SECS

Maximum age for cleanup (default: 3600).

```bash
rpytest --cleanup --cleanup-max-age=7200
```

## rpytest Extensions

### `--watch`

Watch mode: re-run tests on file changes.

```bash
rpytest --watch
```

### `--verify-dropin`

Verify drop-in compatibility with pytest.

```bash
rpytest --verify-dropin
```

### `--inventory-status`

Show test inventory status.

```bash
rpytest --inventory-status
```

### `-V`, `--version`

Show version.

```bash
rpytest --version
```

## Passthrough Arguments

> **Not yet implemented.** rpytest accepts arguments after `--` and prints a warning on stderr, but does not act on it yet.

Arguments after `--` are passed to the daemon/plugins:

```bash
rpytest tests/ -- --cov=myapp --cov-report=html
```

## Subprocess Errors

In subprocess mode, a pytest invocation that aborts with a usage or collection
error makes the rpytest run fail. A requested test without a recorded outcome
is reported as an error. The executor requests verbose per-test status lines,
captures test output, and disables color in pytest's terminal report so an
outcome can be matched to its test ID.

## Exit Codes

rpytest uses pytest's exit codes where the meaning is the same.

| Code | Meaning |
|------|---------|
| `0` | All selected tests passed |
| `1` | One or more tests failed or errored |
| `2` | The daemon reported an error while running tests |
| `3` | The daemon sent an unexpected response |
| `4` | Invalid `-k` or `-m` expression |
| `5` | No tests were collected or selected (same as pytest) |

## Environment Variables

| Variable | Description |
|----------|-------------|
| `VIRTUAL_ENV` | Virtual environment path |
| `PYTHON` | Python interpreter path |
| `XDG_RUNTIME_DIR` | Runtime directory for socket |
| `RPYTEST_LOG` | Log level (debug, info, warn) |
