use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use async_trait::async_trait;
use ynwa_core::repository::{PlayerStatic, PlayerTactical};
use ynwa_core::rng::{DefaultRngManager, RngConfig, RngManager};
use ynwa_core::skill_budget::{skill_cost_table, validate_team_budget};
use ynwa_football::FootballWorldBuilder;
use ynwa_fs_compiler::codegen::HandlerKind;
use ynwa_fs_compiler::diagnostics::Severity;
use ynwa_fs_compiler::team::{
    assemble_team, PlayerSource, TeamDiagnostic, TeamDiagnosticLocation, TeamSource,
};
use ynwa_recording::ReplaySampler;
use ynwa_replay_format::MatchReplay;
use ynwa_repository::{
    analysis_config, FsCompiledTeamRepository, FsPlayerData, FsPlayerStaticUpdate, FsTeamData,
    FsTeamStorage,
};

pub use ynwa_core::SkillCostEntry;

/// A team as presented to the client shell, without exposing filesystem paths.
#[derive(Debug, PartialEq)]
pub struct TeamSummary {
    pub team_id: String,
    pub display_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerStaticAttributes {
    pub reaction_rate: u32,
    pub speed_rate: u32,
    pub tackle_rate: u32,
    pub shot_power: u32,
    pub shot_accuracy: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandlerId {
    IHaveBall,
    BallIsFree,
    TeamHasBall,
    OpponentHasBall,
    IHaveSetPiece,
    TeamHasSetPiece,
    OpponentHasSetPiece,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerHandlers {
    pub i_have_ball: String,
    pub ball_is_free: String,
    pub team_has_ball: String,
    pub opponent_has_ball: String,
    pub i_have_set_piece: String,
    pub team_has_set_piece: String,
    pub opponent_has_set_piece: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamPlayer {
    pub number: u32,
    pub name: String,
    pub static_attributes: PlayerStaticAttributes,
    pub play_positions: HashMap<String, String>,
    pub set_piece_positions: HashMap<String, String>,
    pub handlers: PlayerHandlers,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamDetails {
    pub team_id: String,
    pub display_name: String,
    pub skill_budget: Option<u32>,
    pub preamble: String,
    pub players: Vec<TeamPlayer>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerSkillsUpdate {
    pub number: u32,
    pub static_attributes: PlayerStaticAttributes,
}

pub const ALLOWED_SKILL_BUDGETS: &[Option<u32>] =
    &[Some(300), Some(500), Some(750), Some(1000), None];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillBudgetRules {
    pub preset_budgets: Vec<Option<u32>>,
    pub cost_table: Vec<ynwa_core::SkillCostEntry>,
}

#[derive(Debug)]
pub enum ServiceError {
    InvalidInput(String),
    Storage(String),
    Simulation(String),
    NotImplemented(String),
}

#[async_trait]
pub trait TeamService: Send + Sync {
    async fn list_teams(&self) -> Result<Vec<TeamSummary>, ServiceError>;
    async fn get_team(&self, team_id: &str) -> Result<TeamDetails, ServiceError>;
    async fn save_team(&self, team_id: &str, team: TeamDetails) -> Result<(), ServiceError>;
    async fn get_skill_budget_rules(&self) -> Result<SkillBudgetRules, ServiceError>;
    async fn save_team_skills(
        &self,
        team_id: &str,
        players: Vec<PlayerSkillsUpdate>,
    ) -> Result<(), ServiceError>;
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

    async fn get_team(&self, team_id: &str) -> Result<TeamDetails, ServiceError> {
        ynwa_repository::validate_team_id(team_id).map_err(ServiceError::InvalidInput)?;
        let data = self
            .storage
            .load_team(team_id)
            .map_err(ServiceError::Storage)?;
        Ok(team_details_from_fs(team_id, data))
    }

    async fn save_team(&self, team_id: &str, team: TeamDetails) -> Result<(), ServiceError> {
        ynwa_repository::validate_team_id(team_id).map_err(ServiceError::InvalidInput)?;
        validate_team_for_save(&team)?;
        let existing = self
            .storage
            .load_team(team_id)
            .map_err(ServiceError::Storage)?;
        if team.skill_budget != existing.skill_budget {
            return Err(ServiceError::InvalidInput(format!(
                "skill_budget is immutable: stored {:?}, attempted {:?}",
                existing.skill_budget, team.skill_budget
            )));
        }
        validate_team_skills(&team.players, existing.skill_budget)?;
        self.storage
            .save_team(team_id, &fs_team_data_from_details(team))
            .map_err(ServiceError::Storage)
    }

    async fn get_skill_budget_rules(&self) -> Result<SkillBudgetRules, ServiceError> {
        Ok(SkillBudgetRules {
            preset_budgets: ALLOWED_SKILL_BUDGETS.to_vec(),
            cost_table: skill_cost_table().to_vec(),
        })
    }

    async fn save_team_skills(
        &self,
        team_id: &str,
        players: Vec<PlayerSkillsUpdate>,
    ) -> Result<(), ServiceError> {
        ynwa_repository::validate_team_id(team_id).map_err(ServiceError::InvalidInput)?;
        let numbers: Vec<u32> = players.iter().map(|player| player.number).collect();
        validate_roster_numbers(&numbers)?;
        let existing = self
            .storage
            .load_team(team_id)
            .map_err(ServiceError::Storage)?;

        let statics: Vec<PlayerStatic> = players
            .iter()
            .map(|player| PlayerStatic {
                name: String::new(),
                reaction_rate: player.static_attributes.reaction_rate,
                speed_rate: player.static_attributes.speed_rate,
                tackle_rate: player.static_attributes.tackle_rate,
                shot_power: player.static_attributes.shot_power,
                shot_accuracy: player.static_attributes.shot_accuracy,
            })
            .collect();
        validate_team_budget(&statics, existing.skill_budget)
            .map_err(|error| ServiceError::InvalidInput(error.to_string()))?;

        let updates: Vec<FsPlayerStaticUpdate> = players
            .into_iter()
            .map(|player| FsPlayerStaticUpdate {
                number: player.number,
                reaction_rate: player.static_attributes.reaction_rate,
                speed_rate: player.static_attributes.speed_rate,
                tackle_rate: player.static_attributes.tackle_rate,
                shot_power: player.static_attributes.shot_power,
                shot_accuracy: player.static_attributes.shot_accuracy,
            })
            .collect();
        self.storage
            .save_team_skills(team_id, &updates)
            .map_err(ServiceError::Storage)
    }
}

fn validate_team_skills(
    players: &[TeamPlayer],
    skill_budget: Option<u32>,
) -> Result<(), ServiceError> {
    let statics: Vec<PlayerStatic> = players
        .iter()
        .map(|player| PlayerStatic {
            name: player.name.clone(),
            reaction_rate: player.static_attributes.reaction_rate,
            speed_rate: player.static_attributes.speed_rate,
            tackle_rate: player.static_attributes.tackle_rate,
            shot_power: player.static_attributes.shot_power,
            shot_accuracy: player.static_attributes.shot_accuracy,
        })
        .collect();
    validate_team_budget(&statics, skill_budget)
        .map(|_| ())
        .map_err(|error| ServiceError::InvalidInput(error.to_string()))
}

fn validate_roster_numbers(numbers: &[u32]) -> Result<(), ServiceError> {
    if numbers.len() != 11 {
        return Err(ServiceError::InvalidInput(format!(
            "team must have exactly 11 players, found {}",
            numbers.len()
        )));
    }
    let mut seen_numbers = HashSet::new();
    for &number in numbers {
        if !(1..=11).contains(&number) {
            return Err(ServiceError::InvalidInput(format!(
                "player {number}: tactical number must be in 1..=11"
            )));
        }
        if !seen_numbers.insert(number) {
            return Err(ServiceError::InvalidInput(format!(
                "duplicate player number {number}"
            )));
        }
    }
    Ok(())
}

fn validate_team_for_save(team: &TeamDetails) -> Result<(), ServiceError> {
    let numbers: Vec<u32> = team.players.iter().map(|player| player.number).collect();
    validate_roster_numbers(&numbers)?;
    for player in &team.players {
        let attrs = &player.static_attributes;
        for (label, rate) in [
            ("reaction_rate", attrs.reaction_rate),
            ("speed_rate", attrs.speed_rate),
            ("tackle_rate", attrs.tackle_rate),
            ("shot_power", attrs.shot_power),
            ("shot_accuracy", attrs.shot_accuracy),
        ] {
            if !(10..=100).contains(&rate) {
                return Err(ServiceError::InvalidInput(format!(
                    "player {}: {label} must be in 10..=100, found {rate}",
                    player.number
                )));
            }
        }
    }
    Ok(())
}

fn player_handlers_from_source(source: &PlayerSource) -> PlayerHandlers {
    PlayerHandlers {
        i_have_ball: source.handler(HandlerKind::IHaveBall).to_string(),
        ball_is_free: source.handler(HandlerKind::BallIsFree).to_string(),
        team_has_ball: source.handler(HandlerKind::TeamHasBall).to_string(),
        opponent_has_ball: source.handler(HandlerKind::OpponentHasBall).to_string(),
        i_have_set_piece: source.handler(HandlerKind::IHaveSetPiece).to_string(),
        team_has_set_piece: source.handler(HandlerKind::TeamHasSetPiece).to_string(),
        opponent_has_set_piece: source.handler(HandlerKind::OpponentHasSetPiece).to_string(),
    }
}

fn player_source_from_handlers(number: u32, handlers: &PlayerHandlers) -> PlayerSource {
    PlayerSource::new(number, |kind| match kind {
        HandlerKind::IHaveBall => handlers.i_have_ball.clone(),
        HandlerKind::BallIsFree => handlers.ball_is_free.clone(),
        HandlerKind::TeamHasBall => handlers.team_has_ball.clone(),
        HandlerKind::OpponentHasBall => handlers.opponent_has_ball.clone(),
        HandlerKind::IHaveSetPiece => handlers.i_have_set_piece.clone(),
        HandlerKind::TeamHasSetPiece => handlers.team_has_set_piece.clone(),
        HandlerKind::OpponentHasSetPiece => handlers.opponent_has_set_piece.clone(),
    })
}

fn team_details_from_fs(team_id: &str, data: FsTeamData) -> TeamDetails {
    TeamDetails {
        team_id: team_id.to_string(),
        display_name: data.display_name,
        skill_budget: data.skill_budget,
        preamble: data.preamble,
        players: data
            .players
            .into_iter()
            .map(|player| {
                let handlers = player_handlers_from_source(&player.handlers);
                TeamPlayer {
                    number: player.tactical.number,
                    name: player.static_data.name,
                    static_attributes: PlayerStaticAttributes {
                        reaction_rate: player.static_data.reaction_rate,
                        speed_rate: player.static_data.speed_rate,
                        tackle_rate: player.static_data.tackle_rate,
                        shot_power: player.static_data.shot_power,
                        shot_accuracy: player.static_data.shot_accuracy,
                    },
                    play_positions: player.tactical.play_positions,
                    set_piece_positions: player.tactical.set_piece_positions,
                    handlers,
                }
            })
            .collect(),
    }
}

fn fs_team_data_from_details(team: TeamDetails) -> FsTeamData {
    FsTeamData {
        display_name: team.display_name,
        skill_budget: team.skill_budget,
        preamble: team.preamble,
        players: team
            .players
            .into_iter()
            .map(|player| {
                let handlers = player_source_from_handlers(player.number, &player.handlers);
                FsPlayerData {
                    static_data: PlayerStatic {
                        name: player.name,
                        reaction_rate: player.static_attributes.reaction_rate,
                        speed_rate: player.static_attributes.speed_rate,
                        tackle_rate: player.static_attributes.tackle_rate,
                        shot_power: player.static_attributes.shot_power,
                        shot_accuracy: player.static_attributes.shot_accuracy,
                    },
                    tactical: PlayerTactical {
                        number: player.number,
                        play_positions: player.play_positions,
                        set_piece_positions: player.set_piece_positions,
                    },
                    handlers,
                }
            })
            .collect(),
    }
}

pub struct SimulationRequest {
    pub team_a_id: String,
    pub team_b_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckTeamRequest {
    pub preamble: String,
    pub players: Vec<CheckPlayerSource>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckPlayerSource {
    pub number: u32,
    pub handlers: PlayerHandlers,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckTeamResult {
    pub errors: Vec<CheckDiagnostic>,
    pub warnings: Vec<CheckDiagnostic>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckDiagnostic {
    pub location: CheckDiagnosticLocation,
    pub severity: DiagnosticSeverity,
    pub line: u32,
    pub col: u32,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckDiagnosticLocation {
    Preamble,
    Handler { player: u32, handler: HandlerId },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticSeverity {
    Error,
    Warning,
}

#[async_trait]
pub trait SimulationService: Send + Sync {
    async fn run_match(&self, request: SimulationRequest) -> Result<MatchReplay, ServiceError>;
    async fn check_team(&self, request: CheckTeamRequest) -> Result<CheckTeamResult, ServiceError>;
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

    async fn check_team(&self, request: CheckTeamRequest) -> Result<CheckTeamResult, ServiceError> {
        let numbers: Vec<u32> = request.players.iter().map(|player| player.number).collect();
        validate_roster_numbers(&numbers)?;
        tokio::task::spawn_blocking(move || compile_team_for_check(request))
            .await
            .map_err(|error| ServiceError::Simulation(format!("check task failed: {error}")))?
    }
}

fn compile_team_for_check(request: CheckTeamRequest) -> Result<CheckTeamResult, ServiceError> {
    let source = TeamSource {
        preamble: request.preamble,
        players: request
            .players
            .iter()
            .map(|player| player_source_from_handlers(player.number, &player.handlers))
            .collect(),
    };
    let config = analysis_config(ynwa_football::DEFAULT_GRID_DIMENSIONS);
    match assemble_team(&source, &config) {
        Ok((_compiled, warnings)) => Ok(CheckTeamResult {
            errors: vec![],
            warnings: map_team_diagnostics(warnings)?,
        }),
        Err(errors) => Ok(CheckTeamResult {
            errors: map_team_diagnostics(errors)?,
            warnings: vec![],
        }),
    }
}

fn map_team_diagnostics(
    diagnostics: Vec<TeamDiagnostic>,
) -> Result<Vec<CheckDiagnostic>, ServiceError> {
    diagnostics
        .into_iter()
        .map(|diagnostic| match diagnostic {
            TeamDiagnostic::Source {
                location,
                diagnostic,
            } => Ok(CheckDiagnostic {
                location: match location {
                    TeamDiagnosticLocation::Preamble => CheckDiagnosticLocation::Preamble,
                    TeamDiagnosticLocation::Handler { player, handler } => {
                        CheckDiagnosticLocation::Handler {
                            player,
                            handler: handler_id_from_kind(handler),
                        }
                    }
                },
                severity: match diagnostic.severity {
                    Severity::Error => DiagnosticSeverity::Error,
                    Severity::Warning => DiagnosticSeverity::Warning,
                },
                line: diagnostic.span.start.line,
                col: diagnostic.span.start.col,
                message: diagnostic.to_string(),
            }),
            TeamDiagnostic::Roster(error) => Err(ServiceError::InvalidInput(error.to_string())),
        })
        .collect()
}

fn handler_id_from_kind(kind: HandlerKind) -> HandlerId {
    match kind {
        HandlerKind::IHaveBall => HandlerId::IHaveBall,
        HandlerKind::BallIsFree => HandlerId::BallIsFree,
        HandlerKind::TeamHasBall => HandlerId::TeamHasBall,
        HandlerKind::OpponentHasBall => HandlerId::OpponentHasBall,
        HandlerKind::IHaveSetPiece => HandlerId::IHaveSetPiece,
        HandlerKind::TeamHasSetPiece => HandlerId::TeamHasSetPiece,
        HandlerKind::OpponentHasSetPiece => HandlerId::OpponentHasSetPiece,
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
