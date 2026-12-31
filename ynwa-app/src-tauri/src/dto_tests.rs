use std::collections::BTreeMap;

use serde_json::json;
use ynwa_app_service::{
    CheckTaskCodeRequest, CheckTaskCodeResult, CheckTemplateRequest, CheckTemplateResult,
    CodeDiagnostic, DiagnosticSeverity, PlayerStaticAttributes, PlayerTasks, SaveTemplateRequest,
    ServiceError, Task, TaskGroup, TaskTemplate, TeamDetails, TeamPlayer, TeamSummary,
};

use crate::dto::{
    ApiErrorDto, CheckTaskCodeRequestDto, CheckTaskCodeResultDto, CheckTemplateRequestDto,
    CheckTemplateResultDto, CodeDiagnosticDto, DiagnosticSeverityDto, PlayerStaticAttributesDto,
    PlayerTasksDto, SaveTeamRequestDto, SaveTemplateRequestDto, SkillBudgetRulesDto,
    SkillCostEntryDto, TaskDto, TaskGroupDto, TaskTemplateDto, TeamDetailsDto, TeamPlayerDto,
    TeamSummaryDto,
};

fn sample_tasks_dto() -> PlayerTasksDto {
    PlayerTasksDto {
        i_have_ball: TaskDto::Template {
            template_id: "press_or_attack".to_string(),
            params: BTreeMap::from([("press_count".to_string(), "5".to_string())]),
        },
        ball_is_free: TaskDto::Code {
            code: "decision: chase_ball".to_string(),
        },
        team_has_ball: TaskDto::Template {
            template_id: "run_to_attack".to_string(),
            params: BTreeMap::new(),
        },
        opponent_has_ball: TaskDto::Template {
            template_id: "press_or_defend".to_string(),
            params: BTreeMap::new(),
        },
        i_have_set_piece: TaskDto::Template {
            template_id: "set_piece_default_kick".to_string(),
            params: BTreeMap::new(),
        },
        team_has_set_piece: TaskDto::Code {
            code: "decision: run_to attack_position".to_string(),
        },
        opponent_has_set_piece: TaskDto::Code {
            code: "decision: run_to defence_position".to_string(),
        },
    }
}

fn sample_tasks_json() -> serde_json::Value {
    json!({
        "i_have_ball": {
            "kind": "template",
            "template_id": "press_or_attack",
            "params": { "press_count": "5" },
        },
        "ball_is_free": {
            "kind": "code",
            "code": "decision: chase_ball",
        },
        "team_has_ball": {
            "kind": "template",
            "template_id": "run_to_attack",
            "params": {},
        },
        "opponent_has_ball": {
            "kind": "template",
            "template_id": "press_or_defend",
            "params": {},
        },
        "i_have_set_piece": {
            "kind": "template",
            "template_id": "set_piece_default_kick",
            "params": {},
        },
        "team_has_set_piece": {
            "kind": "code",
            "code": "decision: run_to attack_position",
        },
        "opponent_has_set_piece": {
            "kind": "code",
            "code": "decision: run_to defence_position",
        },
    })
}

fn sample_team_dto() -> TeamDetailsDto {
    TeamDetailsDto {
        team_id: "arsenal".to_string(),
        display_name: "Arsenal".to_string(),
        skill_budget: Some(500),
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
            tasks: sample_tasks_dto(),
        }],
    }
}

fn sample_tasks_service() -> PlayerTasks {
    PlayerTasks {
        i_have_ball: Task::Templated {
            template_id: "press_or_attack".to_string(),
            params: BTreeMap::from([("press_count".to_string(), "5".to_string())]),
        },
        ball_is_free: Task::InlineCode {
            code: "decision: chase_ball".to_string(),
        },
        team_has_ball: Task::Templated {
            template_id: "run_to_attack".to_string(),
            params: BTreeMap::new(),
        },
        opponent_has_ball: Task::Templated {
            template_id: "press_or_defend".to_string(),
            params: BTreeMap::new(),
        },
        i_have_set_piece: Task::Templated {
            template_id: "set_piece_default_kick".to_string(),
            params: BTreeMap::new(),
        },
        team_has_set_piece: Task::InlineCode {
            code: "decision: run_to attack_position".to_string(),
        },
        opponent_has_set_piece: Task::InlineCode {
            code: "decision: run_to defence_position".to_string(),
        },
    }
}

#[test]
fn serializes_team_details_dto_with_exact_keys_and_tasks() {
    let dto = sample_team_dto();

    assert_eq!(
        serde_json::to_value(&dto).unwrap(),
        json!({
            "team_id": "arsenal",
            "display_name": "Arsenal",
            "skill_budget": 500,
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
                "tasks": sample_tasks_json(),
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
fn task_group_dto_serializes_lowercase() {
    for (group, expected) in [
        (TaskGroupDto::Play, "play"),
        (TaskGroupDto::SetPiece, "setpiece"),
    ] {
        assert_eq!(serde_json::to_value(group).unwrap(), json!(expected));
        assert_eq!(
            serde_json::from_value::<TaskGroupDto>(json!(expected)).unwrap(),
            group
        );
    }
    assert_eq!(TaskGroupDto::from(TaskGroup::Play), TaskGroupDto::Play);
    assert_eq!(
        TaskGroupDto::from(TaskGroup::SetPiece),
        TaskGroupDto::SetPiece
    );
    assert_eq!(TaskGroup::from(TaskGroupDto::Play), TaskGroup::Play);
    assert_eq!(TaskGroup::from(TaskGroupDto::SetPiece), TaskGroup::SetPiece);
}

#[test]
fn task_dto_round_trips_both_variants_and_converts_to_service_task() {
    let cases = [
        (
            TaskDto::Template {
                template_id: "press_or_attack".to_string(),
                params: BTreeMap::from([("press_count".to_string(), "5".to_string())]),
            },
            json!({
                "kind": "template",
                "template_id": "press_or_attack",
                "params": { "press_count": "5" },
            }),
        ),
        (
            TaskDto::Code {
                code: "decision: stop".to_string(),
            },
            json!({ "kind": "code", "code": "decision: stop" }),
        ),
    ];

    for (dto, wire) in cases {
        assert_eq!(serde_json::to_value(&dto).unwrap(), wire);
        assert_eq!(serde_json::from_value::<TaskDto>(wire).unwrap(), dto);
        let service: Task = dto.clone().into();
        assert_eq!(TaskDto::from(service), dto);
    }
}

#[test]
fn player_tasks_dto_serializes_and_round_trips_through_service_tasks() {
    let dto = sample_tasks_dto();
    let wire = serde_json::to_value(&dto).unwrap();
    assert_eq!(wire, sample_tasks_json());
    assert_eq!(serde_json::from_value::<PlayerTasksDto>(wire).unwrap(), dto);

    let service = sample_tasks_service();
    assert_eq!(PlayerTasksDto::from(service.clone()), dto);
    assert_eq!(PlayerTasks::from(dto), service);
}

#[test]
fn task_template_dto_uses_expected_wire_shape_and_converts() {
    let service = TaskTemplate {
        id: "press_or_attack".to_string(),
        name: "Press or attack".to_string(),
        group: TaskGroup::Play,
        description: "If {let press_count = 3} closest.".to_string(),
        code: "decision: chase_ball".to_string(),
    };
    let dto = TaskTemplateDto::from(service.clone());
    let wire = json!({
        "id": "press_or_attack",
        "name": "Press or attack",
        "group": "play",
        "description": "If {let press_count = 3} closest.",
        "code": "decision: chase_ball",
    });

    assert_eq!(serde_json::to_value(&dto).unwrap(), wire);
    assert_eq!(
        serde_json::from_value::<TaskTemplateDto>(wire).unwrap(),
        dto
    );
}

#[test]
fn check_task_code_request_dto_uses_expected_wire_shape() {
    let dto = CheckTaskCodeRequestDto {
        code: "decision: stop".to_string(),
        player_number: Some(1),
    };
    let wire = json!({
        "code": "decision: stop",
        "player_number": 1,
    });

    assert_eq!(serde_json::to_value(&dto).unwrap(), wire);
    assert_eq!(
        serde_json::from_value::<CheckTaskCodeRequestDto>(wire).unwrap(),
        dto
    );
    assert_eq!(
        CheckTaskCodeRequest::from(dto),
        CheckTaskCodeRequest {
            code: "decision: stop".to_string(),
            player_number: Some(1),
        }
    );

    let no_player = CheckTaskCodeRequestDto {
        code: String::new(),
        player_number: None,
    };
    let wire = serde_json::to_value(&no_player).unwrap();
    assert_eq!(wire, json!({ "code": "", "player_number": null }));
}

#[test]
fn check_task_code_result_dto_serializes_errors_and_warnings_without_location() {
    let dto = CheckTaskCodeResultDto {
        errors: vec![CodeDiagnosticDto {
            severity: DiagnosticSeverityDto::Error,
            line: 2,
            col: 5,
            message: "error at 2:5: unknown identifier `x`".to_string(),
        }],
        warnings: vec![CodeDiagnosticDto {
            severity: DiagnosticSeverityDto::Warning,
            line: 1,
            col: 1,
            message: "warning at 1:1: unused variable `x`".to_string(),
        }],
    };

    let wire = serde_json::to_value(&dto).unwrap();
    assert_eq!(
        wire,
        json!({
            "errors": [{
                "severity": "error",
                "line": 2,
                "col": 5,
                "message": "error at 2:5: unknown identifier `x`",
            }],
            "warnings": [{
                "severity": "warning",
                "line": 1,
                "col": 1,
                "message": "warning at 1:1: unused variable `x`",
            }],
        })
    );
    assert_eq!(
        serde_json::from_value::<CheckTaskCodeResultDto>(wire).unwrap(),
        dto
    );

    let service = CheckTaskCodeResult {
        errors: vec![CodeDiagnostic {
            severity: DiagnosticSeverity::Error,
            line: 2,
            col: 5,
            message: "error at 2:5: unknown identifier `x`".to_string(),
        }],
        warnings: vec![CodeDiagnostic {
            severity: DiagnosticSeverity::Warning,
            line: 1,
            col: 1,
            message: "warning at 1:1: unused variable `x`".to_string(),
        }],
    };
    assert_eq!(CheckTaskCodeResultDto::from(service), dto);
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
fn team_details_dto_converts_to_and_from_service_details() {
    let dto = sample_team_dto();
    let service = TeamDetails {
        team_id: "arsenal".to_string(),
        display_name: "Arsenal".to_string(),
        skill_budget: Some(500),
        players: vec![TeamPlayer {
            number: 1,
            name: "Keeper".to_string(),
            static_attributes: PlayerStaticAttributes {
                reaction_rate: 80,
                speed_rate: 50,
                tackle_rate: 40,
                shot_power: 30,
                shot_accuracy: 20,
            },
            play_positions: [("basic".to_string(), "K1".to_string())].into(),
            set_piece_positions: [("kick off own".to_string(), "on_ball".to_string())].into(),
            tasks: sample_tasks_service(),
        }],
    };

    assert_eq!(TeamDetailsDto::from(service), dto);
    assert_eq!(TeamDetails::from(dto.clone()), {
        let mut reloaded = TeamDetails {
            team_id: "arsenal".to_string(),
            display_name: "Arsenal".to_string(),
            skill_budget: Some(500),
            players: vec![TeamPlayer {
                number: 1,
                name: "Keeper".to_string(),
                static_attributes: PlayerStaticAttributes {
                    reaction_rate: 80,
                    speed_rate: 50,
                    tackle_rate: 40,
                    shot_power: 30,
                    shot_accuracy: 20,
                },
                play_positions: [("basic".to_string(), "K1".to_string())].into(),
                set_piece_positions: [("kick off own".to_string(), "on_ball".to_string())].into(),
                tasks: sample_tasks_service(),
            }],
        };
        assert_eq!(TeamDetailsDto::from(reloaded.clone()), dto);
        reloaded.team_id = "arsenal".to_string();
        reloaded
    });
}

#[test]
fn check_template_request_dto_round_trips_and_converts() {
    let dto = CheckTemplateRequestDto {
        description: "Press within {let press_count = 3}.".to_string(),
        code: "decision: chase_ball".to_string(),
    };
    let wire = json!({
        "description": "Press within {let press_count = 3}.",
        "code": "decision: chase_ball",
    });

    assert_eq!(serde_json::to_value(&dto).unwrap(), wire);
    assert_eq!(
        serde_json::from_value::<CheckTemplateRequestDto>(wire).unwrap(),
        dto
    );
    assert_eq!(
        CheckTemplateRequest::from(dto),
        CheckTemplateRequest {
            description: "Press within {let press_count = 3}.".to_string(),
            code: "decision: chase_ball".to_string(),
        }
    );
}

#[test]
fn check_template_result_dto_round_trips_and_converts() {
    let dto = CheckTemplateResultDto {
        errors: vec![CodeDiagnosticDto {
            severity: DiagnosticSeverityDto::Error,
            line: 0,
            col: 0,
            message: "error at 0:0: unknown identifier `x`".to_string(),
        }],
        warnings: vec![CodeDiagnosticDto {
            severity: DiagnosticSeverityDto::Warning,
            line: 2,
            col: 5,
            message: "warning at 2:5: unused variable `y`".to_string(),
        }],
    };
    let wire = json!({
        "errors": [{
            "severity": "error",
            "line": 0,
            "col": 0,
            "message": "error at 0:0: unknown identifier `x`",
        }],
        "warnings": [{
            "severity": "warning",
            "line": 2,
            "col": 5,
            "message": "warning at 2:5: unused variable `y`",
        }],
    });

    assert_eq!(serde_json::to_value(&dto).unwrap(), wire);
    assert_eq!(
        serde_json::from_value::<CheckTemplateResultDto>(wire).unwrap(),
        dto
    );

    let service = CheckTemplateResult {
        errors: vec![CodeDiagnostic {
            severity: DiagnosticSeverity::Error,
            line: 0,
            col: 0,
            message: "error at 0:0: unknown identifier `x`".to_string(),
        }],
        warnings: vec![CodeDiagnostic {
            severity: DiagnosticSeverity::Warning,
            line: 2,
            col: 5,
            message: "warning at 2:5: unused variable `y`".to_string(),
        }],
    };
    assert_eq!(CheckTemplateResultDto::from(service), dto);
}

#[test]
fn save_template_request_dto_round_trips_and_converts() {
    let dto = SaveTemplateRequestDto {
        id: Some("press_or_attack".to_string()),
        name: "Press or attack".to_string(),
        group: TaskGroupDto::SetPiece,
        description: "Description".to_string(),
        code: "decision: chase_ball".to_string(),
    };
    let wire = json!({
        "id": "press_or_attack",
        "name": "Press or attack",
        "group": "setpiece",
        "description": "Description",
        "code": "decision: chase_ball",
    });

    assert_eq!(serde_json::to_value(&dto).unwrap(), wire);
    assert_eq!(
        serde_json::from_value::<SaveTemplateRequestDto>(wire).unwrap(),
        dto
    );
    assert_eq!(
        SaveTemplateRequest::from(dto),
        SaveTemplateRequest {
            id: Some("press_or_attack".to_string()),
            name: "Press or attack".to_string(),
            group: TaskGroup::SetPiece,
            description: "Description".to_string(),
            code: "decision: chase_ball".to_string(),
        }
    );

    let create = SaveTemplateRequestDto {
        id: None,
        name: "New".to_string(),
        group: TaskGroupDto::Play,
        description: String::new(),
        code: String::new(),
    };
    let wire = serde_json::to_value(&create).unwrap();
    assert_eq!(
        wire,
        json!({
            "id": null,
            "name": "New",
            "group": "play",
            "description": "",
            "code": "",
        })
    );
    assert_eq!(
        SaveTemplateRequest::from(create),
        SaveTemplateRequest {
            id: None,
            name: "New".to_string(),
            group: TaskGroup::Play,
            description: String::new(),
            code: String::new(),
        }
    );
}
