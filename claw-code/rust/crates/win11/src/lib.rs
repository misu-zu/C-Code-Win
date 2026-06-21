//! Windows 11 optimization subsystem for the `claw` agent harness.
//!
//! Provides PowerShell-native execution, path normalization, registry
//! introspection, and process guards that avoid the POSIX shims used on
//! other platforms. The crate is designed to compile on all targets but
//! only enables Win32 APIs when `target_os = "windows"`.

pub mod config;
pub mod detect;
pub mod env;
pub mod error;
pub mod fs;
pub mod guard;
pub mod powershell;
pub mod registry;
pub mod scripts;
pub mod token;

pub use error::{Win11Error, Win11Result};
