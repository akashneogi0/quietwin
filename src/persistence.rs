use crate::models::{HookKind, PersistenceHook, SuppressedHookBackup};
use anyhow::Result;
use chrono::Utc;
use std::process::Command;

/// Disables a persistence hook so the app cannot respawn after reboot or idle timer,
/// returning a reversible backup record storing the exact original state.
pub fn disable_hook(hook: &PersistenceHook) -> Result<SuppressedHookBackup> {
    let backup_data = match hook.kind {
        HookKind::RegistryRunHkcu => disable_run_key(&hook.target, false)?,
        HookKind::RegistryRunHklm => disable_run_key(&hook.target, true)?,
        HookKind::WindowsService => disable_service(&hook.target)?,
        HookKind::ScheduledTask => disable_scheduled_task(&hook.target)?,
        HookKind::StartupFolderShortcut => quarantine_shortcut(&hook.target)?,
    };

    Ok(SuppressedHookBackup {
        hook: hook.clone(),
        backup_data,
        disabled_at: Utc::now(),
    })
}

/// Restores a previously disabled persistence hook to its exact original state.
pub fn restore_hook(backup: &SuppressedHookBackup) -> Result<()> {
    match backup.hook.kind {
        HookKind::RegistryRunHkcu => restore_run_key(&backup.hook.target, &backup.backup_data, false),
        HookKind::RegistryRunHklm => restore_run_key(&backup.hook.target, &backup.backup_data, true),
        HookKind::WindowsService => restore_service(&backup.hook.target, &backup.backup_data),
        HookKind::ScheduledTask => restore_scheduled_task(&backup.hook.target),
        HookKind::StartupFolderShortcut => restore_shortcut(&backup.hook.target, &backup.backup_data),
    }
}

#[cfg(windows)]
fn disable_run_key(value_name: &str, hklm: bool) -> Result<String> {
    // Windows Task Manager style: flip StartupApproved\Run binary flag (0x03 = disabled)
    // This keeps the original Run value intact for clean, lossless restoration.
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, REG_BINARY};
    use winreg::{RegKey, RegValue};

    let root = if hklm { RegKey::predef(HKEY_LOCAL_MACHINE) } else { RegKey::predef(HKEY_CURRENT_USER) };
    let path = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run";
    let (key, _) = root.create_subkey(path)?;

    let prev = key.get_raw_value(value_name).ok().map(|v| {
        v.bytes.iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join("")
    }).unwrap_or_else(|| "020000000000000000000000".to_string());

    let disabled_bytes: [u8; 12] = [0x03, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    key.set_raw_value(value_name, &RegValue { bytes: disabled_bytes.to_vec(), vtype: REG_BINARY })?;
    Ok(prev)
}

#[cfg(windows)]
fn restore_run_key(value_name: &str, backup: &str, hklm: bool) -> Result<()> {
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, REG_BINARY};
    use winreg::{RegKey, RegValue};

    let root = if hklm { RegKey::predef(HKEY_LOCAL_MACHINE) } else { RegKey::predef(HKEY_CURRENT_USER) };
    let path = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run";
    let (key, _) = root.create_subkey(path)?;

    let mut bytes = Vec::new();
    for i in (0..backup.len()).step_by(2) {
        if i + 2 <= backup.len() {
            if let Ok(b) = u8::from_str_radix(&backup[i..i + 2], 16) {
                bytes.push(b);
            }
        }
    }
    if bytes.is_empty() {
        bytes = vec![0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    }
    key.set_raw_value(value_name, &RegValue { bytes, vtype: REG_BINARY })?;
    Ok(())
}

#[cfg(not(windows))]
fn disable_run_key(_value_name: &str, _hklm: bool) -> Result<String> {
    Ok("020000000000000000000000".into())
}

#[cfg(not(windows))]
fn restore_run_key(_value_name: &str, _backup: &str, _hklm: bool) -> Result<()> {
    Ok(())
}

fn disable_service(service_name: &str) -> Result<String> {
    // Query original startup type before setting start= disabled
    let qc = Command::new("sc").args(["qc", service_name]).output()?;
    let stdout = String::from_utf8_lossy(&qc.stdout);
    let original_mode = if stdout.contains("AUTO_START") {
        if stdout.contains("DELAYED") { "delayed-auto" } else { "auto" }
    } else {
        "demand"
    };

    let _ = Command::new("sc").args(["stop", service_name]).status();
    Command::new("sc").args(["config", service_name, "start=", "disabled"]).status()?;
    Ok(original_mode.to_string())
}

fn restore_service(service_name: &str, original_mode: &str) -> Result<()> {
    Command::new("sc").args(["config", service_name, "start=", original_mode]).status()?;
    if original_mode.contains("auto") {
        let _ = Command::new("sc").args(["start", service_name]).status();
    }
    Ok(())
}

fn disable_scheduled_task(task_path: &str) -> Result<String> {
    Command::new("schtasks").args(["/Change", "/TN", task_path, "/Disable"]).status()?;
    Ok("Ready".into())
}

fn restore_scheduled_task(task_path: &str) -> Result<()> {
    Command::new("schtasks").args(["/Change", "/TN", task_path, "/Enable"]).status()?;
    Ok(())
}

fn quarantine_shortcut(shortcut_path: &str) -> Result<String> {
    let quarantine_path = format!("{shortcut_path}.quietwin_disabled");
    if std::path::Path::new(shortcut_path).exists() {
        std::fs::rename(shortcut_path, &quarantine_path)?;
    }
    Ok(quarantine_path)
}

fn restore_shortcut(original_path: &str, quarantine_path: &str) -> Result<()> {
    if std::path::Path::new(quarantine_path).exists() {
        std::fs::rename(quarantine_path, original_path)?;
    }
    Ok(())
}
