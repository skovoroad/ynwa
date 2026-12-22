use std::path::PathBuf;

use async_trait::async_trait;
use ynwa_core::rng::{DefaultRngManager, RngConfig, RngManager};
use ynwa_football::FootballWorldBuilder;
use ynwa_recording::ReplaySampler;
use ynwa_replay_format::MatchReplay;
use ynwa_repository::{analysis_config, FsCompiledTeamRepository, FsTeamStorage};

/// A team as presented to the client shell, without exposing filesystem paths.
#[derive(Debug, PartialEq)]
pub struct TeamSummary {
    pub team_id: String,
    pub display_name: String,
}

#[derive(Debug)]
pub enum ServiceError {
    Storage(String),
    Simulation(String),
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
}

#[async_trait]
pub trait SimulationService: Send + Sync {
    async fn run_match(&self, request: SimulationRequest) -> Result<MatchReplay, ServiceError>;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LocalSimulationConfig {
    pub duration_seconds: f32,
    pub timestep: f32,
    pub temperature: f32,
    pub seed: Option<u64>,
    pub sample_rate_hz: u16,
}

impl Default for LocalSimulationConfig {
    fn default() -> Self {
        Self {
            duration_seconds: 120.0,
            timestep: 1.0 / 60.0,
            temperature: 0.7,
            seed: None,
            sample_rate_hz: 20,
        }
    }
}

impl LocalSimulationConfig {
    fn validate(&self) -> Result<(), ServiceError> {
        if self.sample_rate_hz == 0 {
            return Err(ServiceError::Simulation(
                "sample_rate_hz must be greater than 0".to_string(),
            ));
        }
        if !self.temperature.is_finite() || !(0.0..=1.0).contains(&self.temperature) {
            return Err(ServiceError::Simulation(format!(
                "temperature must be within [0.0, 1.0], got {}",
                self.temperature
            )));
        }
        if !self.timestep.is_finite() || self.timestep <= 0.0 {
            return Err(ServiceError::Simulation(format!(
                "timestep must be a positive finite number, got {}",
                self.timestep
            )));
        }
        if !self.duration_seconds.is_finite() || self.duration_seconds < 0.0 {
            return Err(ServiceError::Simulation(format!(
                "duration_seconds must be a non-negative finite number, got {}",
                self.duration_seconds
            )));
        }
        Ok(())
    }
}

pub struct LocalSimulationService {
    teams_dir: PathBuf,
    preambles_dir: PathBuf,
    config: LocalSimulationConfig,
}

impl LocalSimulationService {
    pub fn new(teams_dir: impl Into<PathBuf>, preambles_dir: impl Into<PathBuf>) -> Self {
        Self::with_config(teams_dir, preambles_dir, LocalSimulationConfig::default())
    }

    pub fn with_config(
        teams_dir: impl Into<PathBuf>,
        preambles_dir: impl Into<PathBuf>,
        config: LocalSimulationConfig,
    ) -> Self {
        Self {
            teams_dir: teams_dir.into(),
            preambles_dir: preambles_dir.into(),
            config,
        }
    }
}

#[async_trait]
impl SimulationService for LocalSimulationService {
    async fn run_match(&self, request: SimulationRequest) -> Result<MatchReplay, ServiceError> {
        self.config.validate()?;
        let teams_dir = self.teams_dir.clone();
        let preambles_dir = self.preambles_dir.clone();
        let config = self.config;
        tokio::task::spawn_blocking(move || {
            run_local_simulation(teams_dir, preambles_dir, config, request)
        })
        .await
        .map_err(|error| ServiceError::Simulation(format!("simulation task failed: {error}")))?
    }
}

fn run_local_simulation(
    teams_dir: PathBuf,
    preambles_dir: PathBuf,
    config: LocalSimulationConfig,
    request: SimulationRequest,
) -> Result<MatchReplay, ServiceError> {
    let repository = FsCompiledTeamRepository::new(
        FsTeamStorage::new(teams_dir),
        analysis_config(ynwa_football::DEFAULT_GRID_DIMENSIONS),
    );
    let rng: Box<dyn RngManager> = Box::new(DefaultRngManager::new(RngConfig::new(
        config.temperature,
        config.seed,
    )));
    let mut world = FootballWorldBuilder::new(&repository, &preambles_dir)
        .with_teams(&request.team_a_id, &request.team_b_id)
        .with_rng(rng)
        .build()
        .map_err(ServiceError::Simulation)?;

    let mut sampler = ReplaySampler::new(world.game(), config.sample_rate_hz);
    while world.game().state().elapsed_time < config.duration_seconds {
        world.step(config.timestep);
        sampler.sample(world.game());
    }
    Ok(sampler.finish(world.game()))
}

#[cfg(test)]
#[path = "fs_team_service_tests.rs"]
mod fs_team_service_tests;

#[cfg(test)]
#[path = "simulation_service_tests.rs"]
mod simulation_service_tests;
