// Integration tests: direct dispatch to the 7 global reaction handlers.

use std::collections::HashMap;

use ynwa_core::game::{Decision, GameStage, PlayerDef, PlayerState, REGION_START_POSITION};
use ynwa_core::region::GridCell;
use ynwa_core::systems::decision::{DecisionMaker, DecisionSystem, ScriptedDecisionMaker};
use ynwa_core::team::Team;
use ynwa_core::System;
use ynwa_script_tests::{create_test_game_with_all_preambles_and_stage, request_decisions_for_all};

/// The classified state, its stage, and the ball/restart configuration that produces it.
struct DispatchCase {
    state: &'static str,
    stage: GameStage,
    restart_team: Option<Team>,
    possessed_by: Option<usize>,
    last_possessing_team: Option<Team>,
}

impl DispatchCase {
    fn all() -> Vec<Self> {
        vec![
            Self {
                state: "i_have_ball",
                stage: GameStage::Play,
                restart_team: None,
                possessed_by: Some(0),
                last_possessing_team: Some(Team::A),
            },
            Self {
                state: "ball_is_free",
                stage: GameStage::Play,
                restart_team: None,
                possessed_by: None,
                last_possessing_team: None,
            },
            Self {
                state: "team_has_ball",
                stage: GameStage::Play,
                restart_team: None,
                possessed_by: Some(1),
                last_possessing_team: Some(Team::A),
            },
            Self {
                state: "opponent_has_ball",
                stage: GameStage::Play,
                restart_team: None,
                possessed_by: Some(2),
                last_possessing_team: Some(Team::B),
            },
            Self {
                state: "team_has_set_piece",
                stage: GameStage::Setup("throw in".to_string()),
                restart_team: Some(Team::A),
                possessed_by: None,
                last_possessing_team: None,
            },
            Self {
                state: "opponent_has_set_piece",
                stage: GameStage::Setup("throw in".to_string()),
                restart_team: Some(Team::B),
                possessed_by: None,
                last_possessing_team: None,
            },
            Self {
                state: "i_have_set_piece",
                stage: GameStage::Restart("throw in".to_string()),
                restart_team: None,
                possessed_by: None,
                last_possessing_team: None,
            },
        ]
    }
}

fn player(team: Team, number: u32, script: &str) -> PlayerDef {
    let field = ynwa_football::field_builder::create_football_field();
    let grid_dims = field.grid_dimensions();
    let start_region = grid_dims
        .create_region(GridCell::new(1, 1).unwrap(), GridCell::new(2, 2).unwrap())
        .unwrap();
    PlayerDef::new(
        team,
        number,
        format!("Player {team:?} {number}"),
        script.to_string(),
        HashMap::from([(REGION_START_POSITION.to_string(), start_region)]),
    )
}

/// Runs the same script for all three players and returns player 0's state.
/// Player 0 is Team A #1, player 1 is Team A #2, player 2 is Team B #1.
fn run_case(case: &DispatchCase, script: &str) -> PlayerState {
    let players = vec![
        player(Team::A, 1, script),
        player(Team::A, 2, script),
        player(Team::B, 1, script),
    ];
    let mut game = create_test_game_with_all_preambles_and_stage(players, case.stage.clone());
    game.state.restart_team = case.restart_team;
    game.state.ball_state.possessed_by = case.possessed_by;
    game.state.ball_state.last_possessing_team = case.last_possessing_team;
    request_decisions_for_all(&mut game);

    let decision_maker = ScriptedDecisionMaker::new(&game).expect("ScriptedDecisionMaker");
    let mut decision_system = DecisionSystem::new().with_decision_maker(Box::new(decision_maker));
    decision_system.update(&mut game, 1.0);

    game.state().player_states[0].clone()
}

fn raw_decision(case: &DispatchCase, script: &str) -> (Decision, Option<String>) {
    let players = vec![
        player(Team::A, 1, script),
        player(Team::A, 2, script),
        player(Team::B, 1, script),
    ];
    let mut game = create_test_game_with_all_preambles_and_stage(players, case.stage.clone());
    game.state.restart_team = case.restart_team;
    game.state.ball_state.possessed_by = case.possessed_by;
    game.state.ball_state.last_possessing_team = case.last_possessing_team;

    let mut decision_maker = ScriptedDecisionMaker::new(&game).expect("ScriptedDecisionMaker");
    decision_maker
        .make_decision(&game, 0)
        .unwrap_or_else(|error| panic!("{}: dispatch error: {error:?}", case.state))
}

#[test]
fn each_state_dispatches_to_its_global_handler() {
    for case in DispatchCase::all() {
        let script = format!("function {0}() return stop(\"spy:{0}\") end", case.state);
        let (_, reason) = raw_decision(&case, &script);
        assert_eq!(
            reason.as_deref(),
            Some(format!("spy:{}", case.state).as_str()),
            "{} must dispatch to the global handler",
            case.state
        );
    }
}

#[test]
fn missing_handler_raises_an_error() {
    for case in DispatchCase::all() {
        let state = run_case(&case, "-- no handlers defined");
        let error = state.last_error.as_deref().unwrap_or_else(|| {
            panic!(
                "{}: missing handler must raise an error, got decision {:?}",
                case.state,
                state.current_decision()
            )
        });
        assert!(
            error.contains(case.state),
            "{}: error should name the missing handler, got {error:?}",
            case.state
        );
    }
}

#[test]
fn nil_handler_return_falls_back_to_stop_no_decision() {
    for case in DispatchCase::all() {
        let script = format!("function {}() end", case.state);
        let (decision, reason) = raw_decision(&case, &script);
        assert_eq!(
            decision,
            Decision::Stop,
            "{}: nil return must fall back to stop",
            case.state
        );
        assert_eq!(
            reason.as_deref(),
            Some("no decision"),
            "{}: nil return must use the \"no decision\" reason",
            case.state
        );
    }
}

#[test]
fn legacy_team_play_and_player_play_are_ignored() {
    let script = r#"
team_play = {
    ball_is_free = function() return stop("team") end,
}
player_play = {
    ball_is_free = function() return stop("player") end,
}
"#;
    let case = DispatchCase::all()
        .into_iter()
        .find(|case| case.state == "ball_is_free")
        .expect("ball_is_free case");
    let state = run_case(&case, script);
    let error = state.last_error.as_deref().unwrap_or_else(|| {
        panic!(
            "legacy tables must not be dispatched, got decision {:?}",
            state.current_decision()
        )
    });
    assert!(
        error.contains("ball_is_free"),
        "error should name the missing handler, got {error:?}"
    );
}
