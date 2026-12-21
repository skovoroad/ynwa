use std::path::PathBuf;

use async_trait::async_trait;
use ynwa_repository::FsTeamStorage;

/// A team as presented to the client shell, without exposing filesystem paths.
#[derive(Debug, PartialEq)]
pub struct TeamSummary {
    pub team_id: String,
    pub display_name: String,
}

#[derive(Debug)]
pub enum ServiceError {
    Storage(String),
    NotImplemented(String),
}

#[async_trait]
pub trait TeamService: Send + Sync {
    async fn list_teams(&self) -> Result<Vec<TeamSummary>, ServiceError>;
}

pub struct FsTeamService {
    storage: FsTeamStorage,
}

impl FsTeamService {
    pub fn new(teams_dir: impl Into<PathBuf>) -> Self {
        Self {
            storage: FsTeamStorage::new(teams_dir),
        }
    }
}

#[async_trait]
impl TeamService for FsTeamService {
    async fn list_teams(&self) -> Result<Vec<TeamSummary>, ServiceError> {
        let entries = self.storage.list_teams().map_err(ServiceError::Storage)?;
        Ok(entries
            .into_iter()
            .map(|entry| TeamSummary {
                team_id: entry.id,
                display_name: entry.display_name,
            })
            .collect())
    }
}

pub struct SimulationRequest {
    pub team_a_id: String,
    pub team_b_id: String,
    pub duration_seconds: f32,
    pub timestep: f32,
    pub seed: Option<u64>,
    pub temperature: f32,
}

/// Minimal placeholder for the match replay payload added in the match playback stage.
#[derive(Debug)]
pub struct SimulationReplay;

#[async_trait]
pub trait SimulationService: Send + Sync {
    async fn run_match(&self, request: SimulationRequest)
        -> Result<SimulationReplay, ServiceError>;
}

pub struct UnimplementedSimulationService;

#[async_trait]
impl SimulationService for UnimplementedSimulationService {
    async fn run_match(
        &self,
        _request: SimulationRequest,
    ) -> Result<SimulationReplay, ServiceError> {
        Err(ServiceError::NotImplemented(
            "simulation execution is not implemented in the shell stage".to_string(),
        ))
    }
}

#[cfg(test)]
#[path = "fs_team_service_tests.rs"]
mod fs_team_service_tests;

#[cfg(test)]
#[path = "simulation_service_tests.rs"]
mod simulation_service_tests;
