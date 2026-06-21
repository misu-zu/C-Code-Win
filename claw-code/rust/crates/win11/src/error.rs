use std::fmt;
use std::io;

/// Errors specific to the Windows 11 optimization subsystem.
#[derive(Debug)]
pub enum Win11Error {
    Io(io::Error),
    PowerShellNotFound,
    CommandParse(String),
    PathNormalization(String),
    Timeout { command: String, timeout_ms: u64 },
    InvalidEncoding,
    RegistryRead(String),
    ShellNotApplicable,
}

impl fmt::Display for Win11Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::PowerShellNotFound => write!(f, "PowerShell executable not found"),
            Self::CommandParse(msg) => write!(f, "command parse error: {msg}"),
            Self::PathNormalization(msg) => write!(f, "path normalization error: {msg}"),
            Self::Timeout { command, timeout_ms } => {
                write!(f, "command timed out after {timeout_ms} ms: {command}")
            }
            Self::InvalidEncoding => write!(f, "invalid UTF-8 output from subprocess"),
            Self::RegistryRead(msg) => write!(f, "registry read error: {msg}"),
            Self::ShellNotApplicable => write!(f, "operation not applicable to non-Windows shell"),
        }
    }
}

impl std::error::Error for Win11Error {}

impl From<io::Error> for Win11Error {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

pub type Win11Result<T> = Result<T, Win11Error>;
