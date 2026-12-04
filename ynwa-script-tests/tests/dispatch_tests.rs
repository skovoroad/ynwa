// Integration tests: verify the event-driven dispatch mechanism for Play and Setup stages

use std::collections::HashMap;

use ynwa_core::game::{Decision, GameStage, PlayerDef, REGION_START_POSITION};
use ynwa_core::region::GridCell;
use ynwa_core::systems::decision::{DecisionSystem, ScriptedDecisionMaker};
use ynwa_core::team::Team;
use ynwa_core::System;
use ynwa_script_tests::{
    create_test_game_for_set_piece_dispatch, create_test_game_with_all_preambles_and_stage,
    load_test_script, request_decisions_for_all,
};

fn spy_player(team: Team, number: u32, script: &str) -> PlayerDef {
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

/// Run the spy script under given ball state configuration and return (decision, reason).
/// The caller is index 0 (Team A #1); indices 1 and 2 are a teammate and an opponent used to
/// drive `team_has_ball` and `opponent_has_ball` via a possessed ball.
fn run_spy(
    stage: GameStage,
    possessed_by: Option<usize>, // global player index owning the ball
    last_possessing_team: Option<Team>, // team last owning the ball
) -> (Option<Decision>, Option<String>) {
    let script = load_test_script("dispatch_spy.lua");
    let players = vec![
        spy_player(Team::A, 1, &script),
        spy_player(Team::A, 2, &script),
        spy_player(Team::B, 1, &script),
    ];
    let mut game = create_test_game_with_all_preambles_and_stage(players, stage);
    game.state.ball_state.possessed_by = possessed_by;
    game.state.ball_state.last_possessing_team = last_possessing_team;
    request_decisions_for_all(&mut game);

    let decision_maker = ScriptedDecisionMaker::new(&game).expect("ScriptedDecisionMaker");
    let mut decision_system = DecisionSystem::new().with_decision_maker(Box::new(decision_maker));
    decision_system.update(&mut game, 1.0);

    let state = &game.state().player_states[0];
    assert!(
        state.last_error.is_none(),
        "dispatch error: {:?}",
        state.last_error
    );
    (
        state.current_decision().cloned(),
        state.decision_reason.clone(),
    )
}

// --- Play stage: possession state routing ---

#[test]
fn test_dispatch_i_have_ball() {
    // Player index 0 owns the ball → i_have_ball handler
    let (_, reason) = run_spy(GameStage::Play, Some(0), Some(Team::A));
    assert_eq!(reason.as_deref(), Some("spy:i_have_ball"));
}

#[test]
fn test_dispatch_ball_is_free() {
    // No owner, no last team → ball_is_free handler
    let (_, reason) = run_spy(GameStage::Play, None, None);
    assert_eq!(reason.as_deref(), Some("spy:ball_is_free"));
}

#[test]
fn test_dispatch_team_has_ball() {
    // Ball possessed by another Team A player → team_has_ball handler
    let (_, reason) = run_spy(GameStage::Play, Some(1), Some(Team::A));
    assert_eq!(reason.as_deref(), Some("spy:team_has_ball"));
}

#[test]
fn test_dispatch_opponent_has_ball() {
    // Ball possessed by a Team B player → opponent_has_ball handler
    let (_, reason) = run_spy(GameStage::Play, Some(2), Some(Team::B));
    assert_eq!(reason.as_deref(), Some("spy:opponent_has_ball"));
}

// --- Priority: player_play overrides team_play ---

#[test]
fn test_dispatch_player_play_overrides_team_play() {
    let spy = load_test_script("dispatch_spy.lua");
    let player_script = format!(
        "{}\nplayer_play = {{ opponent_has_ball = function() return {{action = \"stop\", reason = \"player:override\"}} end }}",
        spy
    );
    let players = vec![
        spy_player(Team::A, 1, &player_script),
        spy_player(Team::A, 2, &spy),
        spy_player(Team::B, 1, &spy),
    ];
    let mut game = create_test_game_with_all_preambles_and_stage(players, GameStage::Play);
    // Ball possessed by Team B → opponent_has_ball state for the Team A caller
    game.state.ball_state.possessed_by = Some(2);
    game.state.ball_state.last_possessing_team = Some(Team::B);
    request_decisions_for_all(&mut game);
    let decision_maker = ScriptedDecisionMaker::new(&game).expect("ScriptedDecisionMaker");
    let mut decision_system = DecisionSystem::new().with_decision_maker(Box::new(decision_maker));
    decision_system.update(&mut game, 1.0);

    let state = &game.state().player_states[0];
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
    assert_eq!(state.decision_reason.as_deref(), Some("player:override"));
}

// --- Setup stage: set-piece dispatch ---

fn run_setup_dispatch(
    team: Team,
    restart_team: Option<Team>,
    script: &str,
) -> (Option<Decision>, Option<String>, Option<String>) {
    let mut game = create_test_game_for_set_piece_dispatch(team, script);
    game.state.restart_team = restart_team;
    request_decisions_for_all(&mut game);

    let decision_maker = ScriptedDecisionMaker::new(&game).expect("ScriptedDecisionMaker");
    let mut decision_system = DecisionSystem::new().with_decision_maker(Box::new(decision_maker));
    decision_system.update(&mut game, 1.0);

    let state = &game.state().player_states[0];
    (
        state.current_decision().cloned(),
        state.decision_reason.clone(),
        state.last_error.clone(),
    )
}

const SET_PIECE_SPY: &str = r#"
team_play = {
    team_has_set_piece    = function() return {action = "stop", reason = "spy:team_has_set_piece"} end,
    opponent_has_set_piece = function() return {action = "stop", reason = "spy:opponent_has_set_piece"} end,
}
"#;

#[test]
fn test_setup_dispatch_team_has_set_piece_team_a() {
    let (_, reason, error) = run_setup_dispatch(Team::A, Some(Team::A), SET_PIECE_SPY);
    assert!(error.is_none(), "dispatch error: {:?}", error);
    assert_eq!(reason.as_deref(), Some("spy:team_has_set_piece"));
}

#[test]
fn test_setup_dispatch_opponent_has_set_piece_team_a() {
    let (_, reason, error) = run_setup_dispatch(Team::A, Some(Team::B), SET_PIECE_SPY);
    assert!(error.is_none(), "dispatch error: {:?}", error);
    assert_eq!(reason.as_deref(), Some("spy:opponent_has_set_piece"));
}

#[test]
fn test_setup_dispatch_team_has_set_piece_team_b() {
    let (_, reason, error) = run_setup_dispatch(Team::B, Some(Team::B), SET_PIECE_SPY);
    assert!(error.is_none(), "dispatch error: {:?}", error);
    assert_eq!(reason.as_deref(), Some("spy:team_has_set_piece"));
}

#[test]
fn test_setup_dispatch_opponent_has_set_piece_team_b() {
    let (_, reason, error) = run_setup_dispatch(Team::B, Some(Team::A), SET_PIECE_SPY);
    assert!(error.is_none(), "dispatch error: {:?}", error);
    assert_eq!(reason.as_deref(), Some("spy:opponent_has_set_piece"));
}

#[test]
fn test_setup_dispatch_player_play_overrides_team_play() {
    let script = r#"
player_play = {
    team_has_set_piece = function() return {action = "stop", reason = "player:team_has_set_piece"} end,
}
team_play = {
    team_has_set_piece    = function() return {action = "stop", reason = "team:team_has_set_piece"} end,
    opponent_has_set_piece = function() return {action = "stop", reason = "team:opponent_has_set_piece"} end,
}
"#;
    let (_, reason, error) = run_setup_dispatch(Team::A, Some(Team::A), script);
    assert!(error.is_none(), "dispatch error: {:?}", error);
    assert_eq!(reason.as_deref(), Some("player:team_has_set_piece"));
}

#[test]
fn test_setup_dispatch_team_play_overrides_builtin_default() {
    let script = r#"
team_play = {
    team_has_set_piece = function() return {action = "stop", reason = "team:team_has_set_piece"} end,
}
"#;
    let (_, reason, error) = run_setup_dispatch(Team::A, Some(Team::A), script);
    assert!(error.is_none(), "dispatch error: {:?}", error);
    assert_eq!(reason.as_deref(), Some("team:team_has_set_piece"));
}

#[test]
fn test_setup_dispatch_builtin_default_team_has_set_piece() {
    let (decision, reason, error) = run_setup_dispatch(Team::A, Some(Team::A), "");
    assert!(error.is_none(), "dispatch error: {:?}", error);
    assert_eq!(reason.as_deref(), Some("run_to_attack_position"));
    assert!(matches!(decision, Some(Decision::Run(_))));
}

#[test]
fn test_setup_dispatch_builtin_default_opponent_has_set_piece() {
    let (decision, reason, error) = run_setup_dispatch(Team::A, Some(Team::B), "");
    assert!(error.is_none(), "dispatch error: {:?}", error);
    assert_eq!(reason.as_deref(), Some("run_to_defence_position"));
    assert!(matches!(decision, Some(Decision::Run(_))));
}

// --- Restart stage: i_have_set_piece dispatch ---

fn run_restart_dispatch(
    team: Team,
    script: &str,
) -> (Option<Decision>, Option<String>, Option<String>) {
    let mut game = create_test_game_for_set_piece_dispatch(team, script);
    game.state.stage = GameStage::Restart("throw in".to_string());
    request_decisions_for_all(&mut game);

    let decision_maker = ScriptedDecisionMaker::new(&game).expect("ScriptedDecisionMaker");
    let mut decision_system = DecisionSystem::new().with_decision_maker(Box::new(decision_maker));
    decision_system.update(&mut game, 1.0);

    let state = &game.state().player_states[0];
    (
        state.current_decision().cloned(),
        state.decision_reason.clone(),
        state.last_error.clone(),
    )
}

#[test]
fn test_restart_dispatch_team_play_i_have_set_piece() {
    let script = r#"
team_play = {
    i_have_set_piece = function() return {action = "kick", target = {x = 50, z = 30}, speed = 17.0, reason = "team:i_have_set_piece"} end,
}
"#;
    let (_, reason, error) = run_restart_dispatch(Team::A, script);
    assert!(error.is_none(), "dispatch error: {:?}", error);
    assert_eq!(reason.as_deref(), Some("team:i_have_set_piece"));
}

#[test]
fn test_restart_dispatch_player_play_overrides_team_play() {
    let script = r#"
player_play = {
    i_have_set_piece = function() return {action = "kick", target = {x = 50, z = 30}, speed = 17.0, reason = "player:i_have_set_piece"} end,
}
team_play = {
    i_have_set_piece = function() return {action = "kick", target = {x = 50, z = 30}, speed = 17.0, reason = "team:i_have_set_piece"} end,
}
"#;
    let (_, reason, error) = run_restart_dispatch(Team::A, script);
    assert!(error.is_none(), "dispatch error: {:?}", error);
    assert_eq!(reason.as_deref(), Some("player:i_have_set_piece"));
}
