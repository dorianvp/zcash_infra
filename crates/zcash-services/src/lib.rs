pub mod config;
pub mod validator_cmd;
pub mod validator_zebrad;

pub use validator_cmd::{CmdValidator, CmdValidatorConfig};
pub use validator_zebrad::{Zebrad, ZebradConfig};
