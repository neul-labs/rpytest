//! IPC transport layer for rpytest CLI-daemon communication.
//!
//! This crate provides MessagePack framing over Unix sockets (or TCP on Windows)
//! for communication between the rpytest CLI and the Python daemon.

pub mod framing;
pub mod transport;

pub use framing::{decode, encode};
pub use transport::{DaemonClient, IpcError};

/// Default socket path for the daemon.
#[cfg(unix)]
pub fn default_socket_path() -> std::path::PathBuf {
    let runtime_dir = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".to_string());
    std::path::PathBuf::from(runtime_dir).join("rpytest.sock")
}

/// Default pipe name for the daemon on Windows.
///
/// nng's `ipc://` transport uses named pipes and prefixes the name
/// with `\\.\pipe\`, so the "path" is just the pipe name. It is still
/// returned as a `PathBuf` so callers have the same type on every platform.
#[cfg(windows)]
pub fn default_socket_path() -> std::path::PathBuf {
    std::path::PathBuf::from("rpytest")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_socket_path_is_a_path_on_every_platform() {
        let path: std::path::PathBuf = default_socket_path();
        assert!(path.to_string_lossy().contains("rpytest"));
    }
}
