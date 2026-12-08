#![forbid(unsafe_code)]
//! SigmaOS-helpdesk — system support/crash-reporting audit.
//!
//! Inspects the crash-reporting pipeline: kernel core_pattern,
//! systemd-coredump socket state, apport/whoopsie presence,
//! bug-reporting tools, and crash storage dirs.

use std::path::Path;

/// Crash backend detected.
#[derive(Debug, Clone, PartialEq)]
pub enum CrashBackend {
    SystemdCoredump,
    Apport,
    Absent,
    Other(String),
}

/// Classify a core_pattern value.
pub fn classify_core_pattern(pattern: &str) -> CrashBackend {
    let p = pattern.trim();
    if p.contains("systemd-coredump") {
        CrashBackend::SystemdCoredump
    } else if p.contains("apport") {
        CrashBackend::Apport
    } else if p.starts_with('|') {
        CrashBackend::Other(p.to_string())
    } else if p == "core" || p.is_empty() {
        CrashBackend::Absent
    } else {
        CrashBackend::Other(p.to_string())
    }
}

/// Parse apport enabled state from /etc/default/apport (enabled=1).
pub fn apport_enabled(text: &str) -> Option<bool> {
    for l in text.lines() {
        let l = l.trim();
        if let Some(v) = l.strip_prefix("enabled=") {
            return Some(v.trim() == "1");
        }
    }
    None
}

/// A support tool detected on the system.
#[derive(Debug, Clone)]
pub struct SupportTool {
    pub name: String,
    pub path: Option<String>,
}

/// Known support/bug-reporting tools.
pub const SUPPORT_TOOLS: &[&str] = &[
    "ubuntu-bug",
    "apport-cli",
    "whoopsie",
    "bug-report",
    "yelp",
    "zenity",
    "gdb",
    "coredumpctl",
    "systemd-coredump",
];

/// Check which tools exist on PATH.
pub fn detect_tools() -> Vec<SupportTool> {
    let path = std::env::var("PATH").unwrap_or_default();
    SUPPORT_TOOLS
        .iter()
        .map(|name| {
            let found = path
                .split(':')
                .map(|d| format!("{d}/{name}"))
                .find(|p| Path::new(p).is_file());
            SupportTool {
                name: name.to_string(),
                path: found,
            }
        })
        .collect()
}

/// Assess crash-reporting pipeline health.
pub fn assess(core_pattern: &str, apport_on: Option<bool>, tools: &[SupportTool]) -> Vec<String> {
    let mut notes = Vec::new();
    match classify_core_pattern(core_pattern) {
        CrashBackend::SystemdCoredump => {
            notes.push("crash backend: systemd-coredump (core_pattern piped)".into())
        }
        CrashBackend::Apport => notes.push("crash backend: apport".into()),
        CrashBackend::Absent => {
            notes.push("WARNING: core_pattern is 'core' or empty — no crash collection".into())
        }
        CrashBackend::Other(p) => notes.push(format!("core_pattern custom: {p}")),
    }
    if let Some(on) = apport_on {
        notes.push(format!("apport enabled={on}"));
    }
    let have = |n: &str| tools.iter().any(|t| t.name == n && t.path.is_some());
    if !have("coredumpctl") && !have("systemd-coredump") {
        notes.push("no coredumpctl/systemd-coredump — cannot inspect crashes".into());
    }
    if !have("gdb") {
        notes.push("gdb missing — limited crash triage".into());
    }
    notes
}

/// Live assessment.
pub fn live() -> (CrashBackend, Vec<SupportTool>, Vec<String>) {
    let pattern =
        std::fs::read_to_string("/proc/sys/kernel/core_pattern").unwrap_or_else(|_| "core".into());
    let backend = classify_core_pattern(&pattern);
    let apport = std::fs::read_to_string("/etc/default/apport")
        .ok()
        .and_then(|t| apport_enabled(&t));
    let tools = detect_tools();
    let notes = assess(&pattern, apport, &tools);
    (backend, tools, notes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify() {
        assert_eq!(
            classify_core_pattern("|/usr/lib/systemd/systemd-coredump %P"),
            CrashBackend::SystemdCoredump
        );
        assert_eq!(
            classify_core_pattern("|/usr/share/apport/apport %p %s %c %d %P"),
            CrashBackend::Apport
        );
        assert_eq!(classify_core_pattern("core"), CrashBackend::Absent);
        assert_eq!(
            classify_core_pattern("|/custom/handler"),
            CrashBackend::Other("|/custom/handler".into())
        );
    }

    #[test]
    fn apport_parse() {
        assert_eq!(apport_enabled("enabled=1\n"), Some(true));
        assert_eq!(apport_enabled("enabled=0\n"), Some(false));
        assert_eq!(apport_enabled("# nothing\n"), None);
    }

    #[test]
    fn assess_warns() {
        let notes = assess("core", None, &[]);
        assert!(notes.iter().any(|n| n.contains("WARNING")));
        assert!(notes.iter().any(|n| n.contains("gdb")));
    }
}
