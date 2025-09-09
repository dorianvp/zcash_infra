use async_trait::async_trait;
use std::{
    io::{self, Read},
    sync::{Arc, Mutex},
};
use zcash_services::{Zebrad, ZebradConfig};
use zcash_services_core::{
    ImageOrCmd, InfraError, ProcBackend, ProcHandle, RunSpec, Validator, WaitSpec,
};

/// Minimal no-op handle.
struct H;
impl ProcHandle for H {
    fn mapped_port(&self, p: u16) -> u16 {
        p
    }
    fn kill(&self) {}
    fn take_stdout(&self) -> Box<dyn Read + Send> {
        Box::new(io::empty())
    }
    fn take_stderr(&self) -> Box<dyn Read + Send> {
        Box::new(io::empty())
    }
}

/// Backend that just captures the spec passed to `run`.
#[derive(Clone, Default)]
struct CaptureBackend {
    last_spec: Arc<Mutex<Option<RunSpec>>>,
}
#[async_trait]
impl ProcBackend for CaptureBackend {
    type Handle = H;
    async fn run(&self, spec: RunSpec) -> Result<Self::Handle, InfraError> {
        *self.last_spec.lock().unwrap() = Some(spec.clone());
        Ok(H)
    }
}

#[tokio::test]
async fn zebrad_builds_expected_runspec() {
    let be = CaptureBackend::default();

    // Use a deterministic port so we can assert on it.
    let rpc = "127.0.0.1:18555".parse().unwrap();

    // Point "zebrad" to /bin/echo so we don't actually run a daemon.
    let cfg = ZebradConfig {
        zebrad_bin: Some("/bin/echo".into()),
        rpc_listen_addr: Some(rpc),
        extra_args: vec!["hello".into()],
        ..Default::default()
    };

    let z = Zebrad::<CaptureBackend>::launch(cfg, &be)
        .await
        .expect("launch");
    assert_eq!(z.rpc_port(), 18555);

    // Inspect captured spec.
    let spec = be.last_spec.lock().unwrap().clone().expect("spec captured");

    // ImageOrCmd should be Cmd with our /bin/echo path.
    match &spec.image_or_cmd {
        ImageOrCmd::Cmd { bin, args } => {
            assert!(bin.as_path().ends_with("echo"));
            // Args should look like: ["start", "--config", "<path>", "hello"]
            assert_eq!(args.first().map(String::as_str), Some("start"));
            assert!(args.iter().any(|a| a == "--config"));
            assert!(args.iter().any(|a| a == "hello"));
        }
        _ => panic!("expected Cmd in RunSpec"),
    }

    // WaitSpec must be TCP on our rpc port, and exposed should include it.
    match spec.wait {
        WaitSpec::Tcp { port } => assert_eq!(port, 18555),
        _ => panic!("expected WaitSpec::Tcp"),
    }
    assert!(spec.expose.contains(&18555));
}
