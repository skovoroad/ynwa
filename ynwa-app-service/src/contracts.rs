use std::collections::{BTreeMap, HashMap};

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
pub enum TaskGroup {
    Play,
    SetPiece,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskTemplate {
    pub id: String,
    pub name: String,
    pub group: TaskGroup,
    pub description: String,
    pub code: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Task {
    Templated {
        template_id: String,
        params: BTreeMap<String, String>,
    },
    InlineCode {
        code: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerTasks {
    pub i_have_ball: Task,
    pub ball_is_free: Task,
    pub team_has_ball: Task,
    pub opponent_has_ball: Task,
    pub i_have_set_piece: Task,
    pub team_has_set_piece: Task,
    pub opponent_has_set_piece: Task,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamPlayer {
    pub number: u32,
    pub name: String,
    pub static_attributes: PlayerStaticAttributes,
    pub play_positions: HashMap<String, String>,
    pub set_piece_positions: HashMap<String, String>,
    pub tasks: PlayerTasks,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamDetails {
    pub team_id: String,
    pub display_name: String,
    pub skill_budget: Option<u32>,
    pub players: Vec<TeamPlayer>,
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
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckTemplateRequest {
    pub description: String,
    pub code: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckTemplateResult {
    pub errors: Vec<CodeDiagnostic>,
    pub warnings: Vec<CodeDiagnostic>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveTemplateRequest {
    pub id: Option<String>,
    pub name: String,
    pub group: TaskGroup,
    pub description: String,
    pub code: String,
}

#[async_trait]
pub trait TaskTemplateService: Send + Sync {
    async fn list_templates(&self) -> Result<Vec<TaskTemplate>, ServiceError>;
    async fn check_template(
        &self,
        request: CheckTemplateRequest,
    ) -> Result<CheckTemplateResult, ServiceError>;
    async fn save_template(
        &self,
        request: SaveTemplateRequest,
    ) -> Result<TaskTemplate, ServiceError>;
}

pub struct SimulationRequest {
    pub team_a_id: String,
    pub team_b_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckTaskCodeRequest {
    pub code: String,
    pub player_number: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticSeverity {
    Error,
    Warning,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeDiagnostic {
    pub severity: DiagnosticSeverity,
    pub line: u32,
    pub col: u32,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckTaskCodeResult {
    pub errors: Vec<CodeDiagnostic>,
    pub warnings: Vec<CodeDiagnostic>,
}

#[async_trait]
pub trait SimulationService: Send + Sync {
    async fn run_match(&self, request: SimulationRequest) -> Result<MatchReplay, ServiceError>;
    async fn check_task_code(
        &self,
        request: CheckTaskCodeRequest,
    ) -> Result<CheckTaskCodeResult, ServiceError>;
}
