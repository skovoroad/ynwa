// Manual Rust <-> TypeScript contract boundary: `ynwa-app/src/api/types.ts` mirrors
// these DTOs and error codes by hand. Consider cross-language codegen (`ts-rs` or
// `tauri-specta`) once the IPC surface grows.

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};
use ynwa_app_service::{
    CheckTaskCodeRequest, CheckTaskCodeResult, CheckTemplateRequest, CheckTemplateResult,
    CodeDiagnostic, DiagnosticSeverity, PlayerStaticAttributes, PlayerTasks, SaveTemplateRequest,
    ServiceError, SkillBudgetRules, Task, TaskGroup, TaskTemplate, TeamDetails, TeamPlayer,
    TeamSummary,
};

#[derive(Debug, Serialize)]
pub struct TeamSummaryDto {
    pub team_id: String,
    pub display_name: String,
}

impl From<TeamSummary> for TeamSummaryDto {
    fn from(team: TeamSummary) -> Self {
        Self {
            team_id: team.team_id,
            display_name: team.display_name,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerStaticAttributesDto {
    pub reaction_rate: u32,
    pub speed_rate: u32,
    pub tackle_rate: u32,
    pub shot_power: u32,
    pub shot_accuracy: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TaskGroupDto {
    Play,
    SetPiece,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskTemplateDto {
    pub id: String,
    pub name: String,
    pub group: TaskGroupDto,
    pub description: String,
    pub code: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TaskDto {
    Template {
        template_id: String,
        params: BTreeMap<String, String>,
    },
    Code {
        code: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerTasksDto {
    pub i_have_ball: TaskDto,
    pub ball_is_free: TaskDto,
    pub team_has_ball: TaskDto,
    pub opponent_has_ball: TaskDto,
    pub i_have_set_piece: TaskDto,
    pub team_has_set_piece: TaskDto,
    pub opponent_has_set_piece: TaskDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamPlayerDto {
    pub number: u32,
    pub name: String,
    pub static_attributes: PlayerStaticAttributesDto,
    pub play_positions: HashMap<String, String>,
    pub set_piece_positions: HashMap<String, String>,
    pub tasks: PlayerTasksDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamDetailsDto {
    pub team_id: String,
    pub display_name: String,
    pub skill_budget: Option<u32>,
    pub players: Vec<TeamPlayerDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaveTeamRequestDto {
    pub team_id: String,
    pub team: TeamDetailsDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillCostEntryDto {
    pub value: u32,
    pub step_cost: u32,
    pub cumulative_cost: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillBudgetRulesDto {
    pub preset_budgets: Vec<Option<u32>>,
    pub cost_table: Vec<SkillCostEntryDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckTaskCodeRequestDto {
    pub code: String,
    pub player_number: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticSeverityDto {
    Error,
    Warning,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CodeDiagnosticDto {
    pub severity: DiagnosticSeverityDto,
    pub line: u32,
    pub col: u32,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckTaskCodeResultDto {
    pub errors: Vec<CodeDiagnosticDto>,
    pub warnings: Vec<CodeDiagnosticDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckTemplateRequestDto {
    pub description: String,
    pub code: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckTemplateResultDto {
    pub errors: Vec<CodeDiagnosticDto>,
    pub warnings: Vec<CodeDiagnosticDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaveTemplateRequestDto {
    pub id: Option<String>,
    pub name: String,
    pub group: TaskGroupDto,
    pub description: String,
    pub code: String,
}

impl From<PlayerStaticAttributes> for PlayerStaticAttributesDto {
    fn from(attributes: PlayerStaticAttributes) -> Self {
        Self {
            reaction_rate: attributes.reaction_rate,
            speed_rate: attributes.speed_rate,
            tackle_rate: attributes.tackle_rate,
            shot_power: attributes.shot_power,
            shot_accuracy: attributes.shot_accuracy,
        }
    }
}

impl From<PlayerStaticAttributesDto> for PlayerStaticAttributes {
    fn from(attributes: PlayerStaticAttributesDto) -> Self {
        Self {
            reaction_rate: attributes.reaction_rate,
            speed_rate: attributes.speed_rate,
            tackle_rate: attributes.tackle_rate,
            shot_power: attributes.shot_power,
            shot_accuracy: attributes.shot_accuracy,
        }
    }
}

impl From<TaskGroup> for TaskGroupDto {
    fn from(group: TaskGroup) -> Self {
        match group {
            TaskGroup::Play => TaskGroupDto::Play,
            TaskGroup::SetPiece => TaskGroupDto::SetPiece,
        }
    }
}

impl From<TaskGroupDto> for TaskGroup {
    fn from(group: TaskGroupDto) -> Self {
        match group {
            TaskGroupDto::Play => TaskGroup::Play,
            TaskGroupDto::SetPiece => TaskGroup::SetPiece,
        }
    }
}

impl From<TaskTemplate> for TaskTemplateDto {
    fn from(template: TaskTemplate) -> Self {
        Self {
            id: template.id,
            name: template.name,
            group: template.group.into(),
            description: template.description,
            code: template.code,
        }
    }
}

impl From<Task> for TaskDto {
    fn from(task: Task) -> Self {
        match task {
            Task::Templated {
                template_id,
                params,
            } => TaskDto::Template {
                template_id,
                params,
            },
            Task::InlineCode { code } => TaskDto::Code { code },
        }
    }
}

impl From<TaskDto> for Task {
    fn from(task: TaskDto) -> Self {
        match task {
            TaskDto::Template {
                template_id,
                params,
            } => Task::Templated {
                template_id,
                params,
            },
            TaskDto::Code { code } => Task::InlineCode { code },
        }
    }
}

impl From<PlayerTasks> for PlayerTasksDto {
    fn from(tasks: PlayerTasks) -> Self {
        Self {
            i_have_ball: tasks.i_have_ball.into(),
            ball_is_free: tasks.ball_is_free.into(),
            team_has_ball: tasks.team_has_ball.into(),
            opponent_has_ball: tasks.opponent_has_ball.into(),
            i_have_set_piece: tasks.i_have_set_piece.into(),
            team_has_set_piece: tasks.team_has_set_piece.into(),
            opponent_has_set_piece: tasks.opponent_has_set_piece.into(),
        }
    }
}

impl From<PlayerTasksDto> for PlayerTasks {
    fn from(tasks: PlayerTasksDto) -> Self {
        Self {
            i_have_ball: tasks.i_have_ball.into(),
            ball_is_free: tasks.ball_is_free.into(),
            team_has_ball: tasks.team_has_ball.into(),
            opponent_has_ball: tasks.opponent_has_ball.into(),
            i_have_set_piece: tasks.i_have_set_piece.into(),
            team_has_set_piece: tasks.team_has_set_piece.into(),
            opponent_has_set_piece: tasks.opponent_has_set_piece.into(),
        }
    }
}

impl From<TeamPlayer> for TeamPlayerDto {
    fn from(player: TeamPlayer) -> Self {
        Self {
            number: player.number,
            name: player.name,
            static_attributes: player.static_attributes.into(),
            play_positions: player.play_positions,
            set_piece_positions: player.set_piece_positions,
            tasks: player.tasks.into(),
        }
    }
}

impl From<TeamPlayerDto> for TeamPlayer {
    fn from(player: TeamPlayerDto) -> Self {
        Self {
            number: player.number,
            name: player.name,
            static_attributes: player.static_attributes.into(),
            play_positions: player.play_positions,
            set_piece_positions: player.set_piece_positions,
            tasks: player.tasks.into(),
        }
    }
}

impl From<TeamDetails> for TeamDetailsDto {
    fn from(team: TeamDetails) -> Self {
        Self {
            team_id: team.team_id,
            display_name: team.display_name,
            skill_budget: team.skill_budget,
            players: team.players.into_iter().map(TeamPlayerDto::from).collect(),
        }
    }
}

impl From<TeamDetailsDto> for TeamDetails {
    fn from(team: TeamDetailsDto) -> Self {
        Self {
            team_id: team.team_id,
            display_name: team.display_name,
            skill_budget: team.skill_budget,
            players: team.players.into_iter().map(TeamPlayer::from).collect(),
        }
    }
}

impl From<ynwa_app_service::SkillCostEntry> for SkillCostEntryDto {
    fn from(entry: ynwa_app_service::SkillCostEntry) -> Self {
        Self {
            value: entry.value,
            step_cost: entry.step_cost,
            cumulative_cost: entry.cumulative_cost,
        }
    }
}

impl From<SkillBudgetRules> for SkillBudgetRulesDto {
    fn from(rules: SkillBudgetRules) -> Self {
        Self {
            preset_budgets: rules.preset_budgets,
            cost_table: rules
                .cost_table
                .into_iter()
                .map(SkillCostEntryDto::from)
                .collect(),
        }
    }
}

impl From<CheckTaskCodeRequestDto> for CheckTaskCodeRequest {
    fn from(request: CheckTaskCodeRequestDto) -> Self {
        Self {
            code: request.code,
            player_number: request.player_number,
        }
    }
}

impl From<DiagnosticSeverity> for DiagnosticSeverityDto {
    fn from(severity: DiagnosticSeverity) -> Self {
        match severity {
            DiagnosticSeverity::Error => DiagnosticSeverityDto::Error,
            DiagnosticSeverity::Warning => DiagnosticSeverityDto::Warning,
        }
    }
}

impl From<CodeDiagnostic> for CodeDiagnosticDto {
    fn from(diagnostic: CodeDiagnostic) -> Self {
        Self {
            severity: diagnostic.severity.into(),
            line: diagnostic.line,
            col: diagnostic.col,
            message: diagnostic.message,
        }
    }
}

impl From<CheckTaskCodeResult> for CheckTaskCodeResultDto {
    fn from(result: CheckTaskCodeResult) -> Self {
        Self {
            errors: result
                .errors
                .into_iter()
                .map(CodeDiagnosticDto::from)
                .collect(),
            warnings: result
                .warnings
                .into_iter()
                .map(CodeDiagnosticDto::from)
                .collect(),
        }
    }
}

impl From<CheckTemplateRequestDto> for CheckTemplateRequest {
    fn from(request: CheckTemplateRequestDto) -> Self {
        Self {
            description: request.description,
            code: request.code,
        }
    }
}

impl From<CheckTemplateResult> for CheckTemplateResultDto {
    fn from(result: CheckTemplateResult) -> Self {
        Self {
            errors: result
                .errors
                .into_iter()
                .map(CodeDiagnosticDto::from)
                .collect(),
            warnings: result
                .warnings
                .into_iter()
                .map(CodeDiagnosticDto::from)
                .collect(),
        }
    }
}

impl From<SaveTemplateRequestDto> for SaveTemplateRequest {
    fn from(request: SaveTemplateRequestDto) -> Self {
        Self {
            id: request.id,
            name: request.name,
            group: request.group.into(),
            description: request.description,
            code: request.code,
        }
    }
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ApiErrorCode {
    InvalidInput,
    StorageError,
    SimulationError,
    NotImplemented,
}

#[derive(Debug, Deserialize)]
pub struct RunMatchRequestDto {
    pub team_a_id: String,
    pub team_b_id: String,
}

#[derive(Debug, Serialize)]
pub struct ApiErrorDto {
    pub code: ApiErrorCode,
    pub message: String,
}

impl From<ServiceError> for ApiErrorDto {
    fn from(error: ServiceError) -> Self {
        let (code, message) = match error {
            ServiceError::InvalidInput(message) => (ApiErrorCode::InvalidInput, message),
            ServiceError::Storage(message) => (ApiErrorCode::StorageError, message),
            ServiceError::Simulation(message) => (ApiErrorCode::SimulationError, message),
            ServiceError::NotImplemented(message) => (ApiErrorCode::NotImplemented, message),
        };
        Self { code, message }
    }
}

#[cfg(test)]
#[path = "dto_tests.rs"]
mod tests;
