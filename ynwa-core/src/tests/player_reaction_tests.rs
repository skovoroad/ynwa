use super::*;
use crate::field::Field;
use crate::game::{
    BallDef, Decision, DecisionState, DecisionTarget, GameBuilder, GameConfig, GameStage,
    PlayerDef, RefereeDef, REGION_START_POSITION,
};
use crate::region::GridCell;
use crate::team::Team;
use crate::test_utils::deterministic_rng;
use std::collections::HashMap;

fn create_test_game() -> Game {
    let field = Field::from_meters(100.0, 60.0, 26, 11);
    let grid_dims = field.grid_dimensions();

    let start_region = grid_dims
        .create_region(GridCell::new(1, 1).unwrap(), GridCell::new(1, 1).unwrap())
        .unwrap();

    let players = vec![
        PlayerDef::new(
            Team::A,
            1,
            "Player 1".to_string(),
            "function make_decision() return {} end".to_string(),
            HashMap::from([(REGION_START_POSITION.to_string(), start_region.clone())]),
        )
        .with_reaction_rate(100),
        PlayerDef::new(
            Team::A,
            2,
            "Player 2".to_string(),
            "function make_decision() return {} end".to_string(),
            HashMap::from([(REGION_START_POSITION.to_string(), start_region.clone())]),
        )
        .with_reaction_rate(55),
        PlayerDef::new(
            Team::A,
            3,
            "Player 3".to_string(),
            "function make_decision() return {} end".to_string(),
            HashMap::from([(REGION_START_POSITION.to_string(), start_region.clone())]),
        )
        .with_reaction_rate(10),
    ];

    let config = GameConfig {
        field,
        players,
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: crate::game::ScriptingConfig::empty(),
    };

    GameBuilder::new(config, deterministic_rng())
        .with_stage(GameStage::Play)
        .build()
}

fn make_setup_game() -> Game {
    let field = Field::from_meters(100.0, 60.0, 26, 11);
    let grid_dims = field.grid_dimensions();
    let start_region = grid_dims
        .create_region(GridCell::new(1, 1).unwrap(), GridCell::new(1, 1).unwrap())
        .unwrap();

    let players = vec![PlayerDef::new(
        Team::A,
        1,
        "Player 1".to_string(),
        "function make_decision() return {} end".to_string(),
        HashMap::from([(REGION_START_POSITION.to_string(), start_region)]),
    )
    .with_reaction_rate(100)];

    let config = GameConfig {
        field,
        players,
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: crate::game::ScriptingConfig::empty(),
    };

    GameBuilder::new(config, deterministic_rng())
        .with_stage(GameStage::Setup("start".to_string()))
        .build()
}

fn decision_states() -> Vec<DecisionState> {
    let cell = GridCell::new(1, 1).unwrap();
    vec![
        DecisionState::Idle,
        DecisionState::Requested,
        DecisionState::Pending(Decision::Stop),
        DecisionState::Active(Decision::Run(DecisionTarget::GridCell(cell))),
    ]
}

#[test]
fn test_reaction_interval() {
    assert!((PlayerReactionSystem::reaction_interval(100) - 0.5).abs() < 0.01);
    assert!((PlayerReactionSystem::reaction_interval(10) - 3.0).abs() < 0.01);
    assert!((PlayerReactionSystem::reaction_interval(55) - 1.75).abs() < 0.01);
}

#[test]
fn test_reaction_interval_clamping() {
    assert!((PlayerReactionSystem::reaction_interval(0) - 3.0).abs() < 0.01);
    assert!((PlayerReactionSystem::reaction_interval(150) - 0.5).abs() < 0.01);
}

#[test]
fn setup_stage_leaves_every_decision_state_untouched() {
    for initial in decision_states() {
        let mut game = make_setup_game();
        let mut system = PlayerReactionSystem::new();
        game.state.player_states[0].decision = initial.clone();
        game.state.player_states[0].last_decision_time = 0.0;

        // Far past every reaction interval.
        system.update(&mut game, 10.0);

        assert_eq!(
            game.state.player_states[0].decision, initial,
            "Setup must not touch decision"
        );
    }
}

#[test]
fn restart_stage_leaves_every_decision_state_untouched() {
    for initial in decision_states() {
        let mut game = create_test_game();
        game.state.stage = GameStage::Restart("corner".to_string());
        let mut system = PlayerReactionSystem::new();
        game.state.player_states[0].decision = initial.clone();
        game.state.player_states[0].last_decision_time = 0.0;

        system.update(&mut game, 10.0);

        assert_eq!(
            game.state.player_states[0].decision, initial,
            "Restart must not touch decision"
        );
    }
}

#[test]
fn play_stage_requests_idle_and_active_players_on_interval() {
    let cell = GridCell::new(1, 1).unwrap();
    for initial in [
        DecisionState::Idle,
        DecisionState::Active(Decision::Stop),
        DecisionState::Active(Decision::Run(DecisionTarget::GridCell(cell))),
    ] {
        let mut game = create_test_game();
        let mut system = PlayerReactionSystem::new();
        game.state.player_states[0].decision = initial.clone();
        game.state.player_states[0].last_decision_time = 0.0;

        system.update(&mut game, 0.5);

        assert_eq!(
            game.state.player_states[0].decision,
            DecisionState::Requested,
            "{initial:?} should become Requested"
        );
    }
}

#[test]
fn play_stage_keeps_requested_and_pending_players() {
    let cell = GridCell::new(1, 1).unwrap();
    for initial in [
        DecisionState::Requested,
        DecisionState::Pending(Decision::Run(DecisionTarget::GridCell(cell))),
    ] {
        let mut game = create_test_game();
        let mut system = PlayerReactionSystem::new();
        game.state.player_states[0].decision = initial.clone();
        game.state.player_states[0].last_decision_time = 0.0;

        system.update(&mut game, 10.0);

        assert_eq!(
            game.state.player_states[0].decision, initial,
            "{initial:?} must be preserved"
        );
    }
}

#[test]
fn play_stage_before_interval_leaves_every_decision_state_untouched() {
    for initial in decision_states() {
        let mut game = create_test_game();
        let mut system = PlayerReactionSystem::new();
        // Player 0 has reaction_rate 100 → 0.5 s interval.
        game.state.player_states[0].decision = initial.clone();
        game.state.player_states[0].last_decision_time = 1.0;

        system.update(&mut game, 1.4);

        assert_eq!(
            game.state.player_states[0].decision, initial,
            "no request before the interval elapses"
        );
    }
}

#[test]
fn play_stage_respects_per_player_reaction_rates() {
    let mut game = create_test_game();
    let mut system = PlayerReactionSystem::new();
    for player_state in &mut game.state.player_states {
        player_state.decision = DecisionState::Idle;
    }

    system.update(&mut game, 2.0);

    // 100 → 0.5 s, 55 → 1.75 s elapsed; 10 → 3.0 s not yet reached.
    assert_eq!(
        game.state.player_states[0].decision,
        DecisionState::Requested
    );
    assert_eq!(
        game.state.player_states[1].decision,
        DecisionState::Requested
    );
    assert_eq!(game.state.player_states[2].decision, DecisionState::Idle);
}

#[test]
fn play_stage_transitions_at_exact_interval_boundary() {
    let mut game = create_test_game();
    let mut system = PlayerReactionSystem::new();
    game.state.player_states[0].decision = DecisionState::Idle;
    game.state.player_states[0].last_decision_time = 1.0;

    system.update(&mut game, 1.4);
    assert_eq!(game.state.player_states[0].decision, DecisionState::Idle);

    system.update(&mut game, 1.5);
    assert_eq!(
        game.state.player_states[0].decision,
        DecisionState::Requested
    );
}

#[test]
fn play_stage_ignores_reaction_timer_for_slow_player_before_interval() {
    let mut game = create_test_game();
    let mut system = PlayerReactionSystem::new();
    // Player 2 has reaction_rate 10 → 3.0 s interval.
    game.state.player_states[2].decision = DecisionState::Idle;
    game.state.player_states[2].last_decision_time = 0.0;

    system.update(&mut game, 2.9);
    assert_eq!(game.state.player_states[2].decision, DecisionState::Idle);
}
