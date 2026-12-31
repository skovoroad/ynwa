use std::path::PathBuf;

use async_trait::async_trait;
use ynwa_core::rng::{DefaultRngManager, RngConfig, RngManager};
use ynwa_football::FootballWorldBuilder;
use ynwa_fs_compiler::diagnostics::{Diagnostic, Severity};
use ynwa_recording::{ReplayJournalRecorder, ReplaySampler};
use ynwa_replay_format::MatchReplay;
use ynwa_repository::{
    analysis_config, FsCompiledTeamRepository, FsTeamStorage, TaskTemplateStorage,
};

use crate::contracts::{
    CheckTaskCodeRequest, CheckTaskCodeResult, CodeDiagnostic, DiagnosticSeverity, ServiceError,
    SimulationRequest, SimulationService,
};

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
            duration_seconds: 240.0,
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
    templates_dir: PathBuf,
    preambles_dir: PathBuf,
    config: LocalSimulationConfig,
}

impl LocalSimulationService {
    pub fn new(
        teams_dir: impl Into<PathBuf>,
        templates_dir: impl Into<PathBuf>,
        preambles_dir: impl Into<PathBuf>,
    ) -> Self {
        Self::with_config(
            teams_dir,
            templates_dir,
            preambles_dir,
            LocalSimulationConfig::default(),
        )
    }

    pub fn with_config(
        teams_dir: impl Into<PathBuf>,
        templates_dir: impl Into<PathBuf>,
        preambles_dir: impl Into<PathBuf>,
        config: LocalSimulationConfig,
    ) -> Self {
        Self {
            teams_dir: teams_dir.into(),
            templates_dir: templates_dir.into(),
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
        let templates_dir = self.templates_dir.clone();
        let preambles_dir = self.preambles_dir.clone();
        let config = self.config;
        tokio::task::spawn_blocking(move || {
            run_local_simulation(teams_dir, templates_dir, preambles_dir, config, request)
        })
        .await
        .map_err(|error| ServiceError::Simulation(format!("simulation task failed: {error}")))?
    }

    async fn check_task_code(
        &self,
        request: CheckTaskCodeRequest,
    ) -> Result<CheckTaskCodeResult, ServiceError> {
        if let Some(player_number) = request.player_number {
            if !(1..=11).contains(&player_number) {
                return Err(ServiceError::InvalidInput(format!(
                    "player_number {player_number} must be in 1..=11"
                )));
            }
        }
        tokio::task::spawn_blocking(move || check_inline_code(request))
            .await
            .map_err(|error| ServiceError::Simulation(format!("check task failed: {error}")))?
    }
}

fn check_inline_code(request: CheckTaskCodeRequest) -> Result<CheckTaskCodeResult, ServiceError> {
    let config = analysis_config(ynwa_football::DEFAULT_GRID_DIMENSIONS);
    match ynwa_tasks::validate_inline_code(&request.code, &config, request.player_number) {
        Ok(warnings) => Ok(CheckTaskCodeResult {
            errors: vec![],
            warnings: warnings.iter().map(code_diagnostic).collect(),
        }),
        Err(errors) => Ok(CheckTaskCodeResult {
            errors: errors.iter().map(code_diagnostic).collect(),
            warnings: vec![],
        }),
    }
}

fn code_diagnostic(diagnostic: &Diagnostic) -> CodeDiagnostic {
    CodeDiagnostic {
        severity: match diagnostic.severity {
            Severity::Error => DiagnosticSeverity::Error,
            Severity::Warning => DiagnosticSeverity::Warning,
        },
        line: diagnostic.span.start.line,
        col: diagnostic.span.start.col,
        message: diagnostic.to_string(),
    }
}

fn run_local_simulation(
    teams_dir: PathBuf,
    templates_dir: PathBuf,
    preambles_dir: PathBuf,
    config: LocalSimulationConfig,
    request: SimulationRequest,
) -> Result<MatchReplay, ServiceError> {
    let repository = FsCompiledTeamRepository::new(
        FsTeamStorage::new(teams_dir),
        TaskTemplateStorage::new(templates_dir),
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

    let mut journal = ReplayJournalRecorder::new();
    world.game_mut().set_journal_sink(journal.sink());

    let mut sampler = ReplaySampler::new(world.game(), config.sample_rate_hz);
    while world.game().state().elapsed_time < config.duration_seconds {
        world.step(config.timestep);
        sampler.sample(world.game());
        journal.drain_into(world.game(), &mut sampler);
    }
    Ok(sampler.finish(world.game()))
}

#[cfg(test)]
#[path = "simulation_service_tests.rs"]
mod simulation_service_tests;
