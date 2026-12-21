pub mod commands;
pub mod config;
pub mod dto;

use std::sync::Arc;

use tauri::Manager;
use ynwa_app_service::{FsTeamService, UnimplementedSimulationService};

use config::{resolve_teams_dir, AppState};

#[cfg(test)]
#[path = "config_tests.rs"]
mod config_tests;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let env_value = std::env::var("YNWA_TEAMS_DIR").ok();
            let teams_dir = resolve_teams_dir(env_value.as_deref());
            let team_service = Arc::new(FsTeamService::new(teams_dir));
            let simulation_service = Arc::new(UnimplementedSimulationService);
            app.manage(AppState {
                team_service,
                simulation_service,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![commands::list_teams])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
