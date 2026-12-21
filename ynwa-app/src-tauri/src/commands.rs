use crate::config::AppState;
use crate::dto::{ApiErrorDto, TeamSummaryDto};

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
