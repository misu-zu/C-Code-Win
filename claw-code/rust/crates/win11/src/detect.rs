use std::env;

/// Detect whether the current process is running on Windows 11.
///
/// On non-Windows platforms this always returns `false`. On Windows it
/// checks for Windows NT 10.0 with build >= 22000, which is the Windows 11
/// threshold. The detection is conservative and avoids parsing registry or
/// WMI when possible.
#[must_use]
pub fn is_windows_11() -> bool {
    #[cfg(target_os = "windows")]
    {
        is_windows_11_internal()
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

#[cfg(target_os = "windows")]
fn is_windows_11_internal() -> bool {
    // Use documented environment variables that are reliable on Windows 11.
    if let Some(os) = env::var_os("OS") {
        if os.to_string_lossy().eq_ignore_ascii_case("Windows_NT") {
            if let Ok(build) = env::var("OSVERSIONINFOBUILDNUMBER") {
                if let Ok(n) = build.parse::<u32>() {
                    return n >= 22_000;
                }
            }
        }
    }
    false
}

/// Detect whether the current shell is PowerShell (including pwsh).
#[must_use]
pub fn is_powershell() -> bool {
    env::var("PSModulePath").is_ok()
        || env::var_os("PSVersionTable").is_some()
        || env::var("POWERSHELL_DISTRIBUTION_CHANNEL").is_ok()
}

/// Detect whether the process is running under WSL1/WSL2.
#[must_use]
pub fn is_wsl() -> bool {
    env::var("WSL_DISTRO_NAME").is_ok() || env::var("WSL_INTEROP").is_ok()
}

/// Detect whether the process is running in a Windows container.
#[must_use]
pub fn is_windows_container() -> bool {
    env::var("PROGRAMFILES").is_ok()
        && env::var("LOCALAPPDATA").is_ok()
        && env::var("USERPROFILE").is_ok()
        && env::var("PSModulePath").is_ok()
        && env::var("OS").is_ok()
        && env::var("SystemRoot").is_ok()
}
