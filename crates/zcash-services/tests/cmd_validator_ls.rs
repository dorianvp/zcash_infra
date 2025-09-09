// tests/cmd_validator_ls.rs
use async_trait::async_trait;
use std::io::Cursor;
use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::Arc;

use zcash_services::{CmdValidator, CmdValidatorConfig};
use zcash_services_core::{ImageOrCmd, InfraError, ProcBackend, ProcHandle, RunSpec, Validator};

/// Handle is Send + Sync because it only contains Arc<Vec<u8>>
struct PHandle {
    out: Arc<Vec<u8>>,
    err: Arc<Vec<u8>>,
}

impl ProcHandle for PHandle {
    fn mapped_port(&self, p: u16) -> u16 {
        p
    }
    fn kill(&self) { /* test-only: no-op; process already waited */
    }
    fn take_stdout(&self) -> Box<dyn Read + Send> {
        // Give a fresh reader each time
        Box::new(Cursor::new((*self.out).clone()))
    }
    fn take_stderr(&self) -> Box<dyn Read + Send> {
        Box::new(Cursor::new((*self.err).clone()))
    }
}

struct PBackend;

#[async_trait]
impl ProcBackend for PBackend {
    type Handle = PHandle;

    async fn run(&self, spec: RunSpec) -> Result<Self::Handle, InfraError> {
        let (mut cmd, args) = match spec.image_or_cmd {
            ImageOrCmd::Cmd { bin, args } => (Command::new(bin), args),
            ImageOrCmd::Image { .. } => {
                return Err(InfraError::Config(
                    "Image runs not supported in this test backend".into(),
                ));
            }
        };

        for (k, v) in spec.env {
            cmd.env(k, v);
        }
        if let Some(wd) = spec.workdir {
            cmd.current_dir(wd);
        }

        let mut child = cmd
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;

        // Blocking read is fine for a tiny test backend
        let mut out = Vec::new();
        let mut err = Vec::new();
        if let Some(mut s) = child.stdout.take() {
            use std::io::Read;
            s.read_to_end(&mut out).ok();
        }
        if let Some(mut s) = child.stderr.take() {
            use std::io::Read;
            s.read_to_end(&mut err).ok();
        }
        let _ = child.wait();

        println!("child stdout:\n{}", String::from_utf8_lossy(&out));
        eprintln!("child stderr:\n{}", String::from_utf8_lossy(&err));

        Ok(PHandle {
            out: Arc::new(out),
            err: Arc::new(err),
        })
    }
}

#[tokio::test]
async fn runs_ls_successfully() {
    // Use /bin/ls as our fake “validator”
    let cfg = CmdValidatorConfig {
        bin: "/bin/ls".into(),
        args: vec!["-la".into()],
        workdir: None,
        wait: None,
        env: vec![],
    };

    let v = CmdValidator::<PBackend>::launch(cfg, &PBackend)
        .await
        .expect("launch ls");
    assert_eq!(v.rpc_port(), 0);

    // Pull logs to ensure the handle paths work (and are Send+Sync)
    v.print_stdout();
    v.print_stderr();
}
