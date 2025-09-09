#![warn(missing_docs)]
//! Core traits and types for launching and coordinating Zcash services.
//!
//! This crate is intentionally small and *does not* contain any concrete
//! process logic or pair-specific wiring. Put those in `zcash-services-services`.

/// Canonical consensus/network description
pub use zcash_protocol::local_consensus::LocalNetwork;

pub mod backend;
pub mod error;
pub mod localnet;
pub mod runspec;
pub mod service;

pub use backend::{ProcBackend, ProcHandle};
pub use error::InfraError;
pub use localnet::LocalNet;
pub use runspec::{ImageOrCmd, MountSpec, RunSpec, WaitSpec};
pub use service::{Indexer, Validator};
