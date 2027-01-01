mod guardrails;
mod killer;
mod models;
mod persistence;
mod scanner;
mod snapshot;
mod ui;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "quietwin", about = "Stop, persistently disable, and restore Windows background apps")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// List running background apps grouped by identity
    List,
    /// Force kill and disable persistence hooks for a single app ID
    Kill { id: String },
    /// Shutdown all safe non-pinned background apps
    KillAll,
    /// Restore a previously disabled app ID
    Restore {
        id: String,
        #[arg(long)]
        relaunch: bool,
    },
    /// Restore all disabled apps to their original state
    RestoreAll {
        #[arg(long)]
        relaunch: bool,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let mut store = snapshot::load_state()?;

    match cli.command {
        Some(Commands::List) => {
            for app in scanner::scan_background_apps() {
                println!(
                    "{:<24} {:>6} MB   {:>2} PIDs   {:?}",
                    app.id,
                    app.total_ram_mb(),
                    app.processes.len(),
                    app.safety
                );
            }
        }
        Some(Commands::Kill { id }) => {
            let apps = scanner::scan_background_apps();
            if let Some(target) = apps.iter().find(|a| a.id == id) {
                snapshot::suppress_app(target, &mut store)?;
                println!("Suppressed {}", target.display_name);
            } else {
                eprintln!("App group '{id}' not found.");
            }
        }
        Some(Commands::KillAll) => {
            for app in scanner::scan_background_apps() {
                if app.safety == models::SafetyTier::Safe {
                    let _ = snapshot::suppress_app(&app, &mut store);
                }
            }
            println!("All safe background apps suppressed.");
        }
        Some(Commands::Restore { id, relaunch }) => {
            snapshot::restore_app(&id, &mut store, relaunch)?;
            println!("Restored {id}");
        }
        Some(Commands::RestoreAll { relaunch }) => {
            let n = snapshot::restore_all(&mut store, relaunch)?;
            println!("Restored {n} apps.");
        }
        None => {
            let native_options = eframe::NativeOptions::default();
            eframe::run_native(
                "QuietWin",
                native_options,
                Box::new(|_cc| Ok(Box::new(ui::QuietWinApp::new()))),
            )
            .map_err(|e| anyhow::anyhow!("GUI error: {e}"))?;
        }
    }

    Ok(())
}
