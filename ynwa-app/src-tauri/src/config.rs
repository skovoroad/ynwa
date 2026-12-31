use std::path::{Path, PathBuf};
use std::sync::Arc;

use ynwa_app_service::{SimulationService, TaskTemplateService, TeamService};

pub struct AppState {
    pub team_service: Arc<dyn TeamService>,
    pub template_service: Arc<dyn TaskTemplateService>,
    pub simulation_service: Arc<dyn SimulationService>,
}

/// Filesystem locations for local teams, task templates, and Lua preambles.
///
/// Temporary: local file storage is a staging measure until teams and scripts
/// move to the database.
#[derive(Debug, PartialEq, Eq)]
pub struct AppPaths {
    pub teams_dir: PathBuf,
    pub templates_dir: PathBuf,
    pub preambles_dir: PathBuf,
}

fn resolve_override_or_repo(env_value: Option<&str>, repo_relative: &str) -> PathBuf {
    match env_value {
        Some(value) if !value.trim().is_empty() => PathBuf::from(value),
        // Temporary local-storage path so `npm run tauri dev` works without env vars.
        _ => Path::new(env!("CARGO_MANIFEST_DIR")).join(repo_relative),
    }
}

pub fn resolve_teams_dir(env_value: Option<&str>) -> PathBuf {
    resolve_override_or_repo(env_value, "../../teams")
}

pub fn resolve_templates_dir(env_value: Option<&str>) -> PathBuf {
    resolve_override_or_repo(env_value, "../../templates")
}

pub fn resolve_preambles_dir(env_value: Option<&str>) -> PathBuf {
    resolve_override_or_repo(env_value, "../../ynwa-scripts/preambles")
}

pub fn resolve_app_paths(
    teams_env: Option<&str>,
    templates_env: Option<&str>,
    preambles_env: Option<&str>,
) -> AppPaths {
    AppPaths {
        teams_dir: resolve_teams_dir(teams_env),
        templates_dir: resolve_templates_dir(templates_env),
        preambles_dir: resolve_preambles_dir(preambles_env),
    }
}
