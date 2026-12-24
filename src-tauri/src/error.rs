//! Error type shared by every layer of the launcher core.
//!
//! Errors are converted into plain strings when they cross the IPC boundary so
//! the web view can render them without knowing about Rust types.

use serde::{Serialize, Serializer};

#[derive(Debug, thiserror::Error)]
pub enum LauncherError {
    #[error("network error: {0}")]
    Network(String),

    #[error("file system error: {0}")]
    Io(#[from] std::io::Error),

    #[error("invalid json: {0}")]
    Json(#[from] serde_json::Error),

    #[error("checksum mismatch for {path} (expected {expected}, got {actual})")]
    Checksum {
        path: String,
        expected: String,
        actual: String,
    },

    #[error("not found: {0}")]
    NotFound(String),

    #[error("the installation was cancelled")]
    Cancelled,

    #[error("{0}")]
    Other(String),
}

impl From<reqwest::Error> for LauncherError {
    fn from(err: reqwest::Error) -> Self {
        if err.is_timeout() {
            LauncherError::Network(format!("request timed out ({err})"))
        } else if err.is_connect() {
            LauncherError::Network(format!("could not connect to the server ({err})"))
        } else if err.is_status() {
            let status = err
                .status()
                .map(|s| s.to_string())
                .unwrap_or_else(|| "unknown status".to_string());
            LauncherError::Network(format!("server responded with {status}"))
        } else {
            LauncherError::Network(err.to_string())
        }
    }
}

impl From<zip::result::ZipError> for LauncherError {
    fn from(err: zip::result::ZipError) -> Self {
        LauncherError::Other(format!("zip error: {err}"))
    }
}

impl Serialize for LauncherError {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

pub type Result<T> = std::result::Result<T, LauncherError>;

/// Small helper to attach context to io errors without losing the cause.
pub trait IoContext<T> {
    fn context(self, message: impl Into<String>) -> Result<T>;
}

impl<T> IoContext<T> for std::io::Result<T> {
    fn context(self, message: impl Into<String>) -> Result<T> {
        self.map_err(|err| LauncherError::Other(format!("{}: {err}", message.into())))
    }
}
