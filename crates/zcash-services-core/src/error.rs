//! Shared error type used across backends and adapters.

/// Top-level error type used across services and backends.
#[derive(Debug, thiserror::Error)]
pub enum InfraError {
    /// A spawned process/container failed or exited unexpectedly.
    #[error("process failed: {0}")]
    Process(String),

    /// A service did not become ready in time.
    #[error("not ready: {0}")]
    NotReady(String),

    /// Invalid or incomplete configuration.
    #[error("config error: {0}")]
    Config(String),

    /// IO errors from the host system.
    #[error(transparent)]
    Io(#[from] std::io::Error),

    /// Catch-all wrapper for other errors (avoid leaking concrete deps).
    #[error(transparent)]
    Any(#[from] anyhow::Error),
}
