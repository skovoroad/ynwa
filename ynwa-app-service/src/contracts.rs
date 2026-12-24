use std::collections::HashMap;

use async_trait::async_trait;
use ynwa_replay_format::MatchReplay;

/// One row of the progressive skill cost table exposed by the service contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkillCostEntry {
    pub value: u32,
    pub step_cost: u32,
    pub cumulative_cost: u32,
}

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
    pub cost_table: Vec<SkillCostEntry>,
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
