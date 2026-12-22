use serde_json::json;
use ynwa_app_service::{ServiceError, TeamSummary};

use crate::dto::{ApiErrorDto, TeamSummaryDto};

#[test]
fn serializes_team_summary_dto_with_exact_keys() {
    let dto = TeamSummaryDto::from(TeamSummary {
        team_id: "arsenal".to_string(),
        display_name: "Arsenal".to_string(),
    });

    assert_eq!(
        serde_json::to_value(&dto).unwrap(),
        json!({ "team_id": "arsenal", "display_name": "Arsenal" })
    );
}

#[test]
fn maps_service_errors_to_structured_api_errors() {
    let cases = [
        (
            ServiceError::Storage("disk full".to_string()),
            "STORAGE_ERROR",
            "disk full",
        ),
        (
            ServiceError::Simulation("bad team".to_string()),
            "SIMULATION_ERROR",
            "bad team",
        ),
        (
            ServiceError::NotImplemented("later".to_string()),
            "NOT_IMPLEMENTED",
            "later",
        ),
    ];

    for (error, expected_code, expected_message) in cases {
        let dto = ApiErrorDto::from(error);

        assert_eq!(
            serde_json::to_value(&dto).unwrap(),
            json!({ "code": expected_code, "message": expected_message })
        );
    }
}
