use ynwa_app_service::SimulationRequest;
use ynwa_replay_format::MatchReplay;

use crate::config::AppState;
use crate::dto::{ApiErrorDto, RunMatchRequestDto, TeamSummaryDto};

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

#[cfg(test)]
#[path = "commands_tests.rs"]
mod tests;
