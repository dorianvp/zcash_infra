//! Service role traits: `Validator` and `Indexer`.

use async_trait::async_trait;

use crate::{InfraError, ProcBackend};

/// A Zcash validator node (e.g., `zcashd`, `zebrad`).
#[async_trait]
pub trait Validator<B: ProcBackend>: Send + Sync {
    /// Config type used to launch this validator (defined by the adapter).
    type Config: Send + Sync;

    /// Start the validator using the given backend.
    async fn launch(cfg: Self::Config, backend: &B) -> Result<Self, InfraError>
    where
        Self: Sized;

    /// Public RPC port (host-mapped).
    fn rpc_port(&self) -> u16;

    /// Convenience hook for tests to mine/advance the chain if supported.
    async fn generate_blocks(&self, _n: u32) -> Result<(), InfraError> {
        Ok(())
    }

    /// Pipe stdout to the current process (default: consume and discard).
    fn print_stdout(&self);

    /// Pipe stderr to the current process (default: consume and discard).
    fn print_stderr(&self);
}

/// An indexer service (e.g., `lightwalletd`, `zainod`).
#[async_trait]
pub trait Indexer<B: ProcBackend>: Send + Sync {
    /// Config type used to launch this indexer (defined by the adapter).
    type Config: Send + Sync;

    /// Start the indexer using the given backend.
    async fn launch(cfg: Self::Config, backend: &B) -> Result<Self, InfraError>
    where
        Self: Sized;

    /// Main (host-mapped) service port used by clients.
    fn port(&self) -> u16;

    /// Pipe stdout to the current process (default: consume and discard).
    fn print_stdout(&self);

    /// Pipe stderr to the current process (default: consume and discard).
    fn print_stderr(&self);
}
