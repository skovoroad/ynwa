pub mod commands;
pub mod config;
pub mod dto;

use std::sync::Arc;

use tauri::Manager;
use ynwa_app_service::{FsTaskTemplateService, FsTeamService, LocalSimulationService};

use config::{resolve_app_paths, AppState};

#[cfg(test)]
#[path = "config_tests.rs"]
mod config_tests;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // Temporary filesystem path wiring until teams and scripts move to the database.
            let teams_env = std::env::var("YNWA_TEAMS_DIR").ok();
            let templates_env = std::env::var("YNWA_TEMPLATES_DIR").ok();
            let paths = resolve_app_paths(teams_env.as_deref(), templates_env.as_deref(), None);
            let team_service = Arc::new(FsTeamService::new(paths.teams_dir.clone()));
            let template_service =
                Arc::new(FsTaskTemplateService::new(paths.templates_dir.clone()));
            let simulation_service = Arc::new(LocalSimulationService::new(
                paths.teams_dir,
                paths.templates_dir,
                paths.preambles_dir,
            ));
            app.manage(AppState {
                team_service,
                template_service,
                simulation_service,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_teams,
            commands::run_match,
            commands::get_team,
            commands::save_team,
            commands::get_skill_budget_rules,
            commands::list_templates,
            commands::check_template,
            commands::save_template,
            commands::check_task_code
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
