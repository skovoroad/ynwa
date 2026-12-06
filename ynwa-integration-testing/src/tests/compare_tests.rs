use std::collections::HashMap;

use super::*;
use crate::dto::{
    BallControlKindDto, BallStateDto, DecisionTargetDto, EventKindDto, JournalEntryPatternDto,
    NoneToken, PlayerPlacementDto, PlayerPositionDto, PlayerRefDto, PlayerRegionDto,
    PointOrNoneDto, ReasonOrNoneDto, SetupDto,
};
use ynwa_core::field::Field;
use ynwa_core::game::{
    BallDef, DecisionTarget, GameBuilder, PlayerDef, RefereeDef, ScriptingConfig,
    REGION_START_POSITION,
};
use ynwa_core::journal::JournalPlayerRef;
use ynwa_core::record::{Record, RecordFooter, RecordHeader};
use ynwa_core::region::GridCell;
use ynwa_core::{DefaultRngManager, RngConfig, Score};
use ynwa_football::statistics::{BallControlEvent, FOOTBALL_STAT_EVENT_KIND};

fn test_config(players: &[(Team, u32)]) -> GameConfig {
    let field = Field::from_meters(68.0, 104.615_38, 26, 40);
    let grid_dims = field.grid_dimensions();
    let defs = players
        .iter()
        .map(|&(team, number)| {
            let region = grid_dims
                .create_region(GridCell::new(1, 1).unwrap(), GridCell::new(2, 2).unwrap())
                .unwrap();
            PlayerDef::new(
                team,
                number,
                format!("Player {team:?}{number}"),
                String::new(),
                HashMap::from([(REGION_START_POSITION.to_string(), region)]),
            )
        })
        .collect();
    GameConfig {
        field,
        players: defs,
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: ScriptingConfig::empty(),
    }
}

fn test_state(players: &[(Team, u32)]) -> (GameConfig, GameState) {
    let config = test_config(players);
    let game = GameBuilder::new(
        config.clone(),
        Box::new(DefaultRngManager::new(RngConfig::new(0.0, Some(0)))),
    )
    .with_stage(GameStage::Play)
    .build();
    (config, game.state.clone())
}

fn test_outcome(config: &GameConfig, state: GameState, journal: Vec<JournalEntry>) -> RunOutcome {
    RunOutcome {
        record: Record {
            header: RecordHeader {
                config: config.clone(),
                initial_state: state.clone(),
                timestep: 0.1,
            },
            footer: RecordFooter {
                total_steps: 10,
                ..RecordFooter::default()
            },
            journal,
        },
        football_events: vec![],
        stop_reason: StopReason::Steps(10),
        steps: 10,
        final_state: state,
    }
}

fn entry(timestamp: f32, event: JournalEvent) -> JournalEntry {
    JournalEntry { timestamp, event }
}

fn football_entry(timestamp: f32, event: FootballEvent) -> JournalEntry {
    JournalEntry {
        timestamp,
        event: JournalEvent::External {
            kind: "football_event".to_string(),
            data: serde_json::to_value(event).unwrap(),
        },
    }
}

fn decision_assigned(player_index: usize, decision: Decision) -> JournalEvent {
    JournalEvent::DecisionAssigned {
        player_index,
        team: Team::A,
        number: 1,
        decision,
        reason: None,
    }
}

fn journal_diffs(
    expected: &[ExpectedEventDto],
    actual: &[JournalEntry],
    mode: JournalMatchDto,
    config: &GameConfig,
) -> Vec<String> {
    compare_journal(expected, actual, mode, config, 0.1).unwrap()
}

#[test]
fn exact_journal_match_passes() {
    let config = test_config(&[(Team::A, 9)]);
    let expected = vec![ExpectedEventDto::DecisionAssigned {
        player: Some(PlayerRefDto {
            team: Team::A,
            number: 9,
        }),
        decision: Some("Stop".to_string()),
        target: None,
        reason: Some(ReasonOrNoneDto::Reason("hold".to_string())),
        at: None,
    }];
    let actual = vec![entry(
        0.1,
        JournalEvent::DecisionAssigned {
            player_index: 0,
            team: Team::A,
            number: 9,
            decision: Decision::Stop,
            reason: Some("hold".to_string()),
        },
    )];

    let diffs = journal_diffs(&expected, &actual, JournalMatchDto::Exact, &config);

    assert!(diffs.is_empty(), "{diffs:?}");
}

#[test]
fn exact_journal_reports_length_and_field_mismatch() {
    let config = test_config(&[(Team::A, 9)]);
    let expected = vec![ExpectedEventDto::DecisionAssigned {
        player: Some(PlayerRefDto {
            team: Team::A,
            number: 9,
        }),
        decision: Some("Run".to_string()),
        target: None,
        reason: None,
        at: None,
    }];
    let actual = vec![
        entry(0.1, decision_assigned(0, Decision::Stop)),
        entry(0.2, JournalEvent::DecisionsReset),
    ];

    let diffs = journal_diffs(&expected, &actual, JournalMatchDto::Exact, &config);

    assert_eq!(diffs.len(), 2, "{diffs:?}");
    assert!(diffs[0].contains("journal length"), "{diffs:?}");
    assert!(diffs[1].contains("journal[0]"), "{diffs:?}");
}

#[test]
fn subsequence_skips_unlisted_events() {
    let config = test_config(&[(Team::A, 1)]);
    let expected = vec![ExpectedEventDto::StageChange {
        stage: Some(StageNameDto::Setup),
        setup_reason: Some("throw in".to_string()),
        at: None,
    }];
    let actual = vec![
        entry(0.1, JournalEvent::DecisionsReset),
        entry(
            0.2,
            JournalEvent::StageChange {
                stage: GameStage::Setup("throw in".to_string()),
            },
        ),
    ];

    let diffs = journal_diffs(&expected, &actual, JournalMatchDto::Subsequence, &config);

    assert!(diffs.is_empty(), "{diffs:?}");
}

#[test]
fn subsequence_skips_possession_contest() {
    let config = test_config(&[(Team::A, 1), (Team::B, 2)]);
    let expected = vec![ExpectedEventDto::DecisionsReset { at: None }];
    let actual = vec![
        entry(
            0.1,
            JournalEvent::PossessionContest {
                previous_owner: Some(JournalPlayerRef {
                    player_index: 0,
                    team: Team::A,
                    number: 1,
                }),
                candidates: vec![
                    JournalPlayerRef {
                        player_index: 0,
                        team: Team::A,
                        number: 1,
                    },
                    JournalPlayerRef {
                        player_index: 1,
                        team: Team::B,
                        number: 2,
                    },
                ],
                winner: JournalPlayerRef {
                    player_index: 1,
                    team: Team::B,
                    number: 2,
                },
            },
        ),
        entry(0.2, JournalEvent::DecisionsReset),
    ];

    let diffs = journal_diffs(&expected, &actual, JournalMatchDto::Subsequence, &config);

    assert!(diffs.is_empty(), "{diffs:?}");
}

#[test]
fn subsequence_reports_missing_event() {
    let config = test_config(&[(Team::A, 1)]);
    let expected = vec![ExpectedEventDto::DecisionsReset { at: None }];
    let actual = vec![entry(
        0.1,
        JournalEvent::StageChange {
            stage: GameStage::Play,
        },
    )];

    let diffs = journal_diffs(&expected, &actual, JournalMatchDto::Subsequence, &config);

    assert_eq!(diffs.len(), 1, "{diffs:?}");
    assert!(diffs[0].contains("not found"), "{diffs:?}");
}

#[test]
fn timestamp_is_checked_with_step_tolerance() {
    let config = test_config(&[(Team::A, 1)]);
    let expected = vec![ExpectedEventDto::DecisionsReset { at: Some(1.0) }];

    let close = vec![entry(1.05, JournalEvent::DecisionsReset)];
    assert!(journal_diffs(&expected, &close, JournalMatchDto::Exact, &config).is_empty());

    let far = vec![entry(1.2, JournalEvent::DecisionsReset)];
    assert_eq!(
        journal_diffs(&expected, &far, JournalMatchDto::Exact, &config).len(),
        1
    );
}

#[test]
fn football_event_matches_decoded_external_entry() {
    let config = test_config(&[(Team::A, 1)]);
    let expected = vec![ExpectedEventDto::FootballEvent {
        event: EventKindDto::Goal,
        team: Some(Team::B),
        at: None,
    }];

    let matching = vec![football_entry(0.3, FootballEvent::Goal(Team::B))];
    assert!(journal_diffs(&expected, &matching, JournalMatchDto::Exact, &config).is_empty());

    let mismatching = vec![football_entry(0.3, FootballEvent::Goal(Team::A))];
    assert_eq!(
        journal_diffs(&expected, &mismatching, JournalMatchDto::Exact, &config).len(),
        1
    );
}

#[test]
fn possession_change_resolves_player_reference() {
    let config = test_config(&[(Team::A, 1), (Team::B, 2)]);
    let expected = vec![ExpectedEventDto::PossessionChange {
        possessed_by: Some(BallOwnerDto::Player(PlayerRefDto {
            team: Team::B,
            number: 2,
        })),
        last_possessing_team: Some(TeamOrNoneDto::None(NoneToken)),
        at: None,
    }];
    let actual = vec![entry(
        0.1,
        JournalEvent::PossessionChange {
            possessed_by: Some(1),
            possessed_by_team: Some(Team::B),
            possessed_by_number: Some(2),
            last_possessing_team: None,
        },
    )];

    let diffs = journal_diffs(&expected, &actual, JournalMatchDto::Exact, &config);

    assert!(diffs.is_empty(), "{diffs:?}");
}

#[test]
fn kick_outcome_checks_velocity_with_tolerance() {
    let config = test_config(&[(Team::A, 9)]);
    let expected = vec![ExpectedEventDto::KickOutcome {
        player: Some(PlayerRefDto {
            team: Team::A,
            number: 9,
        }),
        ball_velocity: Some(Velocity3D::from_meters_per_second(1.0, 0.0, 2.0)),
        at: None,
    }];
    let actual = vec![entry(
        0.1,
        JournalEvent::KickOutcome {
            player_index: 0,
            team: Team::A,
            number: 9,
            ball_velocity: Velocity3D::from_meters_per_second(1.0 + TOLERANCE / 2.0, 0.0, 2.0),
        },
    )];

    let diffs = journal_diffs(&expected, &actual, JournalMatchDto::Exact, &config);

    assert!(diffs.is_empty(), "{diffs:?}");
}

#[test]
fn stage_change_matches_play() {
    let config = test_config(&[(Team::A, 1)]);
    let cases = [
        (StageNameDto::Play, GameStage::Play, true),
        (
            StageNameDto::Play,
            GameStage::Setup("corner".to_string()),
            false,
        ),
    ];

    for (dto, stage, expected_match) in cases {
        let expected = vec![ExpectedEventDto::StageChange {
            stage: Some(dto),
            setup_reason: None,
            at: None,
        }];
        let actual = vec![entry(
            0.1,
            JournalEvent::StageChange {
                stage: stage.clone(),
            },
        )];

        let diffs = journal_diffs(&expected, &actual, JournalMatchDto::Exact, &config);
        assert_eq!(diffs.is_empty(), expected_match, "{dto:?} vs {stage:?}");
    }
}

#[test]
fn unknown_player_reference_is_a_hard_error() {
    let config = test_config(&[(Team::A, 1)]);
    let expected = vec![ExpectedEventDto::DecisionAssigned {
        player: Some(PlayerRefDto {
            team: Team::B,
            number: 5,
        }),
        decision: None,
        target: None,
        reason: None,
        at: None,
    }];
    let actual = vec![entry(0.1, decision_assigned(0, Decision::Stop))];

    let result = compare_journal(&expected, &actual, JournalMatchDto::Exact, &config, 0.1);

    assert!(result.is_err());
}

#[test]
fn stop_matches_reason_and_step_count() {
    let config = test_config(&[]);
    let expected = StopExpectationDto::Steps { steps: 7 };

    let diffs = compare_stop(&expected, &StopReason::Steps(7), 7, &config).unwrap();
    assert!(diffs.is_empty(), "{diffs:?}");

    let diffs = compare_stop(&expected, &StopReason::Steps(7), 8, &config).unwrap();
    assert_eq!(diffs.len(), 1, "{diffs:?}");
    assert!(diffs[0].contains("steps"), "{diffs:?}");
}

#[test]
fn stop_event_matches_with_optional_steps() {
    let config = test_config(&[]);
    let expected = StopExpectationDto::Event {
        event: EventKindDto::Goal,
        team: Some(Team::B),
        steps: Some(15),
    };

    let diffs = compare_stop(
        &expected,
        &StopReason::Event(EventMatcher::Goal {
            team: Some(Team::B),
        }),
        15,
        &config,
    )
    .unwrap();
    assert!(diffs.is_empty(), "{diffs:?}");

    let diffs = compare_stop(
        &expected,
        &StopReason::Event(EventMatcher::Goal {
            team: Some(Team::A),
        }),
        15,
        &config,
    )
    .unwrap();
    assert_eq!(diffs.len(), 1, "{diffs:?}");
}

#[test]
fn stop_journal_matches_the_terminating_event() {
    let config = test_config(&[(Team::A, 9)]);
    let expected = StopExpectationDto::Journal(
        JournalEntryPatternDto::DecisionAssigned {
            player: Some(PlayerRefDto {
                team: Team::A,
                number: 9,
            }),
            decision: Some("Stop".to_string()),
            target: None,
            reason: None,
            at: None,
        }
        .try_into()
        .unwrap(),
    );

    let diffs = compare_stop(
        &expected,
        &StopReason::Journal(entry(0.4, decision_assigned(0, Decision::Stop))),
        4,
        &config,
    )
    .unwrap();
    assert!(diffs.is_empty(), "{diffs:?}");

    let diffs = compare_stop(
        &expected,
        &StopReason::Journal(entry(
            0.4,
            decision_assigned(
                0,
                Decision::Run(DecisionTarget::Point(Point3D::from_meters(1.0, 0.0, 2.0))),
            ),
        )),
        4,
        &config,
    )
    .unwrap();
    assert_eq!(diffs.len(), 1, "{diffs:?}");
}

#[test]
fn stop_stage_and_time_are_compared() {
    let config = test_config(&[]);
    let stage = StopExpectationDto::Stage {
        stage: StageNameDto::Setup,
        setup_reason: Some("throw in".to_string()),
        steps: None,
    };
    let diffs = compare_stop(
        &stage,
        &StopReason::Stage(StageMatcher::Setup {
            reason: Some("throw in".to_string()),
        }),
        3,
        &config,
    )
    .unwrap();
    assert!(diffs.is_empty(), "{diffs:?}");

    let time = StopExpectationDto::Time {
        time: 2.5,
        steps: None,
    };
    let diffs = compare_stop(&time, &StopReason::Time(2.5), 25, &config).unwrap();
    assert!(diffs.is_empty(), "{diffs:?}");
}

#[test]
fn final_state_checks_stage_score_ball_and_players() {
    let (config, mut state) = test_state(&[(Team::A, 9), (Team::B, 4)]);
    state.stage = GameStage::Play;
    state
        .team_stats
        .get_mut(&Team::A)
        .unwrap()
        .set("score", 2.0);
    state.ball_state.position = Point3D::from_meters(34.0, 0.0, 10.0);
    state.ball_state.possessed_by = Some(0);
    state.ball_state.last_possessing_team = Some(Team::A);
    state.player_states[0].position = Point3D::from_meters(1.0, 0.0, 2.0);

    let expected = ExpectedFinalStateDto {
        stage: Some(StageNameDto::Play),
        setup_reason: None,
        ball: Some(BallStateDto {
            position: Some(Point3D::from_meters(34.0, 0.0, 10.0)),
            velocity: None,
            possessed_by: Some(BallOwnerDto::Player(PlayerRefDto {
                team: Team::A,
                number: 9,
            })),
            last_possessing_team: Some(TeamOrNoneDto::Team(Team::A)),
        }),
        setup: None,
        players: vec![PlayerPlacementDto::Position(PlayerPositionDto {
            team: Team::A,
            number: 9,
            position: Point3D::from_meters(1.0, 0.0, 2.0),
        })],
        score: Some(Score { a: 2, b: 0 }),
    };

    let diffs = compare_final_state(&expected, &state, &config).unwrap();

    assert!(diffs.is_empty(), "{diffs:?}");
}

fn region_expectation(region: &str) -> ExpectedFinalStateDto {
    ExpectedFinalStateDto {
        players: vec![PlayerPlacementDto::Region(PlayerRegionDto {
            team: Team::A,
            number: 9,
            region: region.to_string(),
        })],
        ..ExpectedFinalStateDto::default()
    }
}

#[test]
fn final_state_player_region_checks_containment() {
    let (config, mut state) = test_state(&[(Team::A, 9)]);

    state.player_states[0].position = Point3D::from_meters(1.0, 0.0, 1.0);
    let diffs = compare_final_state(&region_expectation("A1:B2"), &state, &config).unwrap();
    assert!(diffs.is_empty(), "{diffs:?}");

    state.player_states[0].position = Point3D::from_meters(10.0, 0.0, 1.0);
    let diffs = compare_final_state(&region_expectation("A1:B2"), &state, &config).unwrap();
    assert_eq!(diffs.len(), 1, "{diffs:?}");
    assert!(diffs[0].contains("region"), "{diffs:?}");
}

#[test]
fn final_state_player_region_ignores_height() {
    let (config, mut state) = test_state(&[(Team::A, 9)]);
    state.player_states[0].position = Point3D::from_meters(1.0, 10.0, 1.0);

    let diffs = compare_final_state(&region_expectation("A1:B2"), &state, &config).unwrap();

    assert!(diffs.is_empty(), "{diffs:?}");
}

#[test]
fn final_state_player_rejects_invalid_region_notation() {
    let (config, state) = test_state(&[(Team::A, 9)]);

    assert!(compare_final_state(&region_expectation("not a region"), &state, &config).is_err());
}

#[test]
fn final_state_reports_mismatches() {
    let (config, mut state) = test_state(&[(Team::A, 9)]);
    state.stage = GameStage::Setup("corner".to_string());
    state.ball_state.position = Point3D::from_meters(0.0, 0.0, 0.0);
    state.ball_state.possessed_by = Some(0);

    let expected = ExpectedFinalStateDto {
        stage: Some(StageNameDto::Play),
        setup_reason: None,
        ball: Some(BallStateDto {
            position: Some(Point3D::from_meters(5.0, 0.0, 5.0)),
            velocity: None,
            possessed_by: Some(BallOwnerDto::Free(NoneToken)),
            last_possessing_team: None,
        }),
        setup: None,
        players: vec![],
        score: Some(Score { a: 1, b: 0 }),
    };

    let diffs = compare_final_state(&expected, &state, &config).unwrap();

    assert!(diffs.iter().any(|diff| diff.contains("stage")), "{diffs:?}");
    assert!(diffs.iter().any(|diff| diff.contains("score")), "{diffs:?}");
    assert!(
        diffs.iter().any(|diff| diff.contains("ball.position")),
        "{diffs:?}"
    );
    assert!(
        diffs.iter().any(|diff| diff.contains("possessed_by")),
        "{diffs:?}"
    );
}

#[test]
fn final_state_checks_setup_restart() {
    let (config, mut state) = test_state(&[(Team::A, 9)]);
    state.restart_position = Some(Point3D::from_meters(1.0, 0.0, 2.0));
    state.restart_team = Some(Team::B);

    let expected = ExpectedFinalStateDto {
        stage: None,
        setup_reason: None,
        ball: None,
        setup: Some(SetupDto {
            restart_position: Some(PointOrNoneDto::Point(Point3D::from_meters(1.0, 0.0, 2.0))),
            restart_team: Some(TeamOrNoneDto::Team(Team::B)),
        }),
        players: vec![],
        score: None,
    };

    let diffs = compare_final_state(&expected, &state, &config).unwrap();

    assert!(diffs.is_empty(), "{diffs:?}");
}

#[test]
fn compare_outcome_without_expectations_passes() {
    let (config, state) = test_state(&[(Team::A, 9)]);
    let outcome = test_outcome(&config, state, vec![]);

    let diffs = compare_outcome(&outcome, &ExpectDto::default(), None, &config, 0.1).unwrap();

    assert!(diffs.is_empty(), "{diffs:?}");
}

#[test]
fn empty_journal_expectation_is_not_checked() {
    let (config, state) = test_state(&[(Team::A, 9)]);
    let outcome = test_outcome(
        &config,
        state,
        vec![entry(0.1, JournalEvent::DecisionsReset)],
    );

    let diffs = compare_outcome(&outcome, &ExpectDto::default(), None, &config, 0.1).unwrap();

    assert!(diffs.is_empty(), "{diffs:?}");
}

#[test]
fn journal_restart_set_and_stat_update_match() {
    let config = test_config(&[(Team::A, 9)]);
    let expected = vec![
        ExpectedEventDto::RestartSet {
            position: Some(PointOrNoneDto::Point(Point3D::from_meters(1.0, 0.0, 2.0))),
            team: Some(TeamOrNoneDto::Team(Team::A)),
            at: None,
        },
        ExpectedEventDto::StatUpdate {
            team: Some(Team::A),
            key: Some("score".to_string()),
            delta: Some(1.0),
            at: None,
        },
    ];
    let actual = vec![
        entry(
            0.1,
            JournalEvent::RestartSet {
                restart_position: Some(Point3D::from_meters(1.0, 0.0, 2.0)),
                restart_team: Some(Team::A),
            },
        ),
        entry(
            0.2,
            JournalEvent::StatUpdate {
                team: Team::A,
                key: "score".to_string(),
                delta: 1.0 + TOLERANCE as f64 / 2.0,
            },
        ),
    ];

    let diffs = journal_diffs(&expected, &actual, JournalMatchDto::Exact, &config);

    assert!(diffs.is_empty(), "{diffs:?}");
}

#[test]
fn journal_matches_every_decision_kind() {
    let config = test_config(&[(Team::A, 1)]);
    let cases = [
        (
            "Run",
            Decision::Run(DecisionTarget::Point(Point3D::from_meters(1.0, 0.0, 1.0))),
        ),
        ("Stop", Decision::Stop),
        (
            "Kick",
            Decision::Kick {
                target: Point3D::from_meters(2.0, 0.0, 2.0),
                speed: 17.0,
            },
        ),
    ];

    for (kind, decision) in cases {
        let expected = vec![ExpectedEventDto::DecisionAssigned {
            player: None,
            decision: Some(kind.to_string()),
            target: None,
            reason: None,
            at: None,
        }];
        let actual = vec![entry(0.1, decision_assigned(0, decision))];

        assert!(
            journal_diffs(&expected, &actual, JournalMatchDto::Exact, &config).is_empty(),
            "{kind} must match"
        );
    }
}

#[test]
fn stage_change_without_stage_matches_any_target() {
    let config = test_config(&[(Team::A, 1)]);
    let expected = vec![ExpectedEventDto::StageChange {
        stage: None,
        setup_reason: None,
        at: None,
    }];

    for stage in [GameStage::Play, GameStage::Setup("corner".to_string())] {
        let actual = vec![entry(0.1, JournalEvent::StageChange { stage })];

        assert!(
            journal_diffs(&expected, &actual, JournalMatchDto::Exact, &config).is_empty(),
            "any stage must match"
        );
    }
}

#[test]
fn stage_change_without_stage_but_with_reason_requires_setup() {
    let config = test_config(&[(Team::A, 1)]);
    let expected = vec![ExpectedEventDto::StageChange {
        stage: None,
        setup_reason: Some("throw in".to_string()),
        at: None,
    }];

    let matching = vec![entry(
        0.1,
        JournalEvent::StageChange {
            stage: GameStage::Setup("throw in".to_string()),
        },
    )];
    assert!(journal_diffs(&expected, &matching, JournalMatchDto::Exact, &config).is_empty());

    let other_reason = vec![entry(
        0.1,
        JournalEvent::StageChange {
            stage: GameStage::Setup("corner".to_string()),
        },
    )];
    assert_eq!(
        journal_diffs(&expected, &other_reason, JournalMatchDto::Exact, &config).len(),
        1
    );
}

#[test]
fn journal_reports_reason_mismatch() {
    let config = test_config(&[(Team::A, 1)]);
    let expected = vec![ExpectedEventDto::DecisionAssigned {
        player: None,
        decision: None,
        target: None,
        reason: Some(ReasonOrNoneDto::Reason("hold".to_string())),
        at: None,
    }];
    let actual = vec![entry(
        0.1,
        JournalEvent::DecisionAssigned {
            player_index: 0,
            team: Team::A,
            number: 1,
            decision: Decision::Stop,
            reason: Some("run".to_string()),
        },
    )];

    assert_eq!(
        journal_diffs(&expected, &actual, JournalMatchDto::Exact, &config).len(),
        1
    );
}

#[test]
fn stop_stage_matches_target_stage() {
    let config = test_config(&[]);
    let play = StopExpectationDto::Stage {
        stage: StageNameDto::Play,
        setup_reason: None,
        steps: None,
    };
    assert!(
        compare_stop(&play, &StopReason::Stage(StageMatcher::Play), 1, &config)
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        compare_stop(
            &play,
            &StopReason::Stage(StageMatcher::Setup { reason: None }),
            1,
            &config
        )
        .unwrap()
        .len(),
        1
    );

    let setup = StopExpectationDto::Stage {
        stage: StageNameDto::Setup,
        setup_reason: Some("throw in".to_string()),
        steps: Some(3),
    };
    assert!(compare_stop(
        &setup,
        &StopReason::Stage(StageMatcher::Setup {
            reason: Some("throw in".to_string()),
        }),
        3,
        &config,
    )
    .unwrap()
    .is_empty());
    assert_eq!(
        compare_stop(
            &setup,
            &StopReason::Stage(StageMatcher::Setup {
                reason: Some("corner".to_string()),
            }),
            3,
            &config,
        )
        .unwrap()
        .len(),
        1
    );
}

#[test]
fn final_state_checks_ball_velocity() {
    let (config, mut state) = test_state(&[(Team::A, 9)]);
    state.ball_state.velocity = Velocity3D::from_meters_per_second(1.0, 0.0, 2.0);

    let expected = ExpectedFinalStateDto {
        ball: Some(BallStateDto {
            velocity: Some(Velocity3D::from_meters_per_second(1.0, 0.0, 2.0)),
            ..BallStateDto::default()
        }),
        ..ExpectedFinalStateDto::default()
    };

    assert!(compare_final_state(&expected, &state, &config)
        .unwrap()
        .is_empty());
}

#[test]
fn final_state_reports_setup_restart_mismatch() {
    let (config, mut state) = test_state(&[(Team::A, 9)]);
    state.restart_position = Some(Point3D::from_meters(1.0, 0.0, 2.0));
    state.restart_team = None;

    let expected = ExpectedFinalStateDto {
        setup: Some(SetupDto {
            restart_position: Some(PointOrNoneDto::Point(Point3D::from_meters(9.0, 0.0, 9.0))),
            restart_team: Some(TeamOrNoneDto::Team(Team::B)),
        }),
        ..ExpectedFinalStateDto::default()
    };

    let diffs = compare_final_state(&expected, &state, &config).unwrap();

    assert!(
        diffs.iter().any(|diff| diff.contains("restart_position")),
        "{diffs:?}"
    );
    assert!(
        diffs.iter().any(|diff| diff.contains("restart_team")),
        "{diffs:?}"
    );
}

#[test]
fn final_state_checks_setup_reason_without_stage() {
    let (config, mut state) = test_state(&[(Team::A, 9)]);
    state.stage = GameStage::Setup("throw in".to_string());

    let matching = ExpectedFinalStateDto {
        setup_reason: Some("throw in".to_string()),
        ..ExpectedFinalStateDto::default()
    };
    assert!(compare_final_state(&matching, &state, &config)
        .unwrap()
        .is_empty());

    let wrong = ExpectedFinalStateDto {
        setup_reason: Some("corner".to_string()),
        ..ExpectedFinalStateDto::default()
    };
    assert_eq!(
        compare_final_state(&wrong, &state, &config).unwrap().len(),
        1
    );
}

#[test]
fn stat_update_reports_team_mismatch() {
    let config = test_config(&[(Team::A, 9)]);
    let expected = vec![ExpectedEventDto::StatUpdate {
        team: Some(Team::B),
        key: Some("score".to_string()),
        delta: Some(1.0),
        at: None,
    }];
    let actual = vec![entry(
        0.1,
        JournalEvent::StatUpdate {
            team: Team::A,
            key: "score".to_string(),
            delta: 1.0,
        },
    )];

    let diffs = journal_diffs(&expected, &actual, JournalMatchDto::Exact, &config);

    assert_eq!(diffs.len(), 1, "{diffs:?}");
}

#[test]
fn stat_update_reports_key_mismatch() {
    let config = test_config(&[(Team::A, 9)]);
    let expected = vec![ExpectedEventDto::StatUpdate {
        team: Some(Team::A),
        key: Some("passes".to_string()),
        delta: Some(1.0),
        at: None,
    }];
    let actual = vec![entry(
        0.1,
        JournalEvent::StatUpdate {
            team: Team::A,
            key: "score".to_string(),
            delta: 1.0,
        },
    )];

    let diffs = journal_diffs(&expected, &actual, JournalMatchDto::Exact, &config);

    assert_eq!(diffs.len(), 1, "{diffs:?}");
}

#[test]
fn stat_update_reports_delta_outside_tolerance() {
    let config = test_config(&[(Team::A, 9)]);
    let expected = vec![ExpectedEventDto::StatUpdate {
        team: Some(Team::A),
        key: Some("score".to_string()),
        delta: Some(1.0),
        at: None,
    }];
    let actual = vec![entry(
        0.1,
        JournalEvent::StatUpdate {
            team: Team::A,
            key: "score".to_string(),
            delta: 1.0 + 2.0 * TOLERANCE as f64,
        },
    )];

    let diffs = journal_diffs(&expected, &actual, JournalMatchDto::Exact, &config);

    assert_eq!(diffs.len(), 1, "{diffs:?}");
}

#[test]
fn kick_outcome_reports_velocity_outside_tolerance() {
    let config = test_config(&[(Team::A, 9)]);
    let expected = vec![ExpectedEventDto::KickOutcome {
        player: Some(PlayerRefDto {
            team: Team::A,
            number: 9,
        }),
        ball_velocity: Some(Velocity3D::from_meters_per_second(1.0, 0.0, 2.0)),
        at: None,
    }];
    let actual = vec![entry(
        0.1,
        JournalEvent::KickOutcome {
            player_index: 0,
            team: Team::A,
            number: 9,
            ball_velocity: Velocity3D::from_meters_per_second(1.0 + 2.0 * TOLERANCE, 0.0, 2.0),
        },
    )];

    let diffs = journal_diffs(&expected, &actual, JournalMatchDto::Exact, &config);

    assert_eq!(diffs.len(), 1, "{diffs:?}");
}

#[test]
fn restart_set_reports_position_mismatch() {
    let config = test_config(&[(Team::A, 9)]);
    let expected = vec![ExpectedEventDto::RestartSet {
        position: Some(PointOrNoneDto::Point(Point3D::from_meters(1.0, 0.0, 2.0))),
        team: Some(TeamOrNoneDto::Team(Team::A)),
        at: None,
    }];
    let actual = vec![entry(
        0.1,
        JournalEvent::RestartSet {
            restart_position: Some(Point3D::from_meters(5.0, 0.0, 5.0)),
            restart_team: Some(Team::A),
        },
    )];

    let diffs = journal_diffs(&expected, &actual, JournalMatchDto::Exact, &config);

    assert_eq!(diffs.len(), 1, "{diffs:?}");
}

#[test]
fn subsequence_matches_multiple_events_in_order() {
    let config = test_config(&[(Team::A, 1)]);
    let expected = vec![
        ExpectedEventDto::DecisionsReset { at: None },
        ExpectedEventDto::StageChange {
            stage: Some(StageNameDto::Setup),
            setup_reason: Some("corner".to_string()),
            at: None,
        },
    ];
    let actual = vec![
        entry(0.1, decision_assigned(0, Decision::Stop)),
        entry(0.2, JournalEvent::DecisionsReset),
        entry(
            0.3,
            JournalEvent::StageChange {
                stage: GameStage::Setup("corner".to_string()),
            },
        ),
    ];

    let diffs = journal_diffs(&expected, &actual, JournalMatchDto::Subsequence, &config);

    assert!(diffs.is_empty(), "{diffs:?}");
}

#[test]
fn subsequence_does_not_reuse_a_matched_entry() {
    let config = test_config(&[(Team::A, 1)]);
    let expected = vec![
        ExpectedEventDto::DecisionsReset { at: None },
        ExpectedEventDto::DecisionsReset { at: None },
    ];
    let actual = vec![entry(0.1, JournalEvent::DecisionsReset)];

    let diffs = journal_diffs(&expected, &actual, JournalMatchDto::Subsequence, &config);

    assert_eq!(diffs.len(), 1, "{diffs:?}");
    assert!(diffs[0].contains("not found"), "{diffs:?}");
}

fn decision_with_target(target: DecisionTargetDto) -> ExpectedEventDto {
    ExpectedEventDto::DecisionAssigned {
        player: None,
        decision: None,
        target: Some(target),
        reason: None,
        at: None,
    }
}

#[test]
fn decision_target_matches_every_variant() {
    let config = test_config(&[(Team::A, 1)]);
    let grid_dims = config.field.grid_dimensions();
    let point = Point3D::from_meters(1.0, 0.0, 2.0);
    let cell = GridCell::new(3, 4).unwrap();
    let region = grid_dims
        .create_region(GridCell::new(1, 1).unwrap(), GridCell::new(2, 2).unwrap())
        .unwrap();

    let cases = [
        (
            "point run",
            DecisionTargetDto::Point { point },
            Decision::Run(DecisionTarget::Point(point)),
            true,
        ),
        (
            "point kick",
            DecisionTargetDto::Point { point },
            Decision::Kick {
                target: point,
                speed: 17.0,
            },
            true,
        ),
        (
            "cell",
            DecisionTargetDto::Cell {
                cell: "C4".to_string(),
            },
            Decision::Run(DecisionTarget::GridCell(cell)),
            true,
        ),
        (
            "region",
            DecisionTargetDto::Region {
                region: "A1:B2".to_string(),
            },
            Decision::Run(DecisionTarget::Region(region)),
            true,
        ),
        (
            "point against another run target",
            DecisionTargetDto::Point { point },
            Decision::Run(DecisionTarget::GridCell(cell)),
            false,
        ),
        (
            "target against stop",
            DecisionTargetDto::Point { point },
            Decision::Stop,
            false,
        ),
        (
            "cell against kick",
            DecisionTargetDto::Cell {
                cell: "C4".to_string(),
            },
            Decision::Kick {
                target: point,
                speed: 17.0,
            },
            false,
        ),
    ];

    for (label, target, decision, expected) in cases {
        let expected_event = decision_with_target(target);
        let actual = vec![entry(0.1, decision_assigned(0, decision))];
        let diffs = journal_diffs(
            std::slice::from_ref(&expected_event),
            &actual,
            JournalMatchDto::Exact,
            &config,
        );

        assert_eq!(diffs.is_empty(), expected, "{label}: {diffs:?}");
    }
}

#[test]
fn invalid_cell_and_region_notation_are_hard_errors() {
    let config = test_config(&[(Team::A, 1)]);
    let targets = [
        DecisionTargetDto::Cell {
            cell: "1A".to_string(),
        },
        DecisionTargetDto::Region {
            region: "A1:B2:C3".to_string(),
        },
    ];

    for target in targets {
        let expected_event = decision_with_target(target);
        let actual = vec![entry(
            0.1,
            decision_assigned(
                0,
                Decision::Run(DecisionTarget::Point(Point3D::from_meters(1.0, 0.0, 2.0))),
            ),
        )];

        assert!(compare_journal(
            std::slice::from_ref(&expected_event),
            &actual,
            JournalMatchDto::Exact,
            &config,
            0.1
        )
        .is_err());
    }
}

#[test]
fn journal_reason_none_requires_absent_reason() {
    let config = test_config(&[(Team::A, 1)]);
    let expected = vec![ExpectedEventDto::DecisionAssigned {
        player: None,
        decision: None,
        target: None,
        reason: Some(ReasonOrNoneDto::None(NoneToken)),
        at: None,
    }];

    let absent = vec![entry(0.1, decision_assigned(0, Decision::Stop))];
    let present = vec![entry(
        0.1,
        JournalEvent::DecisionAssigned {
            player_index: 0,
            team: Team::A,
            number: 1,
            decision: Decision::Stop,
            reason: Some("hold".to_string()),
        },
    )];

    assert!(journal_diffs(&expected, &absent, JournalMatchDto::Exact, &config).is_empty());
    assert_eq!(
        journal_diffs(&expected, &present, JournalMatchDto::Exact, &config).len(),
        1
    );
}

#[test]
fn final_state_restart_none_requires_center() {
    let (config, mut state) = test_state(&[(Team::A, 9)]);
    let expected = ExpectedFinalStateDto {
        setup: Some(SetupDto {
            restart_position: Some(PointOrNoneDto::None(NoneToken)),
            restart_team: None,
        }),
        ..ExpectedFinalStateDto::default()
    };

    assert!(compare_final_state(&expected, &state, &config)
        .unwrap()
        .is_empty());

    state.restart_position = Some(Point3D::from_meters(1.0, 0.0, 2.0));
    let diffs = compare_final_state(&expected, &state, &config).unwrap();

    assert_eq!(diffs.len(), 1, "{diffs:?}");
    assert!(diffs[0].contains("restart_position"), "{diffs:?}");
}

fn ball_control_entry(timestamp: f32, control: BallControlEvent) -> JournalEntry {
    entry(
        timestamp,
        JournalEvent::External {
            kind: FOOTBALL_STAT_EVENT_KIND.to_string(),
            data: serde_json::to_value(control).unwrap(),
        },
    )
}

#[test]
fn ball_control_event_matches_decoded_control_and_team() {
    let config = test_config(&[(Team::A, 9)]);
    let cases = [
        (
            BallControlKindDto::Achieved,
            Team::A,
            BallControlEvent::Achieved(Team::A),
        ),
        (
            BallControlKindDto::Lost,
            Team::B,
            BallControlEvent::Lost(Team::B),
        ),
    ];

    for (control, team, actual) in cases {
        let expected = vec![ExpectedEventDto::BallControlEvent {
            control: Some(control),
            team: Some(team),
            at: Some(0.1),
        }];
        let actual = vec![ball_control_entry(0.1, actual)];

        let diffs = journal_diffs(&expected, &actual, JournalMatchDto::Exact, &config);

        assert!(diffs.is_empty(), "{diffs:?}");
    }
}

#[test]
fn ball_control_event_rejects_mismatched_kind_team_and_undecodable_payloads() {
    let config = test_config(&[(Team::A, 9)]);
    let expected = ExpectedEventDto::BallControlEvent {
        control: Some(BallControlKindDto::Achieved),
        team: Some(Team::A),
        at: None,
    };
    let undecodable = entry(
        0.1,
        JournalEvent::External {
            kind: FOOTBALL_STAT_EVENT_KIND.to_string(),
            data: serde_json::json!("not an event"),
        },
    );
    let other_kind = entry(
        0.1,
        JournalEvent::External {
            kind: "football_event".to_string(),
            data: serde_json::to_value(BallControlEvent::Achieved(Team::A)).unwrap(),
        },
    );
    let cases = [
        ball_control_entry(0.1, BallControlEvent::Lost(Team::A)),
        ball_control_entry(0.1, BallControlEvent::Achieved(Team::B)),
        undecodable,
        other_kind,
    ];

    for actual in cases {
        let diffs = journal_diffs(
            std::slice::from_ref(&expected),
            std::slice::from_ref(&actual),
            JournalMatchDto::Exact,
            &config,
        );

        assert_eq!(diffs.len(), 1, "{actual:?}");
    }
}
