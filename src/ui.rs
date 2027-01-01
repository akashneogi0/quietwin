use crate::models::{BackgroundApp, SafetyTier, StateStore};
use crate::scanner::scan_background_apps;
use crate::snapshot::{load_state, restore_all, restore_app, save_state, suppress_app};
use chrono::Local;
use eframe::egui;

pub struct QuietWinApp {
    apps: Vec<BackgroundApp>,
    store: StateStore,
    search: String,
    relaunch_on_restore: bool,
    last_scan_time: String,
    status_line: String,
}

impl QuietWinApp {
    pub fn new() -> Self {
        let store = load_state().unwrap_or_default();
        let apps = scan_background_apps();
        let total_pids: usize = apps.iter().map(|a| a.processes.len()).sum();
        let now = Local::now().format("%H:%M:%S").to_string();
        Self {
            status_line: format!("Scanned {} apps ({total_pids} PIDs) at {now}. Core Windows processes are locked.", apps.len()),
            last_scan_time: now,
            apps,
            store,
            search: String::new(),
            relaunch_on_restore: false,
        }
    }

    fn scan_apps(&mut self) {
        self.apps = scan_background_apps();
        let total_pids: usize = self.apps.iter().map(|a| a.processes.len()).sum();
        let total_ram_mb: u64 = self.apps.iter().map(|a| a.total_ram_mb()).sum();
        self.last_scan_time = Local::now().format("%H:%M:%S").to_string();
        self.status_line = format!(
            "Scan complete at {} — {} apps, {} PIDs, {} MB in memory.",
            self.last_scan_time,
            self.apps.len(),
            total_pids,
            total_ram_mb
        );
    }

    fn toggle_theme(&mut self, ctx: &egui::Context) {
        self.store.dark_mode = !self.store.dark_mode;
        ctx.set_visuals(if self.store.dark_mode {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        });
        let _ = save_state(&mut self.store);
    }
}

impl eframe::App for QuietWinApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Keep active visuals synced with saved Light / Dark mode preference
        ctx.set_visuals(if self.store.dark_mode {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        });

        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("QuietWin");
                ui.separator();
                if ui.button("Scan Running Apps").clicked() {
                    self.scan_apps();
                }
                if ui.button("Shutdown All Safe").clicked() {
                    let targets = self.apps.clone();
                    let mut count = 0;
                    for app in targets {
                        if app.safety == SafetyTier::Safe && !self.store.pinned_app_ids.contains(&app.id) {
                            if suppress_app(&app, &mut self.store).is_ok() {
                                count += 1;
                            }
                        }
                    }
                    self.scan_apps();
                    self.status_line = format!("Suppressed {count} background apps.");
                }
                if ui.button("Restore All").clicked() {
                    if let Ok(restored) = restore_all(&mut self.store, self.relaunch_on_restore) {
                        self.scan_apps();
                        self.status_line = format!("Restored {restored} apps to original state.");
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let theme_label = if self.store.dark_mode { "Light Mode" } else { "Dark Mode" };
                    if ui.button(theme_label).clicked() {
                        self.toggle_theme(ctx);
                    }
                });
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Search:");
                ui.text_edit_singleline(&mut self.search);
                ui.checkbox(&mut self.relaunch_on_restore, "Relaunch app on restore");
                ui.separator();
                ui.label(format!("Last scan: {}", self.last_scan_time));
            });
            ui.separator();

            let query = self.search.to_ascii_lowercase();
            let snapshot_apps = self.apps.clone();

            egui::ScrollArea::vertical().show(ui, |ui| {
                for app in snapshot_apps {
                    if !query.is_empty() && !app.display_name.to_ascii_lowercase().contains(&query) {
                        continue;
                    }
                    let is_suppressed = self.store.suppressed.contains_key(&app.id);
                    let is_pinned = self.store.pinned_app_ids.contains(&app.id);

                    ui.horizontal(|ui| {
                        ui.strong(&app.display_name);
                        ui.label(format!("{} MB · {} PIDs", app.total_ram_mb(), app.processes.len()));
                        if app.safety == SafetyTier::Protected {
                            ui.label("Protected");
                        } else if is_suppressed {
                            if ui.button("Restore").clicked() {
                                let _ = restore_app(&app.id, &mut self.store, self.relaunch_on_restore);
                                self.scan_apps();
                            }
                        } else {
                            let pin_label = if is_pinned { "Unpin" } else { "Pin" };
                            if ui.button(pin_label).clicked() {
                                if is_pinned {
                                    self.store.pinned_app_ids.retain(|id| id != &app.id);
                                } else {
                                    self.store.pinned_app_ids.push(app.id.clone());
                                }
                                let _ = save_state(&mut self.store);
                            }
                            if ui.button("Kill & Disable").clicked() {
                                let _ = suppress_app(&app, &mut self.store);
                                self.scan_apps();
                            }
                        }
                    });
                    ui.separator();
                }
            });

            // Also list suppressed apps that are no longer actively running
            let suppressed_only: Vec<_> = self
                .store
                .suppressed
                .values()
                .filter(|r| !self.apps.iter().any(|a| a.id == r.app_id))
                .cloned()
                .collect();

            if !suppressed_only.is_empty() {
                ui.add_space(12.0);
                ui.heading("Disabled Apps");
                for rec in suppressed_only {
                    ui.horizontal(|ui| {
                        ui.label(&rec.display_name);
                        if ui.button("Restore").clicked() {
                            let _ = restore_app(&rec.app_id, &mut self.store, self.relaunch_on_restore);
                            self.scan_apps();
                        }
                    });
                }
            }
        });

        egui::TopBottomPanel::bottom("footer").show(ctx, |ui| {
            ui.label(&self.status_line);
        });
    }
}
