use async_trait::async_trait;
use std::path::PathBuf;
use zcash_services_core::{
    ImageOrCmd, InfraError, ProcBackend, ProcHandle, RunSpec, Validator, WaitSpec,
};

/// Config for the simple command-backed validator.
///
/// Use this to run any local program (e.g. `/bin/ls`) as a stand-in validator.
/// No ports are exposed; `rpc_port()` returns `0`.
#[derive(Clone, Debug)]
pub struct CmdValidatorConfig {
    /// Path to the binary (e.g., `/bin/ls`).
    pub bin: PathBuf,
    /// Arguments for the binary (e.g., `["-la"]`).
    pub args: Vec<String>,
    /// Optional working directory.
    pub workdir: Option<String>,
    /// Optional readiness strategy (defaults to none).
    pub wait: Option<WaitSpec>,
    /// Extra environment variables to set.
    pub env: Vec<(String, String)>,
}

impl Default for CmdValidatorConfig {
    fn default() -> Self {
        Self {
            bin: PathBuf::from("/bin/echo"),
            args: vec!["zcash-services mock validator".into()],
            workdir: None,
            wait: None,
            env: vec![],
        }
    }
}

/// A minimal validator that launches an arbitrary command.
/// Useful for smoke tests and backend plumbing checks.
pub struct CmdValidator<B: ProcBackend> {
    handle: B::Handle,
}

impl<B: ProcBackend> CmdValidator<B> {
    /// Request the backend to stream stdout (helper for examples/tests).
    pub fn print_stdout(&self) {
        let _ = self.handle.take_stdout();
    }
    /// Request the backend to stream stderr (helper for examples/tests).
    pub fn print_stderr(&self) {
        let _ = self.handle.take_stderr();
    }
}

#[async_trait]
impl<B: ProcBackend> Validator<B> for CmdValidator<B> {
    type Config = CmdValidatorConfig;

    async fn launch(cfg: Self::Config, backend: &B) -> Result<Self, InfraError> {
        let mut spec = RunSpec::cmd(cfg.bin, cfg.args);
        spec.env = cfg.env;
        spec.workdir = cfg.workdir;
        spec.wait = cfg.wait.unwrap_or(WaitSpec::None);

        // NOTE: We intentionally do not expose any ports for this mock.
        spec.expose = vec![];

        let handle = backend.run(spec).await?;
        Ok(Self { handle })
    }

    /// This mock has no RPC; return 0.
    fn rpc_port(&self) -> u16 {
        0
    }

    /// Mining not supported for this mock.
    async fn generate_blocks(&self, _n: u32) -> Result<(), InfraError> {
        Err(InfraError::NotReady("CmdValidator cannot mine".into()))
    }

    fn print_stdout(&self) {
        self.print_stdout()
    }
    fn print_stderr(&self) {
        self.print_stderr()
    }
}
