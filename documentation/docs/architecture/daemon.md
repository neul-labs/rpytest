# Daemon Architecture

The Python daemon is the core execution engine of rpytest, handling test collection, scheduling, and execution.

## Lifecycle

```
┌─────────────────────────────────────────────────────────────┐
│                    Daemon Lifecycle                         │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  rpytest tests/  ──────► Daemon running?                   │
│                              │                              │
│                    No ◄──────┴──────► Yes                  │
│                     │                   │                   │
│                     ▼                   │                   │
│              Start daemon               │                   │
│              (background)               │                   │
│                     │                   │                   │
│                     └───────┬───────────┘                   │
│                             ▼                               │
│                      Send request                           │
│                             │                               │
│                             ▼                               │
│                    Receive results                          │
│                             │                               │
│                             ▼                               │
│                       Display output                        │
│                             │                               │
│                             ▼                               │
│                    Idle timeout?                            │
│                    (default: 300s)                          │
│                             │                               │
│                    Yes ◄────┴────► No (more requests)      │
│                     │                                       │
│                     ▼                                       │
│              Daemon exits                                   │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```

## Auto-Start

When you run `rpytest`, it automatically starts the daemon if not running:

```bash
$ rpytest tests/
# If no daemon: starts one in background
# Connects and runs tests
# Daemon stays alive for 5 minutes of idle time
```

### Manual Control

```bash
# Run daemon in foreground (useful for debugging)
rpytest --daemon

# Custom idle timeout
rpytest --daemon --daemon-idle-timeout=600  # 10 minutes

# Disable auto-stop (daemon runs forever)
rpytest --daemon --daemon-idle-timeout=0
```

## IPC Communication

### Socket Location

```
Unix: /tmp/rpytest-{uid}/daemon.sock
```

### Protocol

Request-response over NNG sockets with MessagePack serialization:

```
┌──────────┐                    ┌──────────┐
│  Client  │                    │  Daemon  │
└────┬─────┘                    └────┬─────┘
     │                               │
     │  Collect { paths: [...] }     │
     │──────────────────────────────►│
     │                               │
     │  CollectResult { tests: [...]}│
     │◄──────────────────────────────│
     │                               │
     │  Run { tests: [...] }         │
     │──────────────────────────────►│
     │                               │
     │  TestResult { ... } (stream)  │
     │◄──────────────────────────────│
     │  TestResult { ... }           │
     │◄──────────────────────────────│
     │  RunComplete { summary }      │
     │◄──────────────────────────────│
```

### Message Types

```python
@dataclass
class CollectRequest:
    paths: List[str]
    markers: Optional[str]
    keywords: Optional[str]

@dataclass
class CollectResponse:
    tests: List[TestItem]
    duration_ms: int

@dataclass
class RunRequest:
    tests: List[str]  # node IDs
    parallel: int
    verbose: bool

@dataclass
class TestResult:
    node_id: str
    outcome: str  # passed, failed, skipped, error
    duration_ms: int
    message: Optional[str]
    stdout: Optional[str]
    stderr: Optional[str]
```

## Internal Architecture

```
┌────────────────────────────────────────────────────────────────┐
│                         DaemonServer                           │
├────────────────────────────────────────────────────────────────┤
│                                                                │
│  ┌─────────────┐    ┌─────────────┐    ┌─────────────────┐   │
│  │  IPC Server │    │  Executor   │    │ Session Manager │   │
│  │  (NNG sock) │───►│             │◄───│                 │   │
│  └─────────────┘    └──────┬──────┘    └─────────────────┘   │
│                            │                                  │
│         ┌──────────────────┼──────────────────┐              │
│         ▼                  ▼                  ▼              │
│  ┌─────────────┐    ┌─────────────┐    ┌─────────────┐      │
│  │  Worker 1   │    │  Worker 2   │    │  Worker N   │      │
│  │ (subprocess)│    │ (subprocess)│    │ (subprocess)│      │
│  └─────────────┘    └─────────────┘    └─────────────┘      │
│                                                                │
└────────────────────────────────────────────────────────────────┘
```

### DaemonServer

Main server class that:
- Listens on Unix domain socket
- Routes requests to appropriate handlers
- Manages idle timeout for auto-shutdown
- Coordinates test execution

```python
class DaemonServer:
    def __init__(self, socket_path: str, idle_timeout: int = 300):
        self.socket_path = socket_path
        self.idle_timeout = idle_timeout
        self._last_activity = time.time()

    def run(self):
        while not self._should_shutdown():
            msg = self._receive(timeout=1.0)
            if msg:
                self._update_activity()
                self._handle(msg)
```

### Executor

Coordinates test execution:
- Maintains worker process pool
- Assigns tests to workers
- Collects and streams results
- Handles worker crashes

```python
class Executor:
    def __init__(self, parallel: int = 1):
        self.workers = [Worker() for _ in range(parallel)]
        self.scheduler = LPTScheduler()

    def run(self, tests: List[str]) -> Iterator[TestResult]:
        batches = self.scheduler.schedule(tests)
        for batch in batches:
            worker = self._get_available_worker()
            yield from worker.run(batch)
```

### Worker

Subprocess-based test runner:
- Fresh Python process per batch
- Captures stdout/stderr
- Handles timeouts
- Reports results back

```python
class Worker:
    def run(self, tests: List[str]) -> Iterator[TestResult]:
        proc = subprocess.Popen(
            [sys.executable, "-m", "rpytest_daemon.runner"],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
        )
        # Send tests, receive results
```

## Collection Strategies

### Native Collector (Fast Path)

`crates/rpytest-daemon/src/collector.rs` parses test files with a Rust Python
parser, without importing them. It follows pytest's defaults: it starts at
`testpaths` (or the rootdir), skips the default `norecursedirs` and
virtualenvs, matches `test_*.py` and `*_test.py`, collects `test*` functions
and methods of `Test*` classes, and expands `@pytest.mark.parametrize`.

Test IDs are passed back to pytest to run the tests, so they must be exactly
pytest's. Static collection only names a file's tests itself when the IDs are
certain from the source: literal strings, bytes, numbers, booleans and `None`
(escaped as pytest escapes them), literal containers (`<argname><index>`),
`ids=` lists and `pytest.param(id=...)`.

### Pytest Collector (Fallback)

Everything else is collected by pytest itself (`pytest --collect-only` with a
small plugin that records each item's node ID, line and markers):

- per file, when a file uses non-literal `parametrize` arguments, callable
  `ids`, duplicate IDs, class-level or module-level `parametrize`,
  parametrized fixtures (in the file or a conftest above it),
  `pytest_generate_tests`, class inheritance or `unittest.TestCase`,
  imported or assigned tests, or does not parse;
- for the whole suite, when the configuration changes discovery or naming:
  `python_files`, `python_classes`, `python_functions`, `norecursedirs`,
  selection options in `addopts` (`-m`, `-k`, `-p`, `--ignore`,
  `--doctest-modules`, paths, ...), or conftest collection hooks and
  `collect_ignore`.

If pytest cannot be run, the static IDs are used and a warning is logged.

## Scheduling

### LPT Algorithm

Longest Processing Time first for optimal load balancing:

```
Tests (by duration): [10s, 8s, 6s, 4s, 3s, 2s]
Workers: 2

Assignment:
  Worker 1: [10s, 4s, 2s] = 16s
  Worker 2: [8s, 6s, 3s] = 17s

Total time: 17s (vs 33s sequential)
```

### Duration Tracking

Test durations stored in `.rpytest/durations/`:

```json
{
  "tests/test_api.py::test_auth": 0.5,
  "tests/test_api.py::test_users": 1.2,
  "tests/test_db.py::test_query": 0.3
}
```

## Session Fixtures

Session-scoped fixtures persist across test runs:

```python
class SessionManager:
    def __init__(self):
        self._fixtures = {}
        self._fixture_ages = {}

    def get_fixture(self, name: str) -> Any:
        if name in self._fixtures:
            if not self._is_stale(name):
                return self._fixtures[name]
        return None

    def store_fixture(self, name: str, value: Any):
        self._fixtures[name] = value
        self._fixture_ages[name] = time.time()
```

### Invalidation

Fixtures are invalidated when:
- `conftest.py` changes
- Max age exceeded (default: 10 minutes)
- Manual cleanup (`rpytest --cleanup`)
- Daemon restart

## Error Handling

### Worker Crash

```
Worker process exits unexpectedly
  │
  ├── Mark current test as ERROR
  │
  ├── Spawn replacement worker
  │
  └── Continue with remaining tests
```

### IPC Timeout

```
No response within timeout
  │
  ├── Check if daemon alive
  │     │
  │     └── Dead? Restart daemon
  │
  └── Retry request (max 3 times)
```

## Debugging

### Daemon Logs

```bash
# Run daemon with debug logging
RUST_LOG=debug rpytest --daemon
```

### Check Status

```bash
# Check if daemon is running
rpytest --daemon-status

# View session info
rpytest --session-status
```

### Socket Inspection

```bash
# Check socket exists
ls -la /tmp/rpytest-$(id -u)/daemon.sock

# Monitor IPC traffic (requires socat)
socat -v UNIX-CONNECT:/tmp/rpytest-$(id -u)/daemon.sock -
```
