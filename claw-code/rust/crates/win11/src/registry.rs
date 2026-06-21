use crate::error::{Win11Error, Win11Result};

/// Read a string value from the Windows registry.
///
/// On non-Windows platforms this always returns `ShellNotApplicable`. On
/// Windows it uses the `windows-registry` style via `reg` command fallback
/// to avoid pulling in a large crate. The value is returned verbatim.
#[cfg(target_os = "windows")]
pub fn read_string(hive: &str, key: &str, value: &str) -> Win11Result<String> {
    use std::process::Command;

    let output = Command::new("reg")
        .args(["query", &format!("{hive}\\{key}"), "/v", value])
        .output()
        .map_err(Win11Error::Io)?;

    if !output.status.success() {
        return Err(Win11Error::RegistryRead(format!(
            "reg query failed for {hive}\\{key}\\{value}"
        )));
    }

    let text = String::from_utf8_lossy(&output.stdout);
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with(value) {
            let parts: Vec<&str> = line.splitn(3, "REG_").collect();
            if parts.len() == 2 {
                return Ok(parts[1].trim().to_string());
            }
            if parts.len() > 2 {
                return Ok(parts[2].trim().to_string());
            }
        }
    }
    Err(Win11Error::RegistryRead(format!(
        "value {value} not found in {hive}\\{key}"
    )))
}

#[cfg(not(target_os = "windows"))]
pub fn read_string(_hive: &str, _key: &str, _value: &str) -> Win11Result<String> {
    Err(Win11Error::ShellNotApplicable)
}
