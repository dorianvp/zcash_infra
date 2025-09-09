// tests/common.rs
use async_trait::async_trait;
use std::{
    io::{self, Read},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};
use zcash_services_core::{ImageOrCmd, InfraError, ProcBackend, ProcHandle, RunSpec};

pub struct MockHandle {
    pub map_offset: u16,
    pub std_taken: Arc<AtomicUsize>,
    pub err_taken: Arc<AtomicUsize>,
}
impl ProcHandle for MockHandle {
    fn mapped_port(&self, p: u16) -> u16 {
        p + self.map_offset
    }
    fn kill(&self) {}
    fn take_stdout(&self) -> Box<dyn Read + Send> {
        self.std_taken.fetch_add(1, Ordering::SeqCst);
        Box::new(io::empty())
    }
    fn take_stderr(&self) -> Box<dyn Read + Send> {
        self.err_taken.fetch_add(1, Ordering::SeqCst);
        Box::new(io::empty())
    }
}

#[derive(Clone)]
pub struct MockBackend {
    pub fail_on: Option<&'static str>, // "validator" or "indexer"
    pub map_offset: u16,
    pub std_taken: Arc<AtomicUsize>,
    pub err_taken: Arc<AtomicUsize>,
}
impl Default for MockBackend {
    fn default() -> Self {
        Self {
            fail_on: None,
            map_offset: 0,
            std_taken: Arc::new(AtomicUsize::new(0)),
            err_taken: Arc::new(AtomicUsize::new(0)),
        }
    }
}
#[async_trait]
impl ProcBackend for MockBackend {
    type Handle = MockHandle;
    async fn run(&self, spec: RunSpec) -> Result<Self::Handle, InfraError> {
        if let ImageOrCmd::Cmd { bin, .. } = &spec.image_or_cmd {
            let name = bin.file_stem().and_then(|s| s.to_str()).unwrap_or_default();
            if self.fail_on == Some(name) {
                return Err(InfraError::Process(format!("fail {name}")));
            }
        }
        Ok(MockHandle {
            map_offset: self.map_offset,
            std_taken: self.std_taken.clone(),
            err_taken: self.err_taken.clone(),
        })
    }
}

// Simple mock services
pub struct MockValidator<B: ProcBackend> {
    _h: B::Handle,
    rpc: u16,
}
pub struct MockIndexer<B: ProcBackend> {
    _h: B::Handle,
    port: u16,
}

#[async_trait]
impl<B: ProcBackend> zcash_services_core::Validator<B> for MockValidator<B> {
    type Config = u16;
    async fn launch(cfg: Self::Config, backend: &B) -> Result<Self, InfraError> {
        let _h = backend.run(RunSpec::cmd("validator", vec![])).await?;
        Ok(Self { _h, rpc: cfg })
    }
    fn rpc_port(&self) -> u16 {
        self.rpc
    }
    fn print_stdout(&self) {}
    fn print_stderr(&self) {}
}

#[async_trait]
impl<B: ProcBackend> zcash_services_core::Indexer<B> for MockIndexer<B> {
    type Config = u16;
    async fn launch(cfg: Self::Config, backend: &B) -> Result<Self, InfraError> {
        let _h = backend.run(RunSpec::cmd("indexer", vec![])).await?;
        Ok(Self { _h, port: cfg })
    }
    fn port(&self) -> u16 {
        self.port
    }
    fn print_stdout(&self) {}
    fn print_stderr(&self) {}
}

// Handy alias used by tests
pub type Net = zcash_services_core::LocalNet<
    MockIndexer<MockBackend>,
    MockValidator<MockBackend>,
    MockBackend,
>;
