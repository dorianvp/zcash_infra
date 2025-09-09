//! Emit config files for concrete services (zebrad, zcashd, zainod, lwd).
//! These helpers live in `zcash-services` (not core) because they encode
//! daemon-specific file formats and wiring rules.

use std::{
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
};
use zcash_services_core::LocalNetwork;

/// Filenames are kept public so tests/adapters can refer to them.
pub const ZEBRAD_FILENAME: &str = "zebrad.toml";

/// Describe the ports we want zebrad to bind to.
#[derive(Clone, Copy, Debug)]
pub struct ZebradPorts {
    pub network: u16, // p2p listen
    pub rpc: u16,     // zebra-rpc
    pub indexer: u16, // zebra indexer rpc (if enabled)
}

/// Minimal network enum (extend as needed).
#[derive(Clone, Copy, Debug)]
pub enum ZebradNet {
    Mainnet,
    Testnet,
    Regtest,
}

impl std::fmt::Display for ZebradNet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::Mainnet => "Mainnet",
            Self::Testnet => "Testnet",
            Self::Regtest => "Regtest",
        };
        f.write_str(s)
    }
}

/// Write a `zebrad.toml` with:
//  - listen addrs bound to 127.0.0.1 and the chosen ports
//  - indexer listen (host-only)
//  - cookie auth disabled for local testing
//  - mining section only for Regtest if a miner address is provided
//  - activation heights for Regtest derived from `LocalNetwork`
/// Returns the TOML path.
pub fn write_zebrad_toml(
    config_dir: &Path,
    cache_dir: &Path,
    ports: ZebradPorts,
    net: ZebradNet,
    consensus: &LocalNetwork,
    miner_address: Option<&str>,
) -> std::io::Result<PathBuf> {
    fs::create_dir_all(config_dir)?;
    fs::create_dir_all(cache_dir)?;

    let cache_dir_str = cache_dir.to_str().unwrap_or(".");
    let path = config_dir.join(ZEBRAD_FILENAME);
    let mut f = File::create(&path)?;

    let network_listen_port = ports.rpc;
    let network_string = net.to_string();
    let chain_cache = cache_dir_str;
    let rpc_listen_port = ports.rpc;
    let indexer_listen_port = ports.indexer;

    writeln!(
        f,
        "\
[consensus]
checkpoint_sync = true

[mempool]
eviction_memory_time = \"1h\"
tx_cost_limit = 80000000

[metrics]

[network]
cache_dir = false
crawl_new_peer_interval = \"1m 1s\"
initial_mainnet_peers = [
    \"dnsseed.z.cash:8233\",
    \"dnsseed.str4d.xyz:8233\",
    \"mainnet.seeder.zfnd.org:8233\",
    \"mainnet.is.yolo.money:8233\",
]
initial_testnet_peers = [
    \"dnsseed.testnet.z.cash:18233\",
    \"testnet.seeder.zfnd.org:18233\",
    \"testnet.is.yolo.money:18233\",
]
listen_addr = \"127.0.0.1:{network_listen_port}\"
max_connections_per_ip = 1
network = \"{network_string}\"
peerset_initial_target_size = 25

[rpc]
cookie_dir = \"{chain_cache}\"
debug_force_finished_sync = false
enable_cookie_auth = false
parallel_cpu_threads = 0
listen_addr = \"127.0.0.1:{rpc_listen_port}\"
indexer_listen_addr = \"127.0.0.1:{indexer_listen_port}\"

[state]
cache_dir = \"{chain_cache}\"
delete_old_database = true
# ephemeral is set false to enable chain caching
ephemeral = false

[sync]
checkpoint_verify_concurrency_limit = 1000
download_concurrency_limit = 50
full_verify_concurrency_limit = 20
parallel_cpu_threads = 0

[tracing]
buffer_limit = 128000
force_use_color = false
use_color = true
#log_file = \"/home/aloe/.zebradtemplogfile\"
filter = \"debug\"
use_journald = false"
    )
    .unwrap();

    // Regtest-only mining + activation heights
    if matches!(net, ZebradNet::Regtest) {
        if let Some(addr) = miner_address {
            writeln!(f, "[mining]")?;
            writeln!(f, "miner_address = \"{}\"\n", addr)?;
        }

        // Activation heights: canopy must be 1 for regtest; later heights from LocalNetwork
        // (If canopy is not 1 in the provided `consensus`, callers should set it before calling.)
        writeln!(f, "[network.testnet_parameters.activation_heights]")?;
        writeln!(
            f,
            "Canopy = {}",
            consensus.canopy.map(|h| u32::from(h)).unwrap_or(1)
        )?;
        if let Some(nu5) = consensus.nu5 {
            writeln!(f, "NU5 = {}", u32::from(nu5))?;
        }
        if let Some(nu6) = consensus.nu6 {
            writeln!(f, "NU6 = {}", u32::from(nu6))?;
        }
        if let Some(nu6_1) = consensus.nu6_1 {
            writeln!(f, "\"NU6.1\" = {}", u32::from(nu6_1))?;
        }
    }

    Ok(path)
}
