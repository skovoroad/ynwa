use ynwa_app_service::SimulationRequest;
use ynwa_replay_format::MatchReplay;

use crate::config::AppState;
use crate::dto::{
    ApiErrorDto, CheckTeamRequestDto, CheckTeamResultDto, RunMatchRequestDto,
    SaveTeamRequestDto, SaveTeamSkillsRequestDto, SkillBudgetRulesDto, TeamDetailsDto,
    TeamSummaryDto,
};

#[tauri::command]
pub async fn list_teams(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<TeamSummaryDto>, ApiErrorDto> {
    state
        .team_service
        .list_teams()
        .await
        .map(|teams| teams.into_iter().map(TeamSummaryDto::from).collect())
        .map_err(ApiErrorDto::from)
}

#[tauri::command]
pub async fn run_match(
    request: RunMatchRequestDto,
    state: tauri::State<'_, AppState>,
) -> Result<MatchReplay, ApiErrorDto> {
    run_match_for_state(&state, request).await
}

pub(crate) async fn run_match_for_state(
    state: &AppState,
    request: RunMatchRequestDto,
) -> Result<MatchReplay, ApiErrorDto> {
    state
        .simulation_service
        .run_match(SimulationRequest {
            team_a_id: request.team_a_id,
            team_b_id: request.team_b_id,
        })
        .await
        .map_err(ApiErrorDto::from)
}

#[tauri::command]
pub async fn get_team(
    team_id: String,
    state: tauri::State<'_, AppState>,
) -> Result<TeamDetailsDto, ApiErrorDto> {
    get_team_for_state(&state, team_id).await
}

pub(crate) async fn get_team_for_state(
    state: &AppState,
    team_id: String,
) -> Result<TeamDetailsDto, ApiErrorDto> {
    state
        .team_service
        .get_team(&team_id)
        .await
        .map(TeamDetailsDto::from)
        .map_err(ApiErrorDto::from)
}

#[tauri::command]
pub async fn save_team(
    request: SaveTeamRequestDto,
    state: tauri::State<'_, AppState>,
) -> Result<(), ApiErrorDto> {
    save_team_for_state(&state, request).await
}

pub(crate) async fn save_team_for_state(
    state: &AppState,
    request: SaveTeamRequestDto,
) -> Result<(), ApiErrorDto> {
    state
        .team_service
        .save_team(&request.team_id, request.team.into())
        .await
        .map_err(ApiErrorDto::from)
}

#[tauri::command]
pub async fn get_skill_budget_rules(
    state: tauri::State<'_, AppState>,
) -> Result<SkillBudgetRulesDto, ApiErrorDto> {
    get_skill_budget_rules_for_state(&state).await
}

pub(crate) async fn get_skill_budget_rules_for_state(
    state: &AppState,
) -> Result<SkillBudgetRulesDto, ApiErrorDto> {
    state
        .team_service
        .get_skill_budget_rules()
        .await
        .map(SkillBudgetRulesDto::from)
        .map_err(ApiErrorDto::from)
}

#[tauri::command]
pub async fn save_team_skills(
    request: SaveTeamSkillsRequestDto,
    state: tauri::State<'_, AppState>,
) -> Result<(), ApiErrorDto> {
    save_team_skills_for_state(&state, request).await
}

pub(crate) async fn save_team_skills_for_state(
    state: &AppState,
    request: SaveTeamSkillsRequestDto,
) -> Result<(), ApiErrorDto> {
    state
        .team_service
        .save_team_skills(
            &request.team_id,
            request.players.into_iter().map(Into::into).collect(),
        )
        .await
        .map_err(ApiErrorDto::from)
}

#[tauri::command]
pub async fn check_team(
    request: CheckTeamRequestDto,
    state: tauri::State<'_, AppState>,
) -> Result<CheckTeamResultDto, ApiErrorDto> {
    check_team_for_state(&state, request).await
}

pub(crate) async fn check_team_for_state(
    state: &AppState,
    request: CheckTeamRequestDto,
) -> Result<CheckTeamResultDto, ApiErrorDto> {
    state
        .simulation_service
        .check_team(request.into())
        .await
        .map(CheckTeamResultDto::from)
        .map_err(ApiErrorDto::from)
}

#[cfg(test)]
#[path = "commands_tests.rs"]
mod tests;
