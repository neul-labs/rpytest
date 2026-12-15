//! Process exit codes used by `rpytest`.
//!
//! These follow pytest's `ExitCode` values where the meaning is the same, so
//! scripts written for pytest can rely on them.

/// One or more tests failed or errored.
pub const TESTS_FAILED: i32 = 1;

/// The daemon reported an error while running tests.
pub const RUN_ERROR: i32 = 2;

/// The daemon sent a response the CLI did not expect.
pub const UNEXPECTED_RESPONSE: i32 = 3;

/// Invalid command-line usage, such as a malformed filter expression.
pub const USAGE_ERROR: i32 = 4;

/// No tests were collected or selected (pytest's `NO_TESTS_COLLECTED`).
pub const NO_TESTS_COLLECTED: i32 = 5;
