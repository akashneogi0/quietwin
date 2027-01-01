use crate::guardrails::is_safe_relaunch_path;
use crate::killer::force_kill_app;
use crate::models::{BackgroundApp, SafetyTier, StateStore, SuppressedAppRecord};
use crate::persistence::{disable_hook, restore_hook};
use anyhow::{Context, Result};
use chrono::Utc;
use directories::ProjectDirs;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

pub fn state_file_path() -> Result<PathBuf> {
    let dirs = ProjectDirs::from("com", "quietwin", "quietwin")
        .context("Could not resolve %APPDATA% directory")?;
    let config_dir = dirs.config_dir();
    fs::create_dir_all(config_dir)?;
    Ok(config_dir.join("state.json"))
}

pub fn load_state() -> Result<StateStore> {
    let path = state_file_path()?;
    if !path.exists() {
        return Ok(StateStore::default());
    }
    let raw = fs::read_to_string(&path)?;
    Ok(serde_json::from_str(&raw).unwrap_or_default())
}

pub fn save_state(store: &mut StateStore) -> Result<()> {
    store.last_updated = Some(Utc::now());
    let path = state_file_path()?;
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(store)?;
    fs::write(&tmp, json)?;
    fs::rename(&tmp, &path)?;
    Ok(())
}

/// Suppresses one app: backs up hooks, disables persistence, then terminates processes.
pub fn suppress_app(app: &BackgroundApp, store: &mut StateStore) -> Result<()> {
    if app.safety == SafetyTier::Protected || store.pinned_app_ids.contains(&app.id) {
        return Ok(());
    }

    let mut hook_backups = Vec::new();
    for hook in &app.hooks {
        if let Ok(backup) = disable_hook(hook) {
            hook_backups.push(backup);
        }
    }

    force_kill_app(app)?;

    store.suppressed.insert(
        app.id.clone(),
        SuppressedAppRecord {
            app_id: app.id.clone(),
            display_name: app.display_name.clone(),
            relaunch_path: app.relaunch_path.clone(),
            hooks: hook_backups,
            suppressed_at: Utc::now(),
        },
    );
    save_state(store)?;
    Ok(())
}

/// Restores one app's original startup hooks, and optionally relaunches its executable.
pub fn restore_app(app_id: &str, store: &mut StateStore, relaunch: bool) -> Result<()> {
    if let Some(record) = store.suppressed.remove(app_id) {
        for backup in &record.hooks {
            let _ = restore_hook(backup);
        }
        if relaunch {
            if let Some(path) = record.relaunch_path.as_deref() {
                if is_safe_relaunch_path(path) {
                    let _ = Command::new(path).spawn();
                }
            }
        }
        save_state(store)?;
    }
    Ok(())
}

/// One-click Restore All: reverts every suppressed app back to its original Windows configuration.
pub fn restore_all(store: &mut StateStore, relaunch: bool) -> Result<usize> {
    let ids: Vec<String> = store.suppressed.keys().cloned().collect();
    let count = ids.len();
    for id in ids {
        restore_app(&id, store, relaunch)?;
    }
    Ok(count)
}
