use std::path::PathBuf;

/// Returns a directory suitable for Claw configuration on Windows 11.
///
/// Priority:
/// 1. `CLAW_CONFIG_HOME` if set.
/// 2. `LOCALAPPDATA\Programs\claw` on Windows.
/// 3. `HOME/.claw` when `HOME` is present.
/// 4. `.claw` fallback.
#[must_use]
pub fn default_config_home() -> PathBuf {
    std::env::var_os("CLAW_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("LOCALAPPDATA").map(|local| {
                let mut p = PathBuf::from(local);
                p.push("Programs");
                p.push("claw");
                p
            })
        })
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".claw")))
        .unwrap_or_else(|| PathBuf::from(".claw"))
}

/// Returns the conventional Windows install root for `claw.exe`.
#[must_use]
pub fn install_root() -> PathBuf {
    default_config_home()
}

/// Returns the path to the PowerShell executable, preferring `pwsh` (PowerShell 7+)
/// and falling back to `powershell` (Windows PowerShell 5.1).
#[must_use]
pub fn powershell_exe() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Some(p) = find_exe("pwsh.exe") {
            return p;
        }
        if let Some(p) = find_exe("powershell.exe") {
            return p;
        }
        PathBuf::from("powershell.exe")
    }
    #[cfg(not(target_os = "windows"))]
    {
        PathBuf::from("pwsh")
    }
}

#[cfg(target_os = "windows")]
fn find_exe(name: &str) -> Option<PathBuf> {
    use std::os::windows::process::CommandExt;
    let mut cmd = std::process::Command::new("where");
    cmd.arg(name).creation_flags(0x08000000); // CREATE_NO_WINDOW
    let output = cmd.output().ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8(output.stdout)
        .ok()?
        .lines()
        .next()
        .map(PathBuf::from)
}

#[cfg(not(target_os = "windows"))]
fn find_exe(_name: &str) -> Option<PathBuf> {
    None
}
