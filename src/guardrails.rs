use std::path::Path;

/// Critical Windows processes that must NEVER be terminated or suppressed.
/// Killing these causes immediate BSODs, forced reboots, or lost desktop shells.
const PROTECTED_PROCESSES: &[&str] = &[
    "system",
    "registry",
    "smss.exe",
    "csrss.exe",
    "wininit.exe",
    "services.exe",
    "lsass.exe",
    "lsm.exe",
    "winlogon.exe",
    "dwm.exe",
    "fontdrvhost.exe",
    "sihost.exe",
    "ctfmon.exe",
    "explorer.exe",
    "spoolsv.exe",
    "audiodg.exe",
    "msmpeng.exe",
    "securityhealthservice.exe",
    "conhost.exe",
];

pub fn is_protected_process(name: &str, exe_path: &str) -> bool {
    let lower = name.trim().to_ascii_lowercase();
    if PROTECTED_PROCESSES.contains(&lower.as_str()) {
        return true;
    }

    // Never terminate our own process or direct System32 driver hosts
    let current_exe = std::env::current_exe()
        .ok()
        .and_then(|p| p.file_name().map(|f| f.to_string_lossy().to_ascii_lowercase()));

    if current_exe.as_deref() == Some(lower.as_str()) {
        return true;
    }

    // Guard core svchost instances living directly inside System32
    if lower == "svchost.exe" && !exe_path.is_empty() {
        let normalized = exe_path.to_ascii_lowercase();
        return normalized.contains("\\windows\\system32\\");
    }

    false
}

pub fn is_safe_relaunch_path(path: &str) -> bool {
    if path.trim().is_empty() {
        return false;
    }
    Path::new(path).exists()
}
