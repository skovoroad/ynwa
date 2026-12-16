use super::*;
use crate::field::zones::{Point3D, Rectangle, ZoneGeometry};
use crate::field::{Field, Zone};
use crate::game::{
    BallDef, DecisionState, DecisionTarget, GameBuilder, GameConfig, PlayerDef, RefereeDef,
    TACTICAL_POSITION_BASIC,
};
use crate::journal::JournalEvent;
use crate::physics_util::player_speed;
use crate::region::{GridCell, Region};
use crate::systems::movement::calculate_velocity;
use crate::team::Team;
use crate::test_utils::{attach_journal, deterministic_rng, SequenceRngManager};
use std::collections::HashMap;
use uom::si::length::meter;

fn create_test_game() -> Game {
    create_test_game_with_player_stats(100, 50, 50, 50, 50)
}

const TEST_GOAL_WIDTH: f32 = 7.32;
const TEST_GOAL_DEPTH: f32 = 2.5;

fn add_goal_zones(field: &mut Field) {
    let width = field.width().get::<meter>();
    let length = field.length().get::<meter>();
    let x_min = (width - TEST_GOAL_WIDTH) / 2.0;
    let x_max = x_min + TEST_GOAL_WIDTH;
    field.add_zone(Zone::new(
        "goal",
        Some(Team::A),
        ZoneGeometry::Rectangle(Rectangle::from_meters(x_min, -TEST_GOAL_DEPTH, x_max, 0.0)),
    ));
    field.add_zone(Zone::new(
        "goal",
        Some(Team::B),
        ZoneGeometry::Rectangle(Rectangle::from_meters(
            x_min,
            length,
            x_max,
            length + TEST_GOAL_DEPTH,
        )),
    ));
}

fn goal_zone_center(field: &Field, team: Team) -> Point3D {
    let zone = field
        .get_zone("goal", Some(team))
        .expect("goal zone must exist");
    match &zone.geometry {
        ZoneGeometry::Rectangle(rect) => Point3D::from_meters(
            (rect.min.x.get::<meter>() + rect.max.x.get::<meter>()) / 2.0,
            0.0,
            (rect.min.z.get::<meter>() + rect.max.z.get::<meter>()) / 2.0,
        ),
        _ => panic!("goal zone must be a rectangle"),
    }
}

fn create_test_game_config(
    reaction_rate: u32,
    speed_rate: u32,
    tackle_rate: u32,
    shot_power: u32,
    shot_accuracy: u32,
) -> GameConfig {
    let mut field = Field::from_meters(100.0, 60.0, 26, 11);
    add_goal_zones(&mut field);

    let start_region = GridCell::new(1, 1).unwrap();

    let players = vec![PlayerDef::new(
        Team::A,
        1,
        "Test Player".to_string(),
        "function make_decision() return {} end".to_string(),
        HashMap::from([(TACTICAL_POSITION_BASIC.to_string(), start_region)]),
    )
    .with_reaction_rate(reaction_rate)
    .with_speed_rate(speed_rate)
    .with_tackle_rate(tackle_rate)
    .with_shot_power(shot_power)
    .with_shot_accuracy(shot_accuracy)];

    GameConfig {
        field,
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

fn create_test_game_with_player_stats(
    reaction_rate: u32,
    speed_rate: u32,
    tackle_rate: u32,
    shot_power: u32,
    shot_accuracy: u32,
) -> Game {
    let config = create_test_game_config(
        reaction_rate,
        speed_rate,
        tackle_rate,
        shot_power,
        shot_accuracy,
    );
    GameBuilder::new(config, deterministic_rng()).build()
}

/// Star-player game whose RNG draws raw values from `sequence` (repeated cyclically).
fn create_test_game_with_rng(shot_power: u32, shot_accuracy: u32, sequence: Vec<f32>) -> Game {
    let config = create_test_game_config(100, 50, 50, shot_power, shot_accuracy);
    GameBuilder::new(config, Box::new(SequenceRngManager::new(sequence))).build()
}

fn create_test_game_for_team(
    team: Team,
    shot_power: u32,
    shot_accuracy: u32,
    rng: Box<dyn crate::rng::RngManager>,
) -> Game {
    let mut config = create_test_game_config(100, 50, 50, shot_power, shot_accuracy);
    config.players[0].team = team;
    GameBuilder::new(config, rng).build()
}

fn create_test_game_with_two_players() -> Game {
    let field = Field::from_meters(100.0, 60.0, 26, 11);

    let start_region = GridCell::new(1, 1).unwrap();

    let players = vec![
        PlayerDef::new(
            Team::A,
            1,
            "Player 1".to_string(),
            "function make_decision() return {} end".to_string(),
            HashMap::from([(TACTICAL_POSITION_BASIC.to_string(), start_region)]),
        ),
        PlayerDef::new(
            Team::A,
            2,
            "Player 2".to_string(),
            "function make_decision() return {} end".to_string(),
            HashMap::from([(TACTICAL_POSITION_BASIC.to_string(), start_region)]),
        ),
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

    GameBuilder::new(config, deterministic_rng()).build()
}

#[test]
fn test_action_system_processes_stop_decision() {
    let mut game = create_test_game();
    let mut system = ActionSystem::new();

    game.state.player_states[0].velocity = Velocity3D::from_meters_per_second(5.0, 3.0, 0.0);
    game.state.player_states[0].decision = DecisionState::Pending(Decision::Stop);

    system.update(&mut game, 0.0);

    assert_eq!(
        game.state.player_states[0]
            .velocity
            .x
            .get::<meter_per_second>(),
        0.0
    );
    assert_eq!(
        game.state.player_states[0]
            .velocity
            .y
            .get::<meter_per_second>(),
        0.0
    );
    assert_eq!(
        game.state.player_states[0]
            .velocity
            .z
            .get::<meter_per_second>(),
        0.0
    );
    assert_eq!(
        game.state.player_states[0].decision,
        DecisionState::Active(Decision::Stop)
    );
}

#[test]
fn test_action_system_processes_run_to_point_decision() {
    let mut game = create_test_game();
    let mut system = ActionSystem::new();

    let target = Point3D::from_meters(10.0, 0.0, 0.0);
    game.state.player_states[0].position = Point3D::from_meters(0.0, 0.0, 0.0);
    let decision = Decision::Run(DecisionTarget::Point(target));
    game.state.player_states[0].decision = DecisionState::Pending(decision.clone());

    system.update(&mut game, 0.0);

    assert!(
        game.state.player_states[0]
            .velocity
            .x
            .get::<meter_per_second>()
            > 0.0
    );
    assert_eq!(
        game.state.player_states[0]
            .velocity
            .y
            .get::<meter_per_second>(),
        0.0
    );
    assert_eq!(
        game.state.player_states[0]
            .velocity
            .z
            .get::<meter_per_second>(),
        0.0
    );
    assert_eq!(
        game.state.player_states[0].decision,
        DecisionState::Active(decision)
    );
}

#[test]
fn test_action_system_processes_run_to_single_cell_region_decision() {
    let mut game = create_test_game();
    let mut system = ActionSystem::new();

    let cell = GridCell::new(5, 5).unwrap();
    let decision = Decision::Run(DecisionTarget::Region(Region::new(cell, cell)));
    game.state.player_states[0].decision = DecisionState::Pending(decision.clone());

    system.update(&mut game, 0.0);

    let velocity = &game.state.player_states[0].velocity;
    let vx = velocity.x.get::<meter_per_second>();
    let vy = velocity.y.get::<meter_per_second>();
    let vz = velocity.z.get::<meter_per_second>();
    let speed = (vx * vx + vy * vy + vz * vz).sqrt();

    assert!(speed > 0.0);
    assert_eq!(
        game.state.player_states[0].decision,
        DecisionState::Active(decision)
    );
}

#[test]
fn test_action_system_processes_run_to_region_decision() {
    let mut game = create_test_game();
    let mut system = ActionSystem::new();

    let region = game
        .config()
        .field
        .grid_dimensions()
        .create_region(GridCell::new(5, 5).unwrap(), GridCell::new(6, 6).unwrap())
        .unwrap();
    let decision = Decision::Run(DecisionTarget::Region(region));
    game.state.player_states[0].decision = DecisionState::Pending(decision.clone());

    system.update(&mut game, 0.0);

    let velocity = &game.state.player_states[0].velocity;
    let vx = velocity.x.get::<meter_per_second>();
    let vy = velocity.y.get::<meter_per_second>();
    let vz = velocity.z.get::<meter_per_second>();

    assert!((vx * vx + vy * vy + vz * vz).sqrt() > 0.0);
    assert_eq!(
        game.state.player_states[0].decision,
        DecisionState::Active(decision)
    );
}

#[test]
fn test_action_system_ignores_non_pending_states() {
    let cell = GridCell::new(5, 5).unwrap();
    let cases = [
        DecisionState::Idle,
        DecisionState::Requested,
        DecisionState::Active(Decision::Stop),
        DecisionState::Active(Decision::Run(DecisionTarget::Region(Region::new(
            cell, cell,
        )))),
    ];

    for initial in cases {
        let mut game = create_test_game();
        let mut system = ActionSystem::new();

        game.state.player_states[0].velocity = Velocity3D::from_meters_per_second(5.0, 3.0, 0.0);
        game.state.player_states[0].decision = initial.clone();

        system.update(&mut game, 0.0);

        assert_eq!(
            game.state.player_states[0]
                .velocity
                .x
                .get::<meter_per_second>(),
            5.0,
            "{initial:?} must not change velocity"
        );
        assert_eq!(
            game.state.player_states[0].decision, initial,
            "{initial:?} must be preserved"
        );
    }
}

#[test]
fn test_calculate_velocity_normalized() {
    let from = Point3D::from_meters(0.0, 0.0, 0.0);
    let to = Point3D::from_meters(10.0, 0.0, 0.0);

    let velocity = calculate_velocity(&from, &to, 50);

    let vx = velocity.x.get::<meter_per_second>();
    let vy = velocity.y.get::<meter_per_second>();
    let speed = (vx * vx + vy * vy).sqrt();
    assert!((speed - player_speed(50)).abs() < 0.01);
}

#[test]
fn test_kick_with_perfect_accuracy_no_variation() {
    let mut game = create_test_game_with_player_stats(100, 50, 50, 100, 100);

    game.state.ball_state.possessed_by = Some(0);
    game.state.ball_state.position = Point3D::from_meters(50.0, 30.0, 0.0);

    let target = Point3D::from_meters(60.0, 30.0, 0.0);
    game.state.player_states[0].decision = DecisionState::Pending(Decision::Kick {
        target,
        speed: kick_speed(100),
    });

    let mut system = ActionSystem::new();
    system.update(&mut game, 0.0);

    let ball_vel = &game.state.ball_state.velocity;
    let vx = ball_vel.x.get::<meter_per_second>();
    let vz = ball_vel.z.get::<meter_per_second>();

    // temperature=0 → no downward spread, accuracy=100 → no deviation
    assert!((vx - kick_speed(100)).abs() < 0.01);
    assert!(vz.abs() < 0.01);
    assert_eq!(game.state.ball_state.possessed_by, None);
    assert!(matches!(
        game.state.player_states[0].decision,
        DecisionState::Active(Decision::Kick { .. })
    ));
}

#[test]
fn test_active_kick_is_not_applied_twice() {
    let mut game = create_test_game_with_player_stats(100, 50, 50, 100, 100);
    let collection = attach_journal(&mut game);

    game.state.ball_state.possessed_by = Some(0);
    game.state.ball_state.position = Point3D::from_meters(50.0, 30.0, 0.0);
    game.state.player_states[0].decision = DecisionState::Pending(Decision::Kick {
        target: Point3D::from_meters(60.0, 30.0, 0.0),
        speed: kick_speed(100),
    });

    let mut system = ActionSystem::new();
    system.update(&mut game, 0.0);
    assert_eq!(collection.borrow().len(), 1);

    // Re-own the ball so a second application would be observable.
    game.state.ball_state.possessed_by = Some(0);
    game.state.ball_state.velocity = Velocity3D::default();
    system.update(&mut game, 0.1);

    assert_eq!(game.state.ball_state.velocity, Velocity3D::default());
    assert_eq!(
        collection.borrow().len(),
        1,
        "Active(Kick) must not re-kick"
    );
}

#[test]
fn test_kick_caps_reference_speed_to_shot_power() {
    let cases = [
        (50, 100.0, kick_speed(50)),
        (100, 17.0, 17.0),
        (100, 100.0, kick_speed(100)),
    ];

    for (shot_power, reference_speed, expected) in cases {
        let mut game = create_test_game_with_player_stats(100, 50, 50, shot_power, 100);
        game.state.ball_state.possessed_by = Some(0);
        game.state.ball_state.position = Point3D::from_meters(50.0, 30.0, 0.0);

        game.state.player_states[0].decision = DecisionState::Pending(Decision::Kick {
            target: Point3D::from_meters(60.0, 30.0, 0.0),
            speed: reference_speed,
        });

        ActionSystem::new().update(&mut game, 0.0);

        let vx = game.state.ball_state.velocity.x.get::<meter_per_second>();
        assert!(
            (vx - expected).abs() < 0.01,
            "shot_power={shot_power}, reference={reference_speed}: expected {expected} m/s, got {vx}"
        );
    }
}

#[test]
fn test_kick_speed_spread_at_accuracy_100() {
    // Raw RNG values: speed draw (1.0 = maximum downward spread), deviation (0.5 = none).
    let mut game = create_test_game_with_rng(100, 100, vec![1.0, 0.5]);

    game.state.ball_state.possessed_by = Some(0);
    game.state.ball_state.position = Point3D::from_meters(50.0, 30.0, 0.0);

    game.state.player_states[0].decision = DecisionState::Pending(Decision::Kick {
        target: Point3D::from_meters(60.0, 30.0, 0.0),
        speed: kick_speed(100),
    });

    ActionSystem::new().update(&mut game, 0.0);

    let vx = game.state.ball_state.velocity.x.get::<meter_per_second>();
    let capped = kick_speed(100);
    assert!((vx - capped * 0.95).abs() < 0.01);
    assert!(vx >= capped * 0.95 && vx <= capped);
}

#[test]
fn test_kick_speed_spread_at_accuracy_10() {
    // Raw RNG values: speed draw (1.0 = maximum downward spread), deviation (0.5 = none).
    let mut game = create_test_game_with_rng(100, 10, vec![1.0, 0.5]);

    game.state.ball_state.possessed_by = Some(0);
    game.state.ball_state.position = Point3D::from_meters(50.0, 30.0, 0.0);

    game.state.player_states[0].decision = DecisionState::Pending(Decision::Kick {
        target: Point3D::from_meters(60.0, 30.0, 0.0),
        speed: kick_speed(100),
    });

    ActionSystem::new().update(&mut game, 0.0);

    let vx = game.state.ball_state.velocity.x.get::<meter_per_second>();
    let capped = kick_speed(100);
    assert!((vx - capped * 0.75).abs() < 0.01);
    assert!(vx >= capped * 0.75 && vx <= capped);
}

#[test]
fn test_kick_with_poor_accuracy_max_deviation() {
    // Raw RNG values: speed draw (0.0 = no reduction), deviation (1.0 = max positive deviation)
    let mut game = create_test_game_with_rng(100, 10, vec![0.0, 1.0]);

    game.state.ball_state.possessed_by = Some(0);
    game.state.ball_state.position = Point3D::from_meters(50.0, 30.0, 0.0);

    let target = Point3D::from_meters(60.0, 30.0, 0.0); // Kick along X
    game.state.player_states[0].decision = DecisionState::Pending(Decision::Kick {
        target,
        speed: kick_speed(100),
    });

    let mut system = ActionSystem::new();
    system.update(&mut game, 0.0);

    let ball_vel = &game.state.ball_state.velocity;
    let vx = ball_vel.x.get::<meter_per_second>();
    let vz = ball_vel.z.get::<meter_per_second>();

    // shot_accuracy=10, rng=1.0 → +45 degrees deviation
    // 45° rotation: cos(45°)≈0.707, sin(45°)≈0.707
    let base_velocity = kick_speed(100);
    let expected_vx = base_velocity * 0.707;
    let expected_vz = base_velocity * 0.707;
    assert!((vx - expected_vx).abs() < 0.1);
    assert!((vz - expected_vz).abs() < 0.1);
    assert_eq!(game.state.ball_state.possessed_by, None);
}

#[test]
fn test_kick_without_possession_ignored() {
    let mut game = create_test_game_with_player_stats(100, 50, 50, 100, 100);

    // Player does NOT own the ball
    game.state.ball_state.possessed_by = None;
    game.state.ball_state.position = Point3D::from_meters(50.0, 30.0, 0.0);
    game.state.ball_state.velocity = Velocity3D::from_meters_per_second(1.0, 0.0, 2.0);

    let target = Point3D::from_meters(60.0, 30.0, 0.0);
    game.state.player_states[0].decision = DecisionState::Pending(Decision::Kick {
        target,
        speed: 100.0,
    });

    let mut system = ActionSystem::new();
    system.update(&mut game, 0.0);

    // Ball velocity should not change (kick ignored)
    let ball_vel = &game.state.ball_state.velocity;
    assert_eq!(ball_vel.x.get::<meter_per_second>(), 1.0);
    assert_eq!(ball_vel.z.get::<meter_per_second>(), 2.0);

    // Decision is still consumed once
    assert!(matches!(
        game.state.player_states[0].decision,
        DecisionState::Active(Decision::Kick { .. })
    ));
}

#[test]
fn test_kick_by_different_player_ignored() {
    let mut game = create_test_game_with_two_players();

    // Ball owned by player 0
    game.state.ball_state.possessed_by = Some(0);
    game.state.ball_state.position = Point3D::from_meters(50.0, 30.0, 0.0);
    game.state.ball_state.velocity = Velocity3D::default();

    // Player 1 tries to kick
    let target = Point3D::from_meters(60.0, 30.0, 0.0);
    game.state.player_states[1].decision = DecisionState::Pending(Decision::Kick {
        target,
        speed: 100.0,
    });

    let mut system = ActionSystem::new();
    system.update(&mut game, 0.0);

    // Ball velocity should not change (player 1 doesn't own ball)
    let ball_vel = &game.state.ball_state.velocity;
    assert_eq!(ball_vel.x.get::<meter_per_second>(), 0.0);
    assert_eq!(ball_vel.z.get::<meter_per_second>(), 0.0);

    // Possession should remain with player 0
    assert_eq!(game.state.ball_state.possessed_by, Some(0));

    // Decision is still consumed once
    assert!(matches!(
        game.state.player_states[1].decision,
        DecisionState::Active(Decision::Kick { .. })
    ));
}

#[test]
fn test_kick_preserves_player_velocity() {
    let mut game = create_test_game_with_player_stats(100, 50, 50, 100, 100);

    // Set player as ball owner
    game.state.ball_state.possessed_by = Some(0);
    game.state.ball_state.position = Point3D::from_meters(50.0, 30.0, 0.0);

    // Give player some velocity (running)
    let player_velocity = Velocity3D::from_meters_per_second(3.0, 0.0, 2.0);
    game.state.player_states[0].velocity = player_velocity;

    // Player kicks while running
    let target = Point3D::from_meters(60.0, 30.0, 0.0);
    game.state.player_states[0].decision = DecisionState::Pending(Decision::Kick {
        target,
        speed: 100.0,
    });

    let mut system = ActionSystem::new();
    system.update(&mut game, 0.0);

    // Ball should move
    let ball_vel = &game.state.ball_state.velocity;
    assert!(ball_vel.x.get::<meter_per_second>() > 0.0);

    // Possession should be released
    assert_eq!(game.state.ball_state.possessed_by, None);

    // Player velocity should be UNCHANGED (continues running)
    assert_eq!(
        game.state.player_states[0]
            .velocity
            .x
            .get::<meter_per_second>(),
        3.0
    );
    assert_eq!(
        game.state.player_states[0]
            .velocity
            .y
            .get::<meter_per_second>(),
        0.0
    );
    assert_eq!(
        game.state.player_states[0]
            .velocity
            .z
            .get::<meter_per_second>(),
        2.0
    );

    assert!(matches!(
        game.state.player_states[0].decision,
        DecisionState::Active(Decision::Kick { .. })
    ));
}

#[test]
fn test_kick_resets_possession_cooldown_timer() {
    // Regression test: after a kick, possession_cooldown_until must be advanced by the kick
    // cooldown so that BallPossessionSystem prevents the kicker from immediately re-acquiring
    // the ball on the next tick.
    let mut game = create_test_game_with_player_stats(100, 50, 50, 100, 100);

    game.state.ball_state.possessed_by = Some(0);
    game.state.ball_state.position = Point3D::from_meters(50.0, 0.0, 30.0);
    // Simulate an expired cooldown (well before kick)
    game.state.ball_state.possession_cooldown_until = 0.0;

    let target = Point3D::from_meters(50.0, 0.0, 60.0);
    game.state.player_states[0].decision = DecisionState::Pending(Decision::Kick {
        target,
        speed: 100.0,
    });

    let kick_timestamp = 5.0_f32;
    let mut system = ActionSystem::new();
    system.update(&mut game, kick_timestamp);

    // Possession released
    assert_eq!(game.state.ball_state.possessed_by, None);

    // Cooldown deadline must be the kick timestamp plus the kick cooldown so
    // BallPossessionSystem won't re-assign the ball to the kicker immediately.
    assert_eq!(
        game.state.ball_state.possession_cooldown_until,
        kick_timestamp + 0.2,
        "possession_cooldown_until must be advanced on kick to prevent immediate re-possession"
    );
}

#[test]
fn test_kick_outcome_is_recorded() {
    let mut game = create_test_game_with_player_stats(100, 50, 50, 100, 100);
    let collection = attach_journal(&mut game);

    game.state.ball_state.possessed_by = Some(0);
    game.state.ball_state.position = Point3D::from_meters(50.0, 0.0, 30.0);

    let target = Point3D::from_meters(50.0, 0.0, 60.0);
    game.state.player_states[0].decision = DecisionState::Pending(Decision::Kick {
        target,
        speed: 100.0,
    });

    let mut system = ActionSystem::new();
    system.update(&mut game, 3.0);

    let entries = collection.borrow().to_vec();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].timestamp, 3.0);
    assert_eq!(
        entries[0].event,
        JournalEvent::KickOutcome {
            player_index: 0,
            team: Team::A,
            number: 1,
            ball_velocity: game.state.ball_state.velocity,
        }
    );
}

#[test]
fn test_ignored_kick_is_not_recorded() {
    let mut game = create_test_game_with_player_stats(100, 50, 50, 100, 100);
    let collection = attach_journal(&mut game);

    game.state.ball_state.possessed_by = None;
    game.state.player_states[0].decision = DecisionState::Pending(Decision::Kick {
        target: Point3D::from_meters(60.0, 30.0, 0.0),
        speed: 100.0,
    });

    let mut system = ActionSystem::new();
    system.update(&mut game, 1.0);

    assert!(collection.borrow().is_empty());
}

fn assert_shot_direction(game: &Game, ball: Point3D, aim: Point3D, speed: f32) {
    let dx = aim.x.get::<meter>() - ball.x.get::<meter>();
    let dz = aim.z.get::<meter>() - ball.z.get::<meter>();
    let length = (dx * dx + dz * dz).sqrt();
    let expected =
        Velocity3D::from_meters_per_second(dx / length * speed, 0.0, dz / length * speed);
    let actual = game.state.ball_state.velocity;
    assert!(
        (actual.x.get::<meter_per_second>() - expected.x.get::<meter_per_second>()).abs() < 0.01,
        "x velocity mismatch: expected {}, got {}",
        expected.x.get::<meter_per_second>(),
        actual.x.get::<meter_per_second>()
    );
    assert_eq!(actual.y.get::<meter_per_second>(), 0.0);
    assert!(
        (actual.z.get::<meter_per_second>() - expected.z.get::<meter_per_second>()).abs() < 0.01,
        "z velocity mismatch: expected {}, got {}",
        expected.z.get::<meter_per_second>(),
        actual.z.get::<meter_per_second>()
    );
}

#[test]
fn test_shoot_at_zero_temperature_aims_at_opponent_goal_center() {
    // (team, ball z): Team A attacks goal_b (z = length), Team B attacks goal_a (z = 0).
    let cases = [(Team::A, 50.0), (Team::B, 10.0)];

    for (team, ball_z) in cases {
        let mut game = create_test_game_for_team(team, 100, 100, deterministic_rng());
        let ball = Point3D::from_meters(50.0, 0.0, ball_z);
        game.state.ball_state.possessed_by = Some(0);
        game.state.ball_state.position = ball;
        game.state.player_states[0].decision = DecisionState::Pending(Decision::Shoot);

        ActionSystem::new().update(&mut game, 1.0);

        let opponent = if team == Team::A { Team::B } else { Team::A };
        let aim = goal_zone_center(&game.config().field, opponent);
        assert_shot_direction(&game, ball, aim, kick_speed(100));
        assert_eq!(game.state.ball_state.possessed_by, None);
        assert_eq!(game.state.ball_state.possession_cooldown_until, 1.2);
        assert_eq!(
            game.state.player_states[0].decision,
            DecisionState::Active(Decision::Shoot)
        );
    }
}

#[test]
fn test_shoot_samples_goal_mouth_before_accuracy_deviation() {
    let ball = Point3D::from_meters(50.0, 0.0, 50.0);
    let goal = goal_zone_center(&game_field(), Team::B);
    let half_span = (TEST_GOAL_WIDTH / 2.0) - GOAL_POST_MARGIN;

    // Raw RNG draws: aim, speed spread, angular deviation. 0.5 keeps spread/deviation at zero.
    let cases = [
        (vec![1.0, 0.0, 0.5], 50.0 + half_span),
        (vec![0.5, 0.0, 0.5], 50.0),
        (vec![0.0, 0.0, 0.5], 50.0 - half_span),
    ];

    for (sequence, expected_aim_x) in cases {
        let mut game = create_test_game_for_team(
            Team::A,
            100,
            100,
            Box::new(SequenceRngManager::new(sequence.clone())),
        );
        game.state.ball_state.possessed_by = Some(0);
        game.state.ball_state.position = ball;
        game.state.player_states[0].decision = DecisionState::Pending(Decision::Shoot);

        ActionSystem::new().update(&mut game, 0.0);

        let aim = Point3D::from_meters(expected_aim_x, 0.0, goal.z.get::<meter>());
        assert_shot_direction(&game, ball, aim, kick_speed(100));
    }
}

fn game_field() -> Field {
    let mut field = Field::from_meters(100.0, 60.0, 26, 11);
    add_goal_zones(&mut field);
    field
}

#[test]
fn test_shoot_without_possession_is_noop_and_not_recorded() {
    let mut game = create_test_game_for_team(Team::A, 100, 100, deterministic_rng());
    let collection = attach_journal(&mut game);
    let ball_velocity = Velocity3D::from_meters_per_second(1.0, 0.0, 2.0);
    game.state.ball_state.possessed_by = None;
    game.state.ball_state.position = Point3D::from_meters(50.0, 30.0, 0.0);
    game.state.ball_state.velocity = ball_velocity;
    game.state.player_states[0].decision = DecisionState::Pending(Decision::Shoot);

    ActionSystem::new().update(&mut game, 1.0);

    assert_eq!(game.state.ball_state.velocity, ball_velocity);
    assert_eq!(game.state.ball_state.possessed_by, None);
    assert!(collection.borrow().is_empty());
    assert_eq!(
        game.state.player_states[0].decision,
        DecisionState::Active(Decision::Shoot)
    );
}
