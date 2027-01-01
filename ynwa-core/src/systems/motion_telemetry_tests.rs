use super::*;
use crate::field::zones::Velocity3D;
use crate::field::Field;
use crate::game::{
    BallDef, GameBuilder, GameConfig, GameStage, GameState, PlayerDef, RefereeDef,
    TACTICAL_POSITION_BASIC,
};
use crate::region::GridCell;
use crate::team::Team;
use crate::test_utils::deterministic_rng;
use std::collections::HashMap;
use uom::si::length::meter;

const EPSILON: f32 = 1e-4;

fn player(team: Team, number: u32) -> PlayerDef {
    PlayerDef::new(
        team,
        number,
        format!("Player {number}"),
        String::new(),
        HashMap::from([(
            TACTICAL_POSITION_BASIC.to_string(),
            GridCell::new(1, 1).unwrap(),
        )]),
    )
}

fn config_with_players(players: Vec<PlayerDef>) -> GameConfig {
    GameConfig {
        field: Field::from_meters(100.0, 60.0, 26, 11),
        players,
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: crate::game::ScriptingConfig::empty(),
    }
}

fn game_with(players: Vec<PlayerDef>, stage: GameStage) -> crate::game::Game {
    GameBuilder::new(config_with_players(players), deterministic_rng())
        .with_stage(stage)
        .build()
}

fn play_distance(game: &crate::game::Game, index: usize) -> f32 {
    game.state.player_states[index]
        .telemetry
        .play_distance
        .get::<meter>()
}

fn set_velocity(game: &mut crate::game::Game, index: usize, vx: f32, vy: f32, vz: f32) {
    game.state.player_states[index].velocity = Velocity3D::from_meters_per_second(vx, vy, vz);
}

#[test]
fn play_distance_accumulates_only_during_play() {
    let mut game = game_with(
        vec![player(Team::A, 1)],
        GameStage::Setup("kick off".to_string()),
    );
    set_velocity(&mut game, 0, 5.0, 0.0, 0.0);
    let mut system = MotionTelemetrySystem::new();

    system.update(&mut game, 0.0);
    system.update(&mut game, 1.0);
    assert!((play_distance(&game, 0) - 0.0).abs() < EPSILON);

    game.state.stage = GameStage::Play;
    set_velocity(&mut game, 0, 12.0, 0.0, 0.0);
    system.update(&mut game, 2.0);
    assert!((play_distance(&game, 0) - 12.0).abs() < EPSILON);

    game.state.stage = GameStage::Restart("throw in".to_string());
    set_velocity(&mut game, 0, 3.0, 0.0, 0.0);
    system.update(&mut game, 3.0);
    system.update(&mut game, 4.0);
    assert!((play_distance(&game, 0) - 12.0).abs() < EPSILON);
}

#[test]
fn distance_is_planar_ignoring_vertical_velocity() {
    let mut game = game_with(vec![player(Team::A, 1)], GameStage::Play);
    set_velocity(&mut game, 0, 3.0, 4.0, 4.0);
    let mut system = MotionTelemetrySystem::new();

    system.update(&mut game, 0.0);
    system.update(&mut game, 1.0);

    assert!((play_distance(&game, 0) - 5.0).abs() < EPSILON);
}

#[test]
fn non_positive_delta_time_adds_no_distance() {
    let mut game = game_with(vec![player(Team::A, 1)], GameStage::Play);
    set_velocity(&mut game, 0, 10.0, 0.0, 0.0);
    let mut system = MotionTelemetrySystem::new();

    system.update(&mut game, 0.0);
    system.update(&mut game, 1.0);
    assert!((play_distance(&game, 0) - 10.0).abs() < EPSILON);

    system.update(&mut game, 1.0);
    assert!((play_distance(&game, 0) - 10.0).abs() < EPSILON);

    system.update(&mut game, 0.5);
    assert!((play_distance(&game, 0) - 10.0).abs() < EPSILON);

    system.update(&mut game, 1.5);
    assert!((play_distance(&game, 0) - 20.0).abs() < EPSILON);
}

#[test]
fn last_update_advances_during_non_play_stages() {
    let mut game = game_with(
        vec![player(Team::A, 1)],
        GameStage::Setup("kick off".to_string()),
    );
    set_velocity(&mut game, 0, 10.0, 0.0, 0.0);
    let mut system = MotionTelemetrySystem::new();

    system.update(&mut game, 1.0);
    game.state.stage = GameStage::Play;
    system.update(&mut game, 1.5);

    assert!((play_distance(&game, 0) - 5.0).abs() < EPSILON);
}

#[test]
fn zero_velocity_player_stays_at_zero() {
    let mut game = game_with(vec![player(Team::A, 1)], GameStage::Play);
    let mut system = MotionTelemetrySystem::new();

    system.update(&mut game, 0.0);
    system.update(&mut game, 1.0);

    assert_eq!(play_distance(&game, 0), 0.0);
}

#[test]
fn players_accumulate_distance_independently() {
    let mut game = game_with(
        vec![player(Team::A, 1), player(Team::B, 1), player(Team::B, 2)],
        GameStage::Play,
    );
    set_velocity(&mut game, 0, 4.0, 0.0, 3.0);
    set_velocity(&mut game, 1, 2.0, 0.0, 0.0);
    let mut system = MotionTelemetrySystem::new();

    system.update(&mut game, 0.0);
    system.update(&mut game, 2.0);

    assert!((play_distance(&game, 0) - 10.0).abs() < EPSILON);
    assert!((play_distance(&game, 1) - 4.0).abs() < EPSILON);
    assert_eq!(play_distance(&game, 2), 0.0);
}

#[test]
fn empty_roster_is_handled_without_panicking() {
    let mut game = game_with(Vec::new(), GameStage::Play);
    let mut system = MotionTelemetrySystem::new();

    system.update(&mut game, 0.0);
    system.update(&mut game, 1.0);

    assert!(game.state.player_states.is_empty());
    assert!((game.state.elapsed_time - 0.0).abs() < EPSILON);
}

#[test]
fn game_state_round_trip_preserves_play_distance_in_meters() {
    let mut game = game_with(vec![player(Team::A, 1)], GameStage::Play);
    set_velocity(&mut game, 0, 6.0, 0.0, 8.0);
    let mut system = MotionTelemetrySystem::new();
    system.update(&mut game, 0.0);
    system.update(&mut game, 1.0);

    let json = serde_json::to_value(&game.state).unwrap();
    assert_eq!(
        json["player_states"][0]["telemetry"]["play_distance"]
            .as_f64()
            .unwrap(),
        10.0
    );
    let restored: GameState = serde_json::from_value(json).unwrap();
    assert_eq!(restored, game.state);
}

#[test]
fn motion_telemetry_never_touches_player_or_team_stats() {
    let mut game = game_with(vec![player(Team::A, 1)], GameStage::Play);
    set_velocity(&mut game, 0, 5.0, 0.0, 0.0);
    game.state
        .team_stats
        .entry(Team::A)
        .or_default()
        .set("score", 1.0);
    game.state.player_stats[0].set("touches", 3.0);
    let team_stats_before = game.state.team_stats.clone();
    let player_stats_before = game.state.player_stats.clone();
    let position_before = game.state.player_states[0].position;
    let mut system = MotionTelemetrySystem::new();

    system.update(&mut game, 0.0);
    system.update(&mut game, 1.0);

    assert_eq!(game.state.team_stats, team_stats_before);
    assert_eq!(game.state.player_stats, player_stats_before);
    assert_eq!(game.state.player_states[0].position, position_before);
    assert!((play_distance(&game, 0) - 5.0).abs() < EPSILON);
}

#[test]
fn resumed_system_matches_continuous_accumulation() {
    let timestep = 0.1;
    let steps = 10;

    let mut continuous = game_with(vec![player(Team::A, 1)], GameStage::Play);
    set_velocity(&mut continuous, 0, 5.0, 0.0, 3.0);
    let mut continuous_system = MotionTelemetrySystem::new();
    continuous_system.update(&mut continuous, 0.0);
    for step in 1..=steps {
        continuous_system.update(&mut continuous, step as f32 * timestep);
    }

    let mut resumed = game_with(vec![player(Team::A, 1)], GameStage::Play);
    resumed.apply_state(continuous.state.clone()).unwrap();
    let mut resumed_system = MotionTelemetrySystem::from_timestamp(steps as f32 * timestep);
    resumed_system.update(&mut resumed, (steps + 1) as f32 * timestep);
    continuous_system.update(&mut continuous, (steps + 1) as f32 * timestep);

    assert!((play_distance(&continuous, 0) - play_distance(&resumed, 0)).abs() < EPSILON);
    assert_eq!(continuous.state, resumed.state);
}
