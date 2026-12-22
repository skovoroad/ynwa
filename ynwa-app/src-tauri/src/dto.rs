// Manual Rust <-> TypeScript contract boundary: `ynwa-app/src/api/types.ts` mirrors
// these DTOs and error codes by hand. Consider cross-language codegen (`ts-rs` or
// `tauri-specta`) once the IPC surface grows.

use serde::{Deserialize, Serialize};
use ynwa_app_service::{ServiceError, TeamSummary};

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

#[derive(Debug, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ApiErrorCode {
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
