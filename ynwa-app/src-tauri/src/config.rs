use std::path::PathBuf;
use std::sync::Arc;

use ynwa_app_service::{SimulationService, TeamService};

pub struct AppState {
    pub team_service: Arc<dyn TeamService>,
    pub simulation_service: Arc<dyn SimulationService>,
}

pub fn resolve_teams_dir(env_value: Option<&str>) -> PathBuf {
    match env_value {
        Some(value) if !value.trim().is_empty() => PathBuf::from(value),
        _ => PathBuf::from("./teams"),
    }
}
