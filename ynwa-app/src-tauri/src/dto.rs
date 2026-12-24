// Manual Rust <-> TypeScript contract boundary: `ynwa-app/src/api/types.ts` mirrors
// these DTOs and error codes by hand. Consider cross-language codegen (`ts-rs` or
// `tauri-specta`) once the IPC surface grows.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use ynwa_app_service::{
    CheckDiagnostic, CheckDiagnosticLocation, CheckPlayerSource, CheckTeamRequest, CheckTeamResult,
    DiagnosticSeverity, HandlerId, PlayerHandlers, PlayerSkillsUpdate, PlayerStaticAttributes,
    ServiceError, SkillBudgetRules, TeamDetails, TeamPlayer, TeamSummary,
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
#[serde(rename_all = "snake_case")]
pub enum HandlerIdDto {
    IHaveBall,
    BallIsFree,
    TeamHasBall,
    OpponentHasBall,
    IHaveSetPiece,
    TeamHasSetPiece,
    OpponentHasSetPiece,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerHandlersDto {
    pub i_have_ball: String,
    pub ball_is_free: String,
    pub team_has_ball: String,
    pub opponent_has_ball: String,
    pub i_have_set_piece: String,
    pub team_has_set_piece: String,
    pub opponent_has_set_piece: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamPlayerDto {
    pub number: u32,
    pub name: String,
    pub static_attributes: PlayerStaticAttributesDto,
    pub play_positions: HashMap<String, String>,
    pub set_piece_positions: HashMap<String, String>,
    pub handlers: PlayerHandlersDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamDetailsDto {
    pub team_id: String,
    pub display_name: String,
    pub skill_budget: Option<u32>,
    pub preamble: String,
    pub players: Vec<TeamPlayerDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaveTeamRequestDto {
    pub team_id: String,
    pub team: TeamDetailsDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerSkillsUpdateDto {
    pub number: u32,
    pub static_attributes: PlayerStaticAttributesDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaveTeamSkillsRequestDto {
    pub team_id: String,
    pub players: Vec<PlayerSkillsUpdateDto>,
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
pub struct CheckPlayerSourceDto {
    pub number: u32,
    pub handlers: PlayerHandlersDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckTeamRequestDto {
    pub preamble: String,
    pub players: Vec<CheckPlayerSourceDto>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticSeverityDto {
    Error,
    Warning,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "scope", rename_all = "snake_case")]
pub enum CheckDiagnosticLocationDto {
    Preamble,
    Handler { player: u32, handler: HandlerIdDto },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckDiagnosticDto {
    pub location: CheckDiagnosticLocationDto,
    pub severity: DiagnosticSeverityDto,
    pub line: u32,
    pub col: u32,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckTeamResultDto {
    pub errors: Vec<CheckDiagnosticDto>,
    pub warnings: Vec<CheckDiagnosticDto>,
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

impl From<PlayerHandlers> for PlayerHandlersDto {
    fn from(handlers: PlayerHandlers) -> Self {
        Self {
            i_have_ball: handlers.i_have_ball,
            ball_is_free: handlers.ball_is_free,
            team_has_ball: handlers.team_has_ball,
            opponent_has_ball: handlers.opponent_has_ball,
            i_have_set_piece: handlers.i_have_set_piece,
            team_has_set_piece: handlers.team_has_set_piece,
            opponent_has_set_piece: handlers.opponent_has_set_piece,
        }
    }
}

impl From<PlayerHandlersDto> for PlayerHandlers {
    fn from(handlers: PlayerHandlersDto) -> Self {
        Self {
            i_have_ball: handlers.i_have_ball,
            ball_is_free: handlers.ball_is_free,
            team_has_ball: handlers.team_has_ball,
            opponent_has_ball: handlers.opponent_has_ball,
            i_have_set_piece: handlers.i_have_set_piece,
            team_has_set_piece: handlers.team_has_set_piece,
            opponent_has_set_piece: handlers.opponent_has_set_piece,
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
            handlers: player.handlers.into(),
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
            handlers: player.handlers.into(),
        }
    }
}

impl From<TeamDetails> for TeamDetailsDto {
    fn from(team: TeamDetails) -> Self {
        Self {
            team_id: team.team_id,
            display_name: team.display_name,
            skill_budget: team.skill_budget,
            preamble: team.preamble,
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
            preamble: team.preamble,
            players: team.players.into_iter().map(TeamPlayer::from).collect(),
        }
    }
}

impl From<PlayerSkillsUpdateDto> for PlayerSkillsUpdate {
    fn from(update: PlayerSkillsUpdateDto) -> Self {
        Self {
            number: update.number,
            static_attributes: update.static_attributes.into(),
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

impl From<CheckPlayerSourceDto> for CheckPlayerSource {
    fn from(player: CheckPlayerSourceDto) -> Self {
        Self {
            number: player.number,
            handlers: player.handlers.into(),
        }
    }
}

impl From<CheckTeamRequestDto> for CheckTeamRequest {
    fn from(request: CheckTeamRequestDto) -> Self {
        Self {
            preamble: request.preamble,
            players: request
                .players
                .into_iter()
                .map(CheckPlayerSource::from)
                .collect(),
        }
    }
}

impl From<HandlerId> for HandlerIdDto {
    fn from(handler: HandlerId) -> Self {
        match handler {
            HandlerId::IHaveBall => HandlerIdDto::IHaveBall,
            HandlerId::BallIsFree => HandlerIdDto::BallIsFree,
            HandlerId::TeamHasBall => HandlerIdDto::TeamHasBall,
            HandlerId::OpponentHasBall => HandlerIdDto::OpponentHasBall,
            HandlerId::IHaveSetPiece => HandlerIdDto::IHaveSetPiece,
            HandlerId::TeamHasSetPiece => HandlerIdDto::TeamHasSetPiece,
            HandlerId::OpponentHasSetPiece => HandlerIdDto::OpponentHasSetPiece,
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

impl From<CheckDiagnosticLocation> for CheckDiagnosticLocationDto {
    fn from(location: CheckDiagnosticLocation) -> Self {
        match location {
            CheckDiagnosticLocation::Preamble => CheckDiagnosticLocationDto::Preamble,
            CheckDiagnosticLocation::Handler { player, handler } => {
                CheckDiagnosticLocationDto::Handler {
                    player,
                    handler: handler.into(),
                }
            }
        }
    }
}

impl From<CheckDiagnostic> for CheckDiagnosticDto {
    fn from(diagnostic: CheckDiagnostic) -> Self {
        Self {
            location: diagnostic.location.into(),
            severity: diagnostic.severity.into(),
            line: diagnostic.line,
            col: diagnostic.col,
            message: diagnostic.message,
        }
    }
}

impl From<CheckTeamResult> for CheckTeamResultDto {
    fn from(result: CheckTeamResult) -> Self {
        Self {
            errors: result
                .errors
                .into_iter()
                .map(CheckDiagnosticDto::from)
                .collect(),
            warnings: result
                .warnings
                .into_iter()
                .map(CheckDiagnosticDto::from)
                .collect(),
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
