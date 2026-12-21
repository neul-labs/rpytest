//! Daemon management and client wrapper.

mod client;
mod lifecycle;

pub use client::DaemonManager;
pub use lifecycle::find_daemon_binary;
#[allow(unused_imports)]
pub use lifecycle::{
    open_daemon_log, CleanupResult, ContextCleaner, DaemonInfo, DaemonState, HealthCheckResult,
    LifecycleConfig, LifecycleManager,
};
