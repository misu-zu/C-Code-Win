use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use tokio::process::Command as TokioCommand;
use tokio::time::timeout;

use crate::detect::{is_powershell, is_windows_11};
use crate::env::powershell_exe;
use crate::error::{Win11Error, Win11Result};
use crate::guard::{is_potentially_infinite, ProcessGuard};
use crate::token::{first_command_token, tokenize};

/// Input schema for the PowerShell execution tool.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PowerShellInput {
    pub command: String,
    #[serde(default)]
    pub timeout: Option<u64>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(rename = "run_in_background", default)]
    pub run_in_background: bool,
}

/// Output returned from a PowerShell tool invocation.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PowerShellOutput {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: Option<i32>,
    pub interrupted: bool,
    #[serde(rename = "backgroundTaskId", default, skip_serializing_if = "Option::is_none")]
    pub background_task_id: Option<String>,
    #[serde(rename = "executionMode", default)]
    pub execution_mode: String,
}

/// Execute a PowerShell command with the configured guard.
///
/// On non-Windows platforms this tries `pwsh` so that tests and CI can
/// still exercise the surface. Returns an error if the command is flagged as
/// a potential infinite loop.
pub fn execute_powershell(input: PowerShellInput) -> Win11Result<PowerShellOutput> {
    if is_potentially_infinite(&input.command) {
        return Err(Win11Error::CommandParse(
            "command was rejected by the infinite-loop guard".to_string(),
        ));
    }

    let cwd = std::env::current_dir()?;
    let mode = select_execution_mode(&input.command);
    if input.run_in_background {
        let mut child = build_command(&input.command, &cwd, false);
        let child = child
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(Win11Error::Io)?;
        return Ok(PowerShellOutput {
            stdout: String::new(),
            stderr: String::new(),
            exit_code: None,
            interrupted: false,
            background_task_id: Some(child.id().to_string()),
            execution_mode: mode,
        });
    }

    let guard = ProcessGuard::default();
    let timeout_ms = input.timeout.unwrap_or(guard.timeout.as_millis() as u64);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(Win11Error::Io)?;
    runtime.block_on(execute_powershell_async(input, cwd, timeout_ms, mode))
}

async fn execute_powershell_async(
    input: PowerShellInput,
    cwd: PathBuf,
    timeout_ms: u64,
    mode: String,
) -> Win11Result<PowerShellOutput> {
    let mut command = build_async_command(&input.command, &cwd);
    let result = timeout(Duration::from_millis(timeout_ms), command.output()).await;
    match result {
        Ok(Ok(output)) => Ok(PowerShellOutput {
            stdout: truncate_output(String::from_utf8_lossy(&output.stdout)),
            stderr: truncate_output(String::from_utf8_lossy(&output.stderr)),
            exit_code: output.status.code(),
            interrupted: false,
            background_task_id: None,
            execution_mode: mode,
        }),
        Ok(Err(e)) => Err(Win11Error::Io(e)),
        Err(_) => Err(Win11Error::Timeout {
            command: input.command,
            timeout_ms,
        }),
    }
}

fn build_command(command: &str, cwd: &Path, no_window: bool) -> Command {
    let mut cmd = Command::new(powershell_exe());
    cmd.arg("-NoProfile")
        .arg("-ExecutionPolicy")
        .arg("Bypass")
        .arg("-Command")
        .arg(command)
        .current_dir(cwd);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        if no_window {
            cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
        }
    }
    cmd
}

fn build_async_command(command: &str, cwd: &Path) -> TokioCommand {
    let mut cmd = TokioCommand::new(powershell_exe());
    cmd.arg("-NoProfile")
        .arg("-ExecutionPolicy")
        .arg("Bypass")
        .arg("-Command")
        .arg(command)
        .current_dir(cwd)
        .stdin(Stdio::null());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    cmd
}

/// Choose whether to run via PowerShell 7, Windows PowerShell 5, or a
/// cross-platform fallback.
fn select_execution_mode(command: &str) -> String {
    let tokens = tokenize(command);
    if let Some(first) = first_command_token(&tokens) {
        if first.eq_ignore_ascii_case("powershell") {
            return "windows-powershell-5".to_string();
        }
    }
    if is_windows_11() || is_powershell() {
        let exe = powershell_exe();
        if exe.file_stem().is_some_and(|s| s.eq_ignore_ascii_case("pwsh")) {
            "powershell-7".to_string()
        } else {
            "windows-powershell-5".to_string()
        }
    } else {
        "pwsh-cross-platform".to_string()
    }
}

fn truncate_output(s: std::borrow::Cow<'_, str>) -> String {
    const MAX: usize = 16_384;
    if s.len() <= MAX {
        return s.into_owned();
    }
    let mut end = MAX;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}\n\n[output truncated — exceeded {MAX} bytes]", &s[..end])
}

impl From<io::Error> for PowerShellOutput {
    fn from(error: io::Error) -> Self {
        Self {
            stdout: String::new(),
            stderr: error.to_string(),
            exit_code: Some(-1),
            interrupted: true,
            background_task_id: None,
            execution_mode: "error".to_string(),
        }
    }
}
