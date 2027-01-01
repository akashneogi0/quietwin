use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum SafetyTier {
    Safe,
    Caution,
    Protected,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum HookKind {
    RegistryRunHkcu,
    RegistryRunHklm,
    WindowsService,
    ScheduledTask,
    StartupFolderShortcut,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessEntry {
    pub pid: u32,
    pub name: String,
    pub exe_path: String,
    pub ram_mb: u64,
    pub cpu_pct: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistenceHook {
    pub id: String,
    pub kind: HookKind,
    pub target: String,
    pub original_value: String,
    pub requires_admin: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackgroundApp {
    pub id: String,
    pub display_name: String,
    pub safety: SafetyTier,
    pub relaunch_path: Option<String>,
    pub processes: Vec<ProcessEntry>,
    pub hooks: Vec<PersistenceHook>,
}

impl BackgroundApp {
    pub fn total_ram_mb(&self) -> u64 {
        self.processes.iter().map(|p| p.ram_mb).sum()
    }

    pub fn total_cpu_pct(&self) -> f32 {
        self.processes.iter().map(|p| p.cpu_pct).sum()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuppressedHookBackup {
    pub hook: PersistenceHook,
    /// Original startup binary bytes (for StartupApproved) or service start type string
    pub backup_data: String,
    pub disabled_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuppressedAppRecord {
    pub app_id: String,
    pub display_name: String,
    pub relaunch_path: Option<String>,
    pub hooks: Vec<SuppressedHookBackup>,
    pub suppressed_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StateStore {
    pub pinned_app_ids: Vec<String>,
    pub suppressed: HashMap<String, SuppressedAppRecord>,
    #[serde(default)]
    pub dark_mode: bool,
    pub last_updated: Option<DateTime<Utc>>,
}
