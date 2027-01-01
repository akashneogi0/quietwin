use crate::guardrails::is_protected_process;
use crate::models::{BackgroundApp, HookKind, PersistenceHook, ProcessEntry, SafetyTier};
use std::collections::BTreeMap;
use sysinfo::{ProcessesToUpdate, System};

pub fn scan_background_apps() -> Vec<BackgroundApp> {
    let mut system = System::new();
    system.refresh_processes(ProcessesToUpdate::All, true);

    let mut groups: BTreeMap<String, BackgroundApp> = BTreeMap::new();

    for (pid, proc_info) in system.processes() {
        let raw_name = proc_info.name().to_string_lossy().to_string();
        let exe_path = proc_info
            .exe()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();

        let protected = is_protected_process(&raw_name, &exe_path);
        let group_key = derive_app_group(&raw_name, &exe_path);
        let display_name = prettify_group_name(&group_key);

        let entry = ProcessEntry {
            pid: pid.as_u32(),
            name: raw_name.clone(),
            exe_path: exe_path.clone(),
            ram_mb: proc_info.memory() / (1024 * 1024),
            cpu_pct: proc_info.cpu_usage(),
        };

        let app = groups.entry(group_key.clone()).or_insert_with(|| BackgroundApp {
            id: group_key.clone(),
            display_name,
            safety: if protected {
                SafetyTier::Protected
            } else {
                SafetyTier::Safe
            },
            relaunch_path: if protected || exe_path.is_empty() {
                None
            } else {
                Some(exe_path.clone())
            },
            processes: Vec::new(),
            hooks: Vec::new(),
        });

        if protected {
            app.safety = SafetyTier::Protected;
        }
        app.processes.push(entry);
    }

    // Attach discovered HKCU Run keys to matching app groups
    #[cfg(windows)]
    attach_hkcu_run_hooks(&mut groups);

    let mut result: Vec<BackgroundApp> = groups.into_values().collect();
    result.sort_by(|a, b| {
        b.total_ram_mb()
            .cmp(&a.total_ram_mb())
            .then_with(|| a.display_name.cmp(&b.display_name))
    });
    result
}

fn derive_app_group(name: &str, exe_path: &str) -> String {
    let lower_path = exe_path.to_ascii_lowercase();
    let known = [
        ("msedge", "microsoft-edge"),
        ("chrome", "google-chrome"),
        ("steam", "steam"),
        ("epicgameslauncher", "epic-games"),
        ("epicwebhelper", "epic-games"),
        ("discord", "discord"),
        ("adobe", "adobe-creative-cloud"),
        ("ccxprocess", "adobe-creative-cloud"),
        ("coresync", "adobe-creative-cloud"),
        ("spotify", "spotify"),
        ("onedrive", "onedrive"),
        ("lghub", "logitech-ghub"),
        ("razer", "razer-synapse"),
        ("slack", "slack"),
        ("battle.net", "battlenet"),
        ("ms-teams", "microsoft-teams"),
        ("nvidia", "nvidia-overlay"),
    ];

    let lower_name = name.to_ascii_lowercase();
    for (needle, id) in known {
        if lower_name.contains(needle) || lower_path.contains(needle) {
            return id.to_string();
        }
    }

    lower_name.trim_end_matches(".exe").to_string()
}

fn prettify_group_name(id: &str) -> String {
    id.split('-')
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(windows)]
fn attach_hkcu_run_hooks(groups: &mut BTreeMap<String, BackgroundApp>) {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    if let Ok(run_key) = hkcu.open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Run") {
        for item in run_key.enum_values().flatten() {
            let (value_name, value_data) = item;
            let cmd = value_data.to_string();
            let group_key = derive_app_group(&value_name, &cmd);
            if let Some(app) = groups.get_mut(&group_key) {
                if app.safety != SafetyTier::Protected {
                    app.hooks.push(PersistenceHook {
                        id: format!("hkcu-run:{value_name}"),
                        kind: HookKind::RegistryRunHkcu,
                        target: value_name,
                        original_value: cmd,
                        requires_admin: false,
                    });
                }
            }
        }
    }
}
