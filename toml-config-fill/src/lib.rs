#![doc = include_str!("../docs/guide.md")]

mod config;
#[doc(hidden)]
pub mod derive_support;
mod overrides;

pub use config::{Config, ConfigError, ConfigState, RootConfig};
pub use overrides::ConfigField;
pub use toml_config_fill_derive::Config;
pub use toml_edit::{self, Table};
