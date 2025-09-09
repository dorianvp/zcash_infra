use crate::config::{self, ZebradNet, ZebradPorts};
use async_trait::async_trait;
use std::{fs, net::SocketAddr, path::PathBuf};
use tempfile::TempDir;
use zcash_protocol::consensus::BlockHeight;
use zcash_services_core::{
    InfraError, LocalNetwork, ProcBackend, ProcHandle, RunSpec, Validator, WaitSpec,
};

fn dump_file(tag: &str, p: &std::path::Path) {
    match fs::read_to_string(p) {
        Ok(s) => {
            eprintln!("===== {tag}: {} =====", p.display());
            eprintln!("{s}");
            eprintln!("===== end {tag} =====");
        }
        Err(e) => eprintln!("could not read {tag} {}: {e}", p.display()),
    }
}

#[derive(Clone, Debug)]
pub struct ZebradConfig {
    pub consensus: LocalNetwork,
    pub zebrad_bin: Option<PathBuf>,
    pub config_dir: Option<PathBuf>, // where zebrad.toml goes (temp if None)
    pub cache_dir: Option<PathBuf>,  // state/cache dir (temp if None)
    pub rpc_listen_addr: Option<SocketAddr>,
    pub network_listen_port: Option<u16>,
    pub indexer_listen_port: Option<u16>,
    pub miner_address: Option<String>, // for regtest mining
    pub net: ZebradNet,                // Mainnet/Testnet/Regtest
    pub extra_args: Vec<String>,
}

impl Default for ZebradConfig {
    fn default() -> Self {
        Self {
            consensus: LocalNetwork {
                overwinter: Some(BlockHeight::from(1)),
                sapling: Some(BlockHeight::from(1)),
                blossom: Some(BlockHeight::from(1)),
                heartwood: Some(BlockHeight::from(1)),
                canopy: Some(BlockHeight::from(1)),
                nu5: Some(BlockHeight::from(1)),
                nu6: Some(BlockHeight::from(1)),
                nu6_1: Some(BlockHeight::from(1)),
            },
            zebrad_bin: None,
            config_dir: None,
            cache_dir: None,
            rpc_listen_addr: Some("127.0.0.1:8232".parse().unwrap()),
            network_listen_port: Some(38233),
            indexer_listen_port: Some(9067),
            miner_address: None,
            net: ZebradNet::Regtest,
            extra_args: vec![],
        }
    }
}

pub struct Zebrad<B: ProcBackend> {
    handle: B::Handle,
    rpc_addr: SocketAddr,
    _own_cfg: Option<TempDir>,
    _own_cache: Option<TempDir>,
}

#[async_trait]
impl<B: ProcBackend> Validator<B> for Zebrad<B> {
    type Config = ZebradConfig;

    async fn launch(cfg: Self::Config, backend: &B) -> Result<Self, InfraError> {
        // pick dirs (use temp if not provided)
        let (cfg_dir, own_cfg) = match cfg.config_dir {
            Some(ref d) => (d.clone(), None),
            None => {
                let t = tempfile::tempdir()?;
                (t.path().to_path_buf(), Some(t))
            }
        };
        let (cache_dir, own_cache) = match cfg.cache_dir {
            Some(ref d) => (d.clone(), None),
            None => {
                let t = tempfile::tempdir()?;
                (t.path().to_path_buf(), Some(t))
            }
        };

        // pick ports
        let rpc_addr = cfg
            .rpc_listen_addr
            .unwrap_or_else(|| "127.0.0.1:8232".parse().unwrap());
        let ports = ZebradPorts {
            network: cfg.network_listen_port.unwrap_or(38233),
            rpc: rpc_addr.port(),
            indexer: cfg.indexer_listen_port.unwrap_or(9067),
        };

        // write zebrad.toml and show it
        let toml_path = config::write_zebrad_toml(
            &cfg_dir,
            &cache_dir,
            ports,
            cfg.net,
            &cfg.consensus,
            cfg.miner_address.as_deref(),
        )?;
        let toml_path = toml_path.canonicalize().unwrap_or(toml_path);
        dump_file("zebrad.toml", &toml_path);

        // build args: safer to pass --config before the subcommand on some builds
        let bin = cfg.zebrad_bin.clone().unwrap_or_else(|| "zebrad".into());
        let mut args = vec![
            "--config".to_string(),
            toml_path.display().to_string(),
            "start".to_string(),
        ];
        args.extend(cfg.extra_args);

        let mut spec = RunSpec::cmd(bin.clone(), args.clone());
        spec.wait = WaitSpec::Tcp {
            port: rpc_addr.port(),
        };
        spec.expose = vec![rpc_addr.port()];

        // Try to run via backend; on error, dump config and run a diagnostic spawn to show stderr.
        match backend.run(spec).await {
            Ok(handle) => Ok(Self {
                handle,
                rpc_addr,
                _own_cfg: own_cfg,
                _own_cache: own_cache,
            }),
            Err(e) => {
                eprintln!("backend.run() failed: {e}");
                dump_file("zebrad.toml (on error)", &toml_path);

                // Diagnostic: spawn zebrad directly so its stderr prints to the test output.
                // This does NOT replace your backend; it’s only to reveal the actual failure.
                let _ = std::process::Command::new(&bin)
                    .args(&args)
                    .stdout(std::process::Stdio::inherit())
                    .stderr(std::process::Stdio::inherit())
                    .status();

                Err(e)
            }
        }
    }

    fn rpc_port(&self) -> u16 {
        self.rpc_addr.port()
    }
    async fn generate_blocks(&self, _n: u32) -> Result<(), InfraError> {
        Err(InfraError::NotReady("zebrad mining not wired yet".into()))
    }
    fn print_stdout(&self) {
        let _ = self.handle.take_stdout();
    }
    fn print_stderr(&self) {
        let _ = self.handle.take_stderr();
    }
}
