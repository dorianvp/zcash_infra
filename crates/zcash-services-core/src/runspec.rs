//! Backend-agnostic run specification (image/cmd, env, ports, mounts, waits).

/// How to run a service: either a container image or a local binary.
#[derive(Clone, Debug)]
pub enum ImageOrCmd {
    /// Container image name (e.g. `ghcr.io/zingolabs/zebrad:2.1.0`) and args.
    Image {
        /// Image name
        name: String,

        /// Arguments passed to the container
        args: Vec<String>,
    },
    /// Local binary path and args.
    Cmd {
        /// Path to binary
        bin: std::path::PathBuf,

        /// Arguments passed to the binary
        args: Vec<String>,
    },
}

/// A host <-> container bind mount (or just a structured mount description).
#[derive(Clone, Debug)]
pub struct MountSpec {
    /// Host-side absolute path.
    pub host: std::path::PathBuf,

    /// Container-side path (use `/config`, `/data`, etc.). Ignored for local processes.
    pub container: String,

    /// If true, mount as read-only (containers).
    pub read_only: bool,
}

/// Strategy for waiting until a service is ready.
#[derive(Clone, Debug)]
pub enum WaitSpec {
    /// Do not wait.
    None,

    /// Consider the service ready when this TCP port accepts connections.
    Tcp {
        /// Port number
        port: u16,
    },

    /// Consider ready when stdout/stderr contains this substring.
    LogContains(String),
}

/// A backend-agnostic description of how to start a service.
#[derive(Clone, Debug)]
pub struct RunSpec {
    /// Run as a container image or a local command.
    pub image_or_cmd: ImageOrCmd,

    /// Environment variables.
    pub env: Vec<(String, String)>,

    /// Ports to expose/map. For local processes, this is metadata.
    pub expose: Vec<u16>,

    /// Host <-> container mounts (containers) or metadata (process).
    pub mounts: Vec<MountSpec>,

    /// Readiness strategy.
    pub wait: WaitSpec,

    /// Working directory (optional).
    pub workdir: Option<String>,
}

impl RunSpec {
    /// Convenience constructor for a local command.
    pub fn cmd(bin: impl Into<std::path::PathBuf>, args: Vec<String>) -> Self {
        Self {
            image_or_cmd: ImageOrCmd::Cmd {
                bin: bin.into(),
                args,
            },
            env: vec![],
            expose: vec![],
            mounts: vec![],
            wait: WaitSpec::None,
            workdir: None,
        }
    }

    /// Convenience constructor for a container image.
    pub fn image(name: impl Into<String>, args: Vec<String>) -> Self {
        Self {
            image_or_cmd: ImageOrCmd::Image {
                name: name.into(),
                args,
            },
            env: vec![],
            expose: vec![],
            mounts: vec![],
            wait: WaitSpec::None,
            workdir: None,
        }
    }
}
