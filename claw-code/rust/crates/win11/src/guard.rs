use std::collections::HashSet;
use std::time::{Duration, Instant};

/// Process-guard configuration for PowerShell/bash execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProcessGuard {
    /// Maximum wall-clock time allowed for the process.
    pub timeout: Duration,
    /// If true, kill the process tree on timeout rather than just the leader.
    pub kill_tree: bool,
    /// Maximum bytes of stdout+stderr to collect before truncation.
    pub max_output_bytes: usize,
}

impl Default for ProcessGuard {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(300),
            kill_tree: true,
            max_output_bytes: 16_384,
        }
    }
}

impl ProcessGuard {
    /// Guard for short, read-only introspection commands.
    #[must_use]
    pub fn read_only() -> Self {
        Self {
            timeout: Duration::from_secs(30),
            kill_tree: false,
            max_output_bytes: 8_192,
        }
    }

    /// Guard for long-running builds or tests.
    #[must_use]
    pub fn build() -> Self {
        Self {
            timeout: Duration::from_secs(600),
            kill_tree: true,
            max_output_bytes: 65_536,
        }
    }
}

/// Detect commands that are likely to cause an infinite loop or hang.
///
/// This is a conservative heuristic used before dispatching to a shell.
/// It does not replace sandboxing; it only short-circuits obvious mistakes.
#[must_use]
pub fn is_potentially_infinite(command: &str) -> bool {
    let lower = command.to_ascii_lowercase();
    let blacklist: HashSet<&str> = [
        "for(;;)", "while($true)", "while(1)", "while( 1 )", "while ($true)",
        "while ($true)", "while(1 -eq 1)", "while($true -eq $true)",
        ":(){ :|:& };:", "while :; do", "while true; do", "while [ 1 ]; do",
        "while :", "while /bin/true", "while true",
    ]
    .into_iter()
    .collect();

    for pattern in &blacklist {
        if lower.contains(pattern) {
            return true;
        }
    }

    // Detect PowerShell `for ($i = 0; $i -lt ... )` without increment.
    if lower.contains("for (") && lower.contains("-lt") && !lower.contains("++") && !lower.contains("$i +=")
    {
        return true;
    }

    // Detect bash `while` without any sleep/timeout inside.
    if (lower.starts_with("while ") || lower.contains("; while ")) && !lower.contains("sleep")
    {
        return true;
    }

    false
}

/// Wraps an iterator so that it cannot loop for more than `max_iterations`.
#[derive(Debug, Clone, Copy)]
pub struct IterationLimiter {
    pub max_iterations: usize,
    pub deadline: Option<Instant>,
}

impl IterationLimiter {
    #[must_use]
    pub fn new(max_iterations: usize, timeout: Duration) -> Self {
        Self {
            max_iterations,
            deadline: Some(Instant::now() + timeout),
        }
    }

    pub fn check(&self, iteration: usize) -> bool {
        if iteration >= self.max_iterations {
            return false;
        }
        if let Some(deadline) = self.deadline {
            return Instant::now() < deadline;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_powershell_infinite_loop() {
        assert!(is_potentially_infinite("while ($true) { Write-Host x }"));
    }

    #[test]
    fn detects_bash_fork_bomb() {
        assert!(is_potentially_infinite(":(){ :|:& };:"));
    }

    #[test]
    fn allows_timed_bash_loop() {
        assert!(!is_potentially_infinite("while true; do sleep 1; done"));
    }
}
