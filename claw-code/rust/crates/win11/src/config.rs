use std::path::{Path, PathBuf};

use crate::env::{default_config_home, install_root};
use crate::error::{Win11Error, Win11Result};

/// Windows-specific configuration bundle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Win11Config {
    pub config_home: PathBuf,
    pub install_root: PathBuf,
    pub use_powershell_core: bool,
    pub sandbox_home: PathBuf,
    pub sandbox_tmp: PathBuf,
}

impl Default for Win11Config {
    fn default() -> Self {
        let home = default_config_home();
        Self {
            install_root: install_root(),
            sandbox_home: PathBuf::from(".sandbox-home"),
            sandbox_tmp: PathBuf::from(".sandbox-tmp"),
            use_powershell_core: true,
            config_home: home,
        }
    }
}

impl Win11Config {
    /// Build a config scoped to a specific workspace directory.
    #[must_use]
    pub fn for_workspace(cwd: impl AsRef<Path>) -> Self {
        let cwd = cwd.as_ref();
        let mut cfg = Self::default();
        cfg.sandbox_home = cwd.join(".sandbox-home");
        cfg.sandbox_tmp = cwd.join(".sandbox-tmp");
        cfg
    }

    /// Ensure sandbox directories exist.
    pub fn prepare_sandbox_dirs(&self) -> Win11Result<()> {
        std::fs::create_dir_all(&self.sandbox_home).map_err(Win11Error::Io)?;
        std::fs::create_dir_all(&self.sandbox_tmp).map_err(Win11Error::Io)?;
        Ok(())
    }
}
