use super::*;
use crate::field::zones::Point3D;
use crate::field::Field;
use crate::game::{
    BallDef, GameBuilder, GameConfig, GameStage, PlayerDef, RefereeDef, REGION_START_POSITION,
};
use crate::physics_util::{max_kick_deviation, BALL_FRICTION_DECELERATION};
use crate::region::GridCell;
use crate::team::Team;
use crate::test_utils::deterministic_rng;
use std::collections::HashMap;
use uom::si::angle::{degree, radian};

fn test_field() -> Field {
    Field::from_meters(100.0, 60.0, 26, 44)
}

fn start_region() -> crate::region::Region {
    test_field()
        .grid_dimensions()
        .create_region(GridCell::new(1, 1).unwrap(), GridCell::new(1, 1).unwrap())
        .unwrap()
}

fn player_def(team: Team, number: u32) -> PlayerDef {
    PlayerDef::new(
        team,
        number,
        format!("Player {team:?} {number}"),
        "function make_decision() return {action='stop'} end".to_string(),
        HashMap::from([(REGION_START_POSITION.to_string(), start_region())]),
    )
}

/// Builds a Play-stage game with one player per `(team, position)` entry.
fn game_with_players(players: &[(Team, Point3D)]) -> Game {
    let config = GameConfig {
        field: test_field(),
        players: players
            .iter()
            .enumerate()
            .map(|(index, (team, _))| player_def(*team, index as u32 + 1))
            .collect(),
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: crate::game::ScriptingConfig::empty(),
    };

    let mut game = GameBuilder::new(config, deterministic_rng())
        .with_stage(GameStage::Play)
        .build();
    for (index, (_, position)) in players.iter().enumerate() {
        game.state.player_states[index].position = *position;
    }
    game
}

fn free_ball(game: &mut Game, position: Point3D, velocity: (f32, f32), team: Option<Team>) {
    game.state.ball_state.position = position;
    game.state.ball_state.velocity =
        crate::field::zones::Velocity3D::from_meters_per_second(velocity.0, 0.0, velocity.1);
    game.state.ball_state.possessed_by = None;
    game.state.ball_state.last_possessing_team = team;
}

fn ball_speed(velocity: (f32, f32)) -> f32 {
    (velocity.0 * velocity.0 + velocity.1 * velocity.1).sqrt()
}

fn stopping_distance(velocity: (f32, f32)) -> f32 {
    ball_speed(velocity) * ball_speed(velocity) / (2.0 * BALL_FRICTION_DECELERATION)
}

/// Point at `distance` meters from `origin` along an angle in the XZ plane,
/// where 0° is the +Z axis and 90° is the +X axis.
fn point_at(origin: Point3D, angle_deg: f32, distance: f32) -> Point3D {
    let angle = angle_deg.to_radians();
    Point3D::from_meters(
        origin.x.get::<uom::si::length::meter>() + distance * angle.sin(),
        0.0,
        origin.z.get::<uom::si::length::meter>() + distance * angle.cos(),
    )
}

#[test]
fn possessed_ball_returns_owners_team_regardless_of_velocity() {
    let ball = Point3D::from_meters(50.0, 0.0, 30.0);
    for velocity in [(0.0, 0.0), (10.0, 0.0), (-5.0, 3.0)] {
        for team in [Team::A, Team::B] {
            let mut game = game_with_players(&[(team, Point3D::from_meters(50.0, 0.0, 30.0))]);
            free_ball(&mut game, ball, velocity, Some(team.opposite()));
            game.state.ball_state.possessed_by = Some(0);
            assert_eq!(ball_control_team(&game), Some(team));
        }
    }
}

#[test]
fn free_ball_without_last_possessor_is_free() {
    let mut game = game_with_players(&[(Team::A, Point3D::from_meters(55.0, 0.0, 40.0))]);
    free_ball(
        &mut game,
        Point3D::from_meters(50.0, 0.0, 30.0),
        (10.0, 0.0),
        None,
    );
    assert_eq!(ball_control_team(&game), None);
}

#[test]
fn stopped_or_slow_free_ball_is_free_even_with_teammate_ahead() {
    for velocity in [(0.0, 0.0), (0.0, 0.99)] {
        let mut game = game_with_players(&[(Team::A, Point3D::from_meters(50.0, 0.0, 35.0))]);
        free_ball(
            &mut game,
            Point3D::from_meters(50.0, 0.0, 30.0),
            velocity,
            Some(Team::A),
        );
        assert_eq!(
            ball_control_team(&game),
            None,
            "velocity {velocity:?} must be below the control threshold"
        );
    }
}

#[test]
fn free_ball_at_min_speed_is_evaluated_by_sector() {
    let mut game = game_with_players(&[(Team::A, Point3D::from_meters(50.0, 0.0, 31.0))]);
    free_ball(
        &mut game,
        Point3D::from_meters(50.0, 0.0, 30.0),
        (0.0, BALL_CONTROL_MIN_SPEED),
        Some(Team::A),
    );
    assert_eq!(ball_control_team(&game), Some(Team::A));
}

#[test]
fn angular_boundaries_match_max_kick_deviation() {
    let ball = Point3D::from_meters(50.0, 0.0, 30.0);
    let velocity = (0.0, 10.0);
    let half_angle = max_kick_deviation(BALL_CONTROL_REFERENCE_ACCURACY).get::<degree>();

    let cases = [
        ("dead_ahead", 0.0, Some(Team::A)),
        ("inside_boundary", half_angle - 0.5, Some(Team::A)),
        ("outside_boundary", half_angle + 0.5, None),
    ];

    for (label, angle, expected) in cases {
        let position = point_at(ball, angle, 10.0);
        let mut game = game_with_players(&[(Team::A, position)]);
        free_ball(&mut game, ball, velocity, Some(Team::A));
        assert_eq!(
            ball_control_team(&game),
            expected,
            "{label}: angle {angle}°, half_angle {half_angle}°"
        );
    }
}

#[test]
fn reach_boundaries_cover_stopping_distance_plus_extra_reach() {
    let ball = Point3D::from_meters(50.0, 0.0, 30.0);
    let velocity = (0.0, 10.0);
    let stop = stopping_distance(velocity);
    let max_reach = stop + BALL_CONTROL_EXTRA_REACH_METERS;

    let cases = [
        ("inside_stop", stop - 2.0, Some(Team::A)),
        ("inside_extra_reach", stop + 2.0, Some(Team::A)),
        ("beyond_extra_reach", max_reach + 0.5, None),
    ];

    for (label, distance, expected) in cases {
        let position = point_at(ball, 0.0, distance);
        let mut game = game_with_players(&[(Team::A, position)]);
        free_ball(&mut game, ball, velocity, Some(Team::A));
        assert_eq!(
            ball_control_team(&game),
            expected,
            "{label}: distance {distance}, stop {stop}, max_reach {max_reach}"
        );
    }
}

#[test]
fn players_behind_the_ball_are_excluded() {
    let ball = Point3D::from_meters(50.0, 0.0, 30.0);
    let velocity = (0.0, 10.0);

    // Directly behind the ball (proj < 0).
    let behind = Point3D::from_meters(50.0, 0.0, 25.0);
    let mut game = game_with_players(&[(Team::A, behind)]);
    free_ball(&mut game, ball, velocity, Some(Team::A));
    assert_eq!(ball_control_team(&game), None);

    // Exactly at the ball position (dist == 0).
    let at_ball = Point3D::from_meters(50.0, 0.0, 30.0);
    let mut game = game_with_players(&[(Team::A, at_ball)]);
    free_ball(&mut game, ball, velocity, Some(Team::A));
    assert_eq!(ball_control_team(&game), None);
}

#[test]
fn opponent_in_sector_does_not_cancel_teammate_control() {
    let ball = Point3D::from_meters(50.0, 0.0, 30.0);
    let velocity = (0.0, 10.0);

    let teammate = Point3D::from_meters(50.0, 0.0, 38.0);
    let opponent = Point3D::from_meters(50.0, 0.0, 34.0);
    let mut game = game_with_players(&[(Team::A, teammate), (Team::B, opponent)]);
    free_ball(&mut game, ball, velocity, Some(Team::A));
    assert_eq!(ball_control_team(&game), Some(Team::A));
}

#[test]
fn opponent_only_or_empty_sector_is_free() {
    let ball = Point3D::from_meters(50.0, 0.0, 30.0);
    let velocity = (0.0, 10.0);

    // Only an opponent inside the sector.
    let opponent = Point3D::from_meters(50.0, 0.0, 38.0);
    let mut game = game_with_players(&[(Team::B, opponent)]);
    free_ball(&mut game, ball, velocity, Some(Team::A));
    assert_eq!(ball_control_team(&game), None);

    // No players inside the sector.
    let mut game = game_with_players(&[(Team::A, Point3D::from_meters(50.0, 0.0, 25.0))]);
    free_ball(&mut game, ball, velocity, Some(Team::A));
    assert_eq!(ball_control_team(&game), None);
}

#[test]
fn diagonal_velocity_and_team_b_are_symmetric() {
    let ball = Point3D::from_meters(50.0, 0.0, 30.0);
    let velocity = (3.0, 4.0);
    let speed = ball_speed(velocity);

    for team in [Team::A, Team::B] {
        let dir_x = velocity.0 / speed;
        let dir_z = velocity.1 / speed;
        let ahead = Point3D::from_meters(50.0 + dir_x * 5.0, 0.0, 30.0 + dir_z * 5.0);
        let behind = Point3D::from_meters(50.0 - dir_x * 5.0, 0.0, 30.0 - dir_z * 5.0);

        let mut game = game_with_players(&[(team, ahead)]);
        free_ball(&mut game, ball, velocity, Some(team));
        assert_eq!(ball_control_team(&game), Some(team));

        let mut game = game_with_players(&[(team, behind)]);
        free_ball(&mut game, ball, velocity, Some(team));
        assert_eq!(ball_control_team(&game), None);
    }
}

#[test]
fn ball_speed_uses_planar_velocity_only() {
    // Vertical velocity must not count toward the control threshold.
    let mut game = game_with_players(&[(Team::A, Point3D::from_meters(50.0, 0.0, 35.0))]);
    game.state.ball_state.position = Point3D::from_meters(50.0, 0.0, 30.0);
    game.state.ball_state.velocity =
        crate::field::zones::Velocity3D::from_meters_per_second(0.0, 50.0, 0.0);
    game.state.ball_state.possessed_by = None;
    game.state.ball_state.last_possessing_team = Some(Team::A);
    assert_eq!(ball_control_team(&game), None);
}

fn ball_state(
    position: Point3D,
    velocity: (f32, f32),
    possessed_by: Option<usize>,
    last_possessing_team: Option<Team>,
) -> crate::game::BallState {
    crate::game::BallState {
        position,
        velocity: crate::field::zones::Velocity3D::from_meters_per_second(
            velocity.0, 0.0, velocity.1,
        ),
        possessed_by,
        possession_cooldown_until: 0.0,
        last_possessing_team,
    }
}

#[test]
fn ball_control_sector_is_absent_for_possessed_ball() {
    for team in [Team::A, Team::B] {
        let state = ball_state(
            Point3D::from_meters(50.0, 0.0, 30.0),
            (10.0, 0.0),
            Some(0),
            Some(team),
        );
        assert_eq!(ball_control_sector(&state), None);
    }
}

#[test]
fn ball_control_sector_is_absent_without_last_possessing_team() {
    let state = ball_state(
        Point3D::from_meters(50.0, 0.0, 30.0),
        (10.0, 0.0),
        None,
        None,
    );
    assert_eq!(ball_control_sector(&state), None);
}

#[test]
fn ball_control_sector_is_absent_below_min_speed() {
    for velocity in [(0.0, 0.0), (0.0, 0.99)] {
        let state = ball_state(
            Point3D::from_meters(50.0, 0.0, 30.0),
            velocity,
            None,
            Some(Team::A),
        );
        assert_eq!(ball_control_sector(&state), None, "velocity {velocity:?}");
    }
}

#[test]
fn ball_control_sector_geometry_matches_ball_motion() {
    let position = Point3D::from_meters(50.0, 0.0, 30.0);
    for (velocity, team) in [((0.0, 10.0), Team::A), ((3.0, 4.0), Team::B)] {
        let state = ball_state(position, velocity, None, Some(team));
        let sector = ball_control_sector(&state).expect("free moving ball has a sector");
        let speed = ball_speed(velocity);

        assert_eq!(sector.apex_x, 50.0);
        assert_eq!(sector.apex_z, 30.0);
        assert!((sector.dir_x - velocity.0 / speed).abs() < 1e-6);
        assert!((sector.dir_z - velocity.1 / speed).abs() < 1e-6);
        assert!(
            (sector.half_angle
                - max_kick_deviation(BALL_CONTROL_REFERENCE_ACCURACY).get::<radian>())
            .abs()
                < 1e-6
        );
        assert!(
            (sector.radius
                - (speed * speed / (2.0 * BALL_FRICTION_DECELERATION)
                    + BALL_CONTROL_EXTRA_REACH_METERS))
                .abs()
                < 1e-6
        );
        assert_eq!(sector.team, team);
    }
}
