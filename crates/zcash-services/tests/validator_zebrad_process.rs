use async_trait::async_trait;
use std::{
    io::{self, Read},
    net::{SocketAddr, TcpStream},
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use zcash_services::{Zebrad, ZebradConfig};
use zcash_services_core::{
    ImageOrCmd, InfraError, ProcBackend, ProcHandle, RunSpec, Validator, WaitSpec,
};

/// A simple child-process handle. We keep the child alive and kill it on drop.
/// Stdout/stderr are ignored (you can expand to pipe if you want).
struct ChildHandle {
    child: Arc<Mutex<Child>>,
}

impl Drop for ChildHandle {
    fn drop(&mut self) {
        if let Ok(mut ch) = self.child.lock() {
            // Try a graceful kill; ignore errors if it already exited.
            let _ = ch.kill();
            let _ = ch.wait();
        }
    }
}

impl ProcHandle for ChildHandle {
    fn mapped_port(&self, p: u16) -> u16 {
        p
    }
    fn kill(&self) {
        if let Ok(mut ch) = self.child.lock() {
            let _ = ch.kill();
            let _ = ch.wait();
        }
    }
    fn take_stdout(&self) -> Box<dyn Read + Send> {
        Box::new(io::empty())
    }
    fn take_stderr(&self) -> Box<dyn Read + Send> {
        Box::new(io::empty())
    }
}

/// Minimal process backend that only supports `ImageOrCmd::Cmd` and honors `WaitSpec::Tcp`.
struct ProcessBackend;

#[async_trait]
impl ProcBackend for ProcessBackend {
    type Handle = ChildHandle;

    async fn run(&self, mut spec: RunSpec) -> Result<Self::Handle, InfraError> {
        // Build command
        let (mut cmd, args) = match spec.image_or_cmd {
            ImageOrCmd::Cmd { bin, args } => (Command::new(bin), args),
            ImageOrCmd::Image { .. } => {
                return Err(InfraError::Config(
                    "image runs not supported by ProcessBackend".into(),
                ));
            }
        };
        for (k, v) in spec.env.drain(..) {
            cmd.env(k, v);
        }
        if let Some(wd) = spec.workdir.take() {
            cmd.current_dir(wd);
        }

        // Pipe output (we ignore it here, but you can read it on another thread if you like)
        cmd.stdout(Stdio::null()).stderr(Stdio::null());

        // Spawn
        let mut child = cmd.args(args).spawn()?;

        // Honor WaitSpec
        match spec.wait {
            WaitSpec::None | WaitSpec::LogContains(_) => {}
            WaitSpec::Tcp { port } => {
                let deadline = Instant::now() + Duration::from_secs(25);
                let mut last_err: Option<std::io::Error> = None;

                // Try localhost variants; adapter should have bound to 127.0.0.1
                let hosts = ["127.0.0.1"];
                'outer: loop {
                    if Instant::now() > deadline {
                        if let Some(e) = last_err {
                            return Err(InfraError::NotReady(format!(
                                "port {port} not ready: {e}"
                            )));
                        } else {
                            return Err(InfraError::NotReady(format!(
                                "port {port} not ready (timeout)"
                            )));
                        }
                    }
                    // Check process still alive
                    if let Ok(Some(status)) = child.try_wait() {
                        return Err(InfraError::Process(format!(
                            "process exited early with {status}"
                        )));
                    }
                    for host in &hosts {
                        let addr: SocketAddr = format!("{host}:{port}").parse().unwrap();
                        match TcpStream::connect_timeout(&addr, Duration::from_millis(250)) {
                            Ok(_) => break 'outer, // ready
                            Err(e) => last_err = Some(e),
                        }
                    }
                    tokio::time::sleep(Duration::from_millis(120)).await;
                }
            }
        }

        Ok(ChildHandle {
            child: Arc::new(Mutex::new(child)),
        })
    }
}

#[tokio::test]
async fn launches_real_zebrad_from_path() {
    // Quick PATH check to give a nicer error
    // (we avoid pulling `which` as a dep; a --version probe is fine).
    let present = std::process::Command::new("zebrad")
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !present {
        eprintln!("skipping: `zebrad` not found in PATH");
        return;
    }

    // Choose a free RPC port
    let rpc_port = portpicker::pick_unused_port().expect("find free port");
    let rpc_addr = format!("127.0.0.1:{rpc_port}").parse().unwrap();

    // Launch via adapter. It will emit a temp zebrad.toml that binds to our RPC port,
    // and the backend will wait until that TCP port opens.
    let cfg = ZebradConfig {
        zebrad_bin: Some("zebrad".into()), // use PATH
        rpc_listen_addr: Some(rpc_addr),
        ..Default::default()
    };

    let z = Zebrad::<ProcessBackend>::launch(cfg, &ProcessBackend)
        .await
        .expect("zebrad launch");

    // Verify the port is what we asked for
    assert_eq!(z.rpc_port(), rpc_port);

    // Optional: try a TCP connect ourselves as an extra sanity check
    let addr = format!("127.0.0.1:{rpc_port}");
    let _ = TcpStream::connect(addr).expect("rpc reachable");
}
