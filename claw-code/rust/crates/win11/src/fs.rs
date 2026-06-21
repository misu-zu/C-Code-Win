use std::path::{Path, PathBuf};

/// Normalizes a path that may contain Windows drive letters, UNC prefixes,
/// mixed separators, or `~` home references.
///
/// The function is pure: it does not touch the filesystem. It is designed
/// to be safe for inputs received from JSON tool payloads so that path
/// validation can happen before any IO.
#[must_use]
pub fn normalize_path(path: &str) -> PathBuf {
    if path.is_empty() {
        return PathBuf::from(".");
    }

    let expanded = expand_tilde(path);
    let mut buf = expanded.replace('/', "\\");

    // Keep existing UNC prefix intact; otherwise a leading double slash
    // would be collapsed by the PathBuf constructor.
    if let Some(rest) = strip_unc(&buf) {
        return PathBuf::from(format!("\\\\{rest}"));
    }

    PathBuf::from(buf)
}

/// Expands a leading `~` or `~user` to the user profile directory.
#[must_use]
pub fn expand_tilde(path: &str) -> String {
    if let Some(rest) = path.strip_prefix("~") {
        let user_profile = std::env::var("USERPROFILE")
            .or_else(|_| std::env::var("HOME"))
            .unwrap_or_else(|_| ".".to_string());
        let rest = rest.strip_prefix('/').or(rest.strip_prefix('\\')).unwrap_or(rest);
        if rest.is_empty() {
            return user_profile;
        }
        return format!("{user_profile}\\{rest}");
    }
    path.to_string()
}

fn strip_unc(value: &str) -> Option<String> {
    if value.starts_with("\\\\") || value.starts_with("//") {
        let trimmed = value.trim_start_matches(|c| c == '\\' || c == '/');
        if trimmed.len() < value.len() {
            return Some(trimmed.to_string());
        }
    }
    None
}

/// Returns whether the path is absolute on Windows.
#[must_use]
pub fn is_windows_absolute(path: &str) -> bool {
    let p = path.as_bytes();
    if p.len() >= 3 && p[1] == b':' && (p[2] == b'\\' || p[2] == b'/') {
        return p[0].is_ascii_alphabetic();
    }
    path.starts_with("\\\\") || path.starts_with("//")
}

/// Returns a path relative to `base` if possible, using Windows-style
/// separators for display.
#[must_use]
pub fn display_relative(path: &Path, base: &Path) -> String {
    pathdiff::diff_paths(path, base)
        .map(|p| p.to_string_lossy().replace('/', "\\"))
        .unwrap_or_else(|| path.to_string_lossy().replace('/', "\\"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn normalizes_mixed_separators() {
        assert_eq!(normalize_path("C:/Users/x/y"), PathBuf::from("C:\\Users\\x\\y"));
    }

    #[test]
    fn preserves_unc_prefix() {
        assert_eq!(normalize_path("//server/share"), PathBuf::from("\\\\server\\share"));
    }

    #[test]
    fn expands_tilde_when_home_set() {
        std::env::set_var("HOME", "/home/test");
        assert_eq!(expand_tilde("~/foo"), "/home/test\\foo");
    }
}
