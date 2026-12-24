use serde_json::json;
use ynwa_app_service::{HandlerId, ServiceError, TeamSummary};

use crate::dto::{
    ApiErrorDto, CheckDiagnosticDto, CheckDiagnosticLocationDto, CheckPlayerSourceDto,
    CheckTeamRequestDto, CheckTeamResultDto, DiagnosticSeverityDto, HandlerIdDto,
    PlayerHandlersDto, PlayerSkillsUpdateDto, PlayerStaticAttributesDto, SaveTeamRequestDto,
    SaveTeamSkillsRequestDto, SkillBudgetRulesDto, SkillCostEntryDto, TeamDetailsDto,
    TeamPlayerDto, TeamSummaryDto,
};

fn sample_handlers() -> PlayerHandlersDto {
    PlayerHandlersDto {
        i_have_ball: "decision: shoot_to_goal".to_string(),
        ball_is_free: "decision: chase_ball".to_string(),
        team_has_ball: "decision: run_to attack_position".to_string(),
        opponent_has_ball: "decision: defend".to_string(),
        i_have_set_piece: "decision: pass_to teammate 9".to_string(),
        team_has_set_piece: "decision: run_to attack_position".to_string(),
        opponent_has_set_piece: "decision: defend".to_string(),
    }
}

fn sample_handlers_json() -> serde_json::Value {
    json!({
        "i_have_ball": "decision: shoot_to_goal",
        "ball_is_free": "decision: chase_ball",
        "team_has_ball": "decision: run_to attack_position",
        "opponent_has_ball": "decision: defend",
        "i_have_set_piece": "decision: pass_to teammate 9",
        "team_has_set_piece": "decision: run_to attack_position",
        "opponent_has_set_piece": "decision: defend",
    })
}

fn sample_team_dto() -> TeamDetailsDto {
    TeamDetailsDto {
        team_id: "arsenal".to_string(),
        display_name: "Arsenal".to_string(),
        skill_budget: Some(500),
        preamble: "let x = 1".to_string(),
        players: vec![TeamPlayerDto {
            number: 1,
            name: "Keeper".to_string(),
            static_attributes: PlayerStaticAttributesDto {
                reaction_rate: 80,
                speed_rate: 50,
                tackle_rate: 40,
                shot_power: 30,
                shot_accuracy: 20,
            },
            play_positions: [("basic".to_string(), "K1".to_string())].into(),
            set_piece_positions: [("kick off own".to_string(), "on_ball".to_string())].into(),
            handlers: sample_handlers(),
        }],
    }
}

#[test]
fn serializes_team_details_dto_with_exact_keys() {
    let dto = sample_team_dto();

    assert_eq!(
        serde_json::to_value(&dto).unwrap(),
        json!({
            "team_id": "arsenal",
            "display_name": "Arsenal",
            "skill_budget": 500,
            "preamble": "let x = 1",
            "players": [{
                "number": 1,
                "name": "Keeper",
                "static_attributes": {
                    "reaction_rate": 80,
                    "speed_rate": 50,
                    "tackle_rate": 40,
                    "shot_power": 30,
                    "shot_accuracy": 20,
                },
                "play_positions": { "basic": "K1" },
                "set_piece_positions": { "kick off own": "on_ball" },
                "handlers": sample_handlers_json(),
            }],
        })
    );
}

#[test]
fn save_team_request_dto_uses_expected_wire_shape() {
    let dto = SaveTeamRequestDto {
        team_id: "arsenal".to_string(),
        team: sample_team_dto(),
    };
    let wire = serde_json::to_value(&dto).unwrap();

    assert_eq!(
        wire,
        json!({
            "team_id": "arsenal",
            "team": serde_json::to_value(sample_team_dto()).unwrap(),
        })
    );
    assert_eq!(
        serde_json::from_value::<SaveTeamRequestDto>(wire).unwrap(),
        dto
    );
}

#[test]
fn check_team_request_dto_uses_expected_wire_shape() {
    let dto = CheckTeamRequestDto {
        preamble: "block unused\ndecision: stop\nend block".to_string(),
        players: vec![CheckPlayerSourceDto {
            number: 1,
            handlers: sample_handlers(),
        }],
    };
    let wire = serde_json::to_value(&dto).unwrap();

    assert_eq!(
        wire,
        json!({
            "preamble": "block unused\ndecision: stop\nend block",
            "players": [{
                "number": 1,
                "handlers": sample_handlers_json(),
            }],
        })
    );
    assert_eq!(
        serde_json::from_value::<CheckTeamRequestDto>(wire).unwrap(),
        dto
    );
}

#[test]
fn check_team_result_dto_uses_expected_wire_shape() {
    let dto = CheckTeamResultDto {
        errors: vec![CheckDiagnosticDto {
            location: CheckDiagnosticLocationDto::Preamble,
            severity: DiagnosticSeverityDto::Error,
            line: 2,
            col: 5,
            message: "error at 2:5: unknown identifier `x`".to_string(),
        }],
        warnings: vec![],
    };

    assert_eq!(
        serde_json::to_value(&dto).unwrap(),
        json!({
            "errors": [{
                "location": { "scope": "preamble" },
                "severity": "error",
                "line": 2,
                "col": 5,
                "message": "error at 2:5: unknown identifier `x`",
            }],
            "warnings": [],
        })
    );
}

#[test]
fn handler_id_dto_serializes_all_seven_snake_case_variants() {
    let cases = [
        (HandlerIdDto::IHaveBall, "i_have_ball"),
        (HandlerIdDto::BallIsFree, "ball_is_free"),
        (HandlerIdDto::TeamHasBall, "team_has_ball"),
        (HandlerIdDto::OpponentHasBall, "opponent_has_ball"),
        (HandlerIdDto::IHaveSetPiece, "i_have_set_piece"),
        (HandlerIdDto::TeamHasSetPiece, "team_has_set_piece"),
        (HandlerIdDto::OpponentHasSetPiece, "opponent_has_set_piece"),
    ];

    for (variant, expected) in cases {
        assert_eq!(serde_json::to_value(variant).unwrap(), json!(expected));
        assert_eq!(
            serde_json::from_value::<HandlerIdDto>(json!(expected)).unwrap(),
            variant
        );
    }
}

#[test]
fn converts_all_seven_service_handler_ids_to_dto() {
    let cases = [
        (HandlerId::IHaveBall, HandlerIdDto::IHaveBall),
        (HandlerId::BallIsFree, HandlerIdDto::BallIsFree),
        (HandlerId::TeamHasBall, HandlerIdDto::TeamHasBall),
        (HandlerId::OpponentHasBall, HandlerIdDto::OpponentHasBall),
        (HandlerId::IHaveSetPiece, HandlerIdDto::IHaveSetPiece),
        (HandlerId::TeamHasSetPiece, HandlerIdDto::TeamHasSetPiece),
        (
            HandlerId::OpponentHasSetPiece,
            HandlerIdDto::OpponentHasSetPiece,
        ),
    ];

    for (service_variant, expected) in cases {
        assert_eq!(HandlerIdDto::from(service_variant), expected);
    }
}

#[test]
fn check_diagnostic_dto_serializes_location_and_severity_combinations() {
    let locations = [
        (
            CheckDiagnosticLocationDto::Preamble,
            json!({ "scope": "preamble" }),
        ),
        (
            CheckDiagnosticLocationDto::Handler {
                player: 9,
                handler: HandlerIdDto::BallIsFree,
            },
            json!({ "scope": "handler", "player": 9, "handler": "ball_is_free" }),
        ),
    ];
    let severities = [
        (DiagnosticSeverityDto::Error, "error"),
        (DiagnosticSeverityDto::Warning, "warning"),
    ];

    for (location, location_json) in &locations {
        for (severity, severity_name) in severities {
            let dto = CheckDiagnosticDto {
                location: *location,
                severity,
                line: 3,
                col: 7,
                message: "boom".to_string(),
            };

            assert_eq!(
                serde_json::to_value(&dto).unwrap(),
                json!({
                    "location": location_json,
                    "severity": severity_name,
                    "line": 3,
                    "col": 7,
                    "message": "boom",
                })
            );
        }
    }
}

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
            ServiceError::InvalidInput("bad payload".to_string()),
            "INVALID_INPUT",
            "bad payload",
        ),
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

#[test]
fn skill_budget_rules_dto_uses_expected_wire_shape() {
    let dto = SkillBudgetRulesDto {
        preset_budgets: vec![Some(300), Some(500), Some(750), Some(1000), None],
        cost_table: vec![
            SkillCostEntryDto {
                value: 10,
                step_cost: 0,
                cumulative_cost: 0,
            },
            SkillCostEntryDto {
                value: 100,
                step_cost: 8,
                cumulative_cost: 31,
            },
        ],
    };

    assert_eq!(
        serde_json::to_value(&dto).unwrap(),
        json!({
            "preset_budgets": [300, 500, 750, 1000, null],
            "cost_table": [
                { "value": 10, "step_cost": 0, "cumulative_cost": 0 },
                { "value": 100, "step_cost": 8, "cumulative_cost": 31 },
            ],
        })
    );
}

#[test]
fn save_team_skills_request_dto_uses_expected_wire_shape() {
    let dto = SaveTeamSkillsRequestDto {
        team_id: "arsenal".to_string(),
        players: vec![PlayerSkillsUpdateDto {
            number: 1,
            static_attributes: PlayerStaticAttributesDto {
                reaction_rate: 80,
                speed_rate: 50,
                tackle_rate: 40,
                shot_power: 30,
                shot_accuracy: 20,
            },
        }],
    };

    assert_eq!(
        serde_json::to_value(&dto).unwrap(),
        json!({
            "team_id": "arsenal",
            "players": [{
                "number": 1,
                "static_attributes": {
                    "reaction_rate": 80,
                    "speed_rate": 50,
                    "tackle_rate": 40,
                    "shot_power": 30,
                    "shot_accuracy": 20,
                },
            }],
        })
    );
    assert_eq!(
        serde_json::from_value::<SaveTeamSkillsRequestDto>(
            serde_json::to_value(&dto).unwrap()
        )
        .unwrap(),
        dto
    );
}
