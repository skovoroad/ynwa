use super::*;
use crate::field::zones::Point3D;
use crate::field::Field;
use crate::game::{
    BallDef, DecisionState, DecisionTarget, GameBuilder, GameConfig, PlayerDef, RefereeDef,
    REGION_START_POSITION,
};
use crate::journal::JournalEvent;
use crate::physics_util::player_speed;
use crate::region::GridCell;
use crate::systems::movement::calculate_velocity;
use crate::team::Team;
use crate::test_utils::{attach_journal, deterministic_rng, SequenceRngManager};
use std::collections::HashMap;

fn create_test_game() -> Game {
    create_test_game_with_player_stats(100, 50, 50, 50, 50)
}

fn create_test_game_config(
    reaction_rate: u32,
    speed_rate: u32,
    tackle_rate: u32,
    shot_power: u32,
    shot_accuracy: u32,
) -> GameConfig {
    let field = Field::from_meters(100.0, 60.0, 26, 11);
    let grid_dims = field.grid_dimensions();

    let start_region = grid_dims
        .create_region(GridCell::new(1, 1).unwrap(), GridCell::new(1, 1).unwrap())
        .unwrap();

    let players = vec![PlayerDef::new(
        Team::A,
        1,
        "Test Player".to_string(),
        "function make_decision() return {} end".to_string(),
        HashMap::from([(REGION_START_POSITION.to_string(), start_region)]),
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

fn create_test_game_with_two_players() -> Game {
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
        ),
        PlayerDef::new(
            Team::A,
            2,
            "Player 2".to_string(),
            "function make_decision() return {} end".to_string(),
            HashMap::from([(REGION_START_POSITION.to_string(), start_region)]),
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
fn test_action_system_processes_run_to_cell_decision() {
    let mut game = create_test_game();
    let mut system = ActionSystem::new();

    let cell = GridCell::new(5, 5).unwrap();
    let decision = Decision::Run(DecisionTarget::GridCell(cell));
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
        DecisionState::Active(Decision::Run(DecisionTarget::GridCell(cell))),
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
    // Regression test: after a kick, last_possession_change_time must be updated to the
    // current timestamp so that BallPossessionSystem's cooldown prevents the kicker from
    // immediately re-acquiring the ball on the next tick.
    let mut game = create_test_game_with_player_stats(100, 50, 50, 100, 100);

    game.state.ball_state.possessed_by = Some(0);
    game.state.ball_state.position = Point3D::from_meters(50.0, 0.0, 30.0);
    // Simulate an old possession change time (well before kick)
    game.state.ball_state.last_possession_change_time = 0.0;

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

    // Cooldown timer must equal the kick timestamp so BallPossessionSystem
    // won't re-assign the ball until at least POSSESSION_COOLDOWN seconds later.
    assert_eq!(
        game.state.ball_state.last_possession_change_time, kick_timestamp,
        "last_possession_change_time must be updated on kick to prevent immediate re-possession"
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
