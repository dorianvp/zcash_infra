//! Backend traits and handles for running services (process or container).

use async_trait::async_trait;

use crate::{InfraError, RunSpec};

/// A handle to a running service instance (process or container).
pub trait ProcHandle: Send + Sync {
    /// Map a service-internal port to a host port (containers). For local processes,
    /// return the same port or whatever mapping the backend decided.
    fn mapped_port(&self, internal: u16) -> u16;

    /// Terminate the running instance.
    fn kill(&self);

    /// Take ownership of a reader for stdout (optional: may be a sink).
    fn take_stdout(&self) -> Box<dyn std::io::Read + Send>;

    /// Take ownership of a reader for stderr (optional: may be a sink).
    fn take_stderr(&self) -> Box<dyn std::io::Read + Send>;
}

/// Something that can run a `RunSpec` and return a manage-able handle.
///
/// Implementations live outside core (e.g., a local-process backend or a Docker backend).
#[async_trait]
pub trait ProcBackend: Send + Sync + 'static {
    /// The handle type returned by this backend.
    type Handle: ProcHandle;

    /// Launch a service according to the spec.
    async fn run(&self, spec: RunSpec) -> Result<Self::Handle, InfraError>;
}
