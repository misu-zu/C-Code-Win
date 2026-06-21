use std::path::PathBuf;

use crate::env::default_config_home;

/// Returns the directory where PowerShell companion scripts are staged.
#[must_use]
pub fn script_dir() -> PathBuf {
    default_config_home().join("scripts").join("Win11")
}

/// Names of the bundled PowerShell scripts that ship with the Win11 subsystem.
pub const BUNDLED_SCRIPT_NAMES: &[&str] = &[
    "Claw-Doctor.ps1",
    "Claw-Install.ps1",
    "Claw-Status.ps1",
    "Claw-Profile.ps1",
];
