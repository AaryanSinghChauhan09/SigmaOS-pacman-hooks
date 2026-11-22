//! Error types for pacman-hooks.

/// Errors in hook parsing/execution.
#[derive(Debug, thiserror::Error)]
pub enum HookError {
    /// Invalid hook file.
    #[error("invalid hook: {0}")]
    InvalidHook(String),

    /// I/O error.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}
