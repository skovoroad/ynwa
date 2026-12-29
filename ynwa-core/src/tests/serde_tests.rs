//! Round-trip tests for serialization of core configuration types.

use crate::field::zones::{Arc, Circle, Point3D, PointZone, Rectangle, Velocity3D, ZoneGeometry};
use crate::field::{Field, FieldBuilder, Zone};
use crate::game::{
    BallDef, Decision, DecisionTarget, Game, GameBuilder, GameConfig, GameStage, PlayerDef,
    RefereeDef, ScriptingConfig, StatSet, TACTICAL_POSITION_BASIC,
};
use crate::region::{GridCell, GridDimensions, Region};
use crate::team::Team;
use crate::test_utils::deterministic_rng;
use serde::{de::DeserializeOwned, Serialize};
use std::collections::{HashMap, HashSet};
use std::f32::consts::PI;

fn round_trip<T: Serialize + DeserializeOwned>(value: &T) -> T {
    let json = serde_json::to_string(value).expect("serialize to JSON");
    serde_json::from_str(&json).expect("deserialize from JSON")
}

fn assert_round_trip<T>(value: T)
where
    T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
{
    assert_eq!(round_trip(&value), value);
}

fn cell(col: u32, row: u32) -> GridCell {
    GridCell::new(col, row).expect("valid cell")
}

fn test_region() -> Region {
    Region::new(cell(1, 2), cell(3, 4))
}

/// Arc angles are derived with `atan2`, exactly as `field_builder` does, so the tests cover values
/// that are not representable in degrees without loss.
fn penalty_arc() -> Arc {
    let dz = 18.307_69f32 - 11.0;
    let dx = (9.15f32 * 9.15 - dz * dz).sqrt();
    Arc::from_radians(34.0, 11.0, 9.15, dz.atan2(dx), dz.atan2(-dx))
}

fn test_field() -> Field {
    FieldBuilder::from_meters(68.0, 104.6, 26, 40)
        .with_zone(Zone::new(
            "goal",
            Some(Team::A),
            ZoneGeometry::Rectangle(Rectangle::from_meters(0.0, 30.0, 2.0, 38.0)),
        ))
        .with_zone(Zone::new(
            "goal",
            Some(Team::B),
            ZoneGeometry::Rectangle(Rectangle::from_meters(66.0, 30.0, 68.0, 38.0)),
        ))
        .with_zone(Zone::new(
            "center_circle",
            None,
            ZoneGeometry::Circle(Circle::from_meters(34.0, 52.3, 9.15)),
        ))
        .with_zone(Zone::new(
            "kick_off",
            None,
            ZoneGeometry::Point(PointZone::from_meters(34.0, 52.3)),
        ))
        .with_zone(Zone::new(
            "penalty_arc",
            Some(Team::A),
            ZoneGeometry::Arc(penalty_arc()),
        ))
        .build()
}

fn test_player_def(team: Team, number: u32) -> PlayerDef {
    PlayerDef::new(
        team,
        number,
        format!("Player {:?}{}", team, number),
        "function make_decision() return { action = 'stop' } end".to_string(),
        HashMap::from([
            (TACTICAL_POSITION_BASIC.to_string(), cell(1, 2)),
            ("attack".to_string(), cell(10, 10)),
        ]),
    )
    .with_reaction_rate(70)
    .with_speed_rate(80)
    .with_shot_power(90)
    .with_set_piece_roles(HashSet::from([
        "goal kick own".to_string(),
        "corner own".to_string(),
    ]))
}

fn test_game_config() -> GameConfig {
    GameConfig {
        field: test_field(),
        players: vec![test_player_def(Team::A, 9), test_player_def(Team::B, 1)],
        ball: BallDef {
            initial_position: Point3D::on_ground(34.0, 52.3),
        },
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: ScriptingConfig {
            core_preamble: "core".to_string(),
            stdlib_preamble: "stdlib".to_string(),
        },
    }
}

#[test]
fn point3d_is_serialized_in_meters() {
    let point = Point3D::from_meters(1.5, 2.0, -3.25);

    assert_eq!(
        serde_json::to_value(point).unwrap(),
        serde_json::json!({"x": 1.5, "y": 2.0, "z": -3.25})
    );
    assert_round_trip(point);
}

#[test]
fn velocity3d_is_serialized_in_meters_per_second() {
    let velocity = Velocity3D::from_meters_per_second(0.5, 0.0, -1.25);

    assert_eq!(
        serde_json::to_value(velocity).unwrap(),
        serde_json::json!({"x": 0.5, "y": 0.0, "z": -1.25})
    );
    assert_round_trip(velocity);
}

#[test]
fn rectangle_round_trip() {
    assert_round_trip(Rectangle::from_meters(0.0, 0.0, 16.5, 40.0));
}

#[test]
fn circle_round_trip() {
    let circle = Circle::from_meters(34.0, 52.3, 9.15);

    let json: serde_json::Value =
        serde_json::from_str(&serde_json::to_string(&circle).unwrap()).unwrap();
    assert!((json["radius"].as_f64().unwrap() - 9.15).abs() < 1e-3);
    assert_round_trip(circle);
}

#[test]
fn arc_is_serialized_in_radians() {
    let arc = Arc::from_radians(10.0, 10.0, 5.0, 0.5, 1.0);

    let json = serde_json::to_value(&arc).unwrap();
    assert_eq!(json["radius"], serde_json::json!(5.0));
    assert_eq!(json["start_angle"].as_f64().unwrap() as f32, 0.5);
    assert_eq!(json["end_angle"].as_f64().unwrap() as f32, 1.0);
    assert_round_trip(arc);
}

#[test]
fn arc_round_trip_from_radians() {
    assert_round_trip(Arc::from_radians(0.0, 0.0, 5.0, 0.0, PI / 2.0));
}

#[test]
fn arc_round_trip_from_atan2_angles() {
    assert_round_trip(penalty_arc());
}

#[test]
fn point_zone_round_trip() {
    assert_round_trip(PointZone::from_meters(1.0, 2.0));
}

#[test]
fn zone_geometry_variants_round_trip() {
    let geometries = [
        ZoneGeometry::Rectangle(Rectangle::from_meters(0.0, 0.0, 10.0, 20.0)),
        ZoneGeometry::Circle(Circle::from_meters(5.0, 5.0, 3.0)),
        ZoneGeometry::Arc(penalty_arc()),
        ZoneGeometry::Point(PointZone::from_meters(1.0, 2.0)),
    ];

    for geometry in geometries {
        assert_round_trip(geometry);
    }
}

#[test]
fn zone_round_trips_with_and_without_team() {
    let zones = [
        Zone::new(
            "penalty_area",
            Some(Team::A),
            ZoneGeometry::Rectangle(Rectangle::from_meters(0.0, 0.0, 16.5, 40.0)),
        ),
        Zone::new(
            "center_circle",
            None,
            ZoneGeometry::Circle(Circle::from_meters(34.0, 52.3, 9.15)),
        ),
    ];

    for zone in zones {
        assert_round_trip(zone);
    }
}

#[test]
fn field_round_trip_preserves_dimensions_and_zones() {
    let field = test_field();

    let restored = round_trip(&field);

    assert_eq!(restored, field);
    assert_eq!(restored.zones().len(), 5);
    assert!(restored.get_zone("goal", Some(Team::B)).is_some());
}

#[test]
fn field_serialization_is_independent_of_zone_insertion_order() {
    let forward = test_field();
    let backward = FieldBuilder::from_meters(68.0, 104.6, 26, 40)
        .with_zone(Zone::new(
            "penalty_arc",
            Some(Team::A),
            ZoneGeometry::Arc(penalty_arc()),
        ))
        .with_zone(Zone::new(
            "kick_off",
            None,
            ZoneGeometry::Point(PointZone::from_meters(34.0, 52.3)),
        ))
        .with_zone(Zone::new(
            "center_circle",
            None,
            ZoneGeometry::Circle(Circle::from_meters(34.0, 52.3, 9.15)),
        ))
        .with_zone(Zone::new(
            "goal",
            Some(Team::B),
            ZoneGeometry::Rectangle(Rectangle::from_meters(66.0, 30.0, 68.0, 38.0)),
        ))
        .with_zone(Zone::new(
            "goal",
            Some(Team::A),
            ZoneGeometry::Rectangle(Rectangle::from_meters(0.0, 30.0, 2.0, 38.0)),
        ))
        .build();

    assert_eq!(
        serde_json::to_string(&forward).unwrap(),
        serde_json::to_string(&backward).unwrap()
    );
}

#[test]
fn grid_dimensions_round_trip() {
    assert_round_trip(GridDimensions::new(26, 40));
}

#[test]
fn grid_cells_round_trip() {
    for cell in [cell(1, 1), cell(26, 40), cell(33, 7)] {
        assert_round_trip(cell);
    }
}

#[test]
fn regions_round_trip() {
    let regions = [
        Region::new(cell(1, 1), cell(2, 2)),
        Region::new(cell(15, 22), cell(15, 22)),
    ];

    for region in regions {
        assert_round_trip(region);
    }
}

#[test]
fn teams_round_trip() {
    for team in [Team::A, Team::B] {
        assert_round_trip(team);
    }
}

#[test]
fn game_stages_round_trip() {
    let stages = [
        GameStage::Play,
        GameStage::Setup("throw in".to_string()),
        GameStage::Setup("kick off".to_string()),
        GameStage::Restart("corner".to_string()),
    ];

    for stage in stages {
        assert_round_trip(stage);
    }
}

#[test]
fn decisions_round_trip() {
    let decisions = [
        Decision::Run(DecisionTarget::Region(test_region())),
        Decision::Run(DecisionTarget::Region(Region::new(
            cell(13, 22),
            cell(13, 22),
        ))),
        Decision::Run(DecisionTarget::Point(Point3D::on_ground(10.0, 20.0))),
        Decision::Stop,
        Decision::Kick {
            target: Point3D::from_meters(34.0, 0.0, 52.3),
            speed: 17.0,
        },
        Decision::Shoot,
    ];

    for decision in decisions {
        assert_round_trip(decision);
    }
}

#[test]
fn player_def_round_trip() {
    assert_round_trip(test_player_def(Team::A, 9));
}

#[test]
fn player_def_serialization_is_independent_of_collection_order() {
    let forward = test_player_def(Team::B, 2);

    let mut tactical_positions = HashMap::new();
    tactical_positions.insert("attack".to_string(), cell(10, 10));
    tactical_positions.insert(TACTICAL_POSITION_BASIC.to_string(), cell(1, 2));
    let backward = PlayerDef::new(
        Team::B,
        2,
        "Player B2".to_string(),
        "function make_decision() return { action = 'stop' } end".to_string(),
        tactical_positions,
    )
    .with_reaction_rate(70)
    .with_speed_rate(80)
    .with_shot_power(90)
    .with_set_piece_roles(HashSet::from([
        "corner own".to_string(),
        "goal kick own".to_string(),
    ]));

    let json = serde_json::to_string(&forward).unwrap();
    assert_eq!(json, serde_json::to_string(&backward).unwrap());
    assert!(json.find("\"attack\"").unwrap() < json.find("\"basic\"").unwrap());
    assert!(json.find("\"corner own\"").unwrap() < json.find("\"goal kick own\"").unwrap());
}

#[test]
fn ball_def_round_trip() {
    assert_round_trip(BallDef {
        initial_position: Point3D::on_ground(34.0, 52.3),
    });
}

#[test]
fn referee_def_round_trip() {
    assert_round_trip(RefereeDef::default());
}

#[test]
fn scripting_config_round_trip() {
    assert_round_trip(test_game_config().scripting);
}

#[test]
fn scripting_config_serializes_only_system_preambles() {
    let json = serde_json::to_value(test_game_config().scripting).unwrap();
    let keys: Vec<&str> = json
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(keys, ["core_preamble", "stdlib_preamble"]);
}

#[test]
fn game_config_round_trip() {
    assert_round_trip(test_game_config());
}

fn test_game() -> Game {
    GameBuilder::new(test_game_config(), deterministic_rng()).build()
}

#[test]
fn game_state_round_trip_preserves_all_fields() {
    let mut game = test_game();
    game.state.elapsed_time = 1.25;
    game.state
        .team_stats
        .get_mut(&Team::A)
        .unwrap()
        .set("score", 2.0);
    game.state.player_states[0].velocity = Velocity3D::from_meters_per_second(1.0, 0.0, -2.0);
    game.state.ball_state.possessed_by = Some(0);
    game.state.restart_position = Some(Point3D::on_ground(1.0, 2.0));
    game.state.restart_team = Some(Team::B);

    assert_round_trip(game.state().clone());
}

#[test]
fn stat_set_serialization_is_independent_of_insertion_order() {
    let mut forward = StatSet::default();
    forward.set("score", 1.0);
    forward.set("shots", 2.0);
    forward.set("possession", 3.0);

    let mut backward = StatSet::default();
    backward.set("possession", 3.0);
    backward.set("shots", 2.0);
    backward.set("score", 1.0);

    assert_eq!(
        serde_json::to_string(&forward).unwrap(),
        serde_json::to_string(&backward).unwrap()
    );
    assert_eq!(forward, backward);
}

#[test]
fn team_stats_serialization_is_independent_of_insertion_order() {
    let mut forward = test_game().state().clone();
    forward.team_stats.clear();
    forward.team_stats.insert(Team::A, StatSet::default());
    forward.team_stats.insert(Team::B, StatSet::default());

    let mut backward = test_game().state().clone();
    backward.team_stats.clear();
    backward.team_stats.insert(Team::B, StatSet::default());
    backward.team_stats.insert(Team::A, StatSet::default());

    assert_eq!(
        serde_json::to_string(&forward).unwrap(),
        serde_json::to_string(&backward).unwrap()
    );
}
