use crate::replay_sampler::{ReplaySampler, DEFAULT_SAMPLE_RATE_HZ};
use std::collections::{BTreeMap, HashMap};
use ynwa_core::field::zones::{Arc, Circle, Point3D, PointZone, Rectangle, ZoneGeometry};
use ynwa_core::field::{Field, FieldBuilder, Zone};
use ynwa_core::game::{
    BallDef, Game, GameBuilder, GameConfig, GameStage, PlayerDef, RefereeDef, ScriptingConfig,
    TACTICAL_POSITION_BASIC,
};
use ynwa_core::region::GridCell;
use ynwa_core::rng::{DefaultRngManager, RngConfig, RngManager};
use ynwa_core::team::Team;
use ynwa_replay_format::{MatchReplay, ReplayEvent, ReplayStage, ReplayZoneGeometry};

const TIMESTEP: f32 = 1.0 / 60.0;

fn deterministic_rng() -> Box<dyn RngManager> {
    Box::new(DefaultRngManager::new(RngConfig::new(0.0, Some(42))))
}

fn player_def(team: Team, number: u32, name: &str) -> PlayerDef {
    PlayerDef::new(
        team,
        number,
        name.to_string(),
        String::new(),
        HashMap::from([(
            TACTICAL_POSITION_BASIC.to_string(),
            GridCell::new(1, 1).unwrap(),
        )]),
    )
}

fn config_with(field: Field, players: Vec<PlayerDef>) -> GameConfig {
    GameConfig {
        field,
        players,
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: ScriptingConfig::empty(),
    }
}

fn base_config() -> GameConfig {
    config_with(
        Field::from_meters(60.0, 100.0, 26, 44),
        vec![
            player_def(Team::A, 9, "Striker"),
            player_def(Team::B, 1, "Keeper"),
        ],
    )
}

fn game_with_config(config: GameConfig) -> Game {
    GameBuilder::new(config, deterministic_rng()).build()
}

fn base_game() -> Game {
    game_with_config(base_config())
}

fn elapsed_ms(steps: u32) -> u32 {
    ((steps as f32 * TIMESTEP) * 1000.0).round() as u32
}

fn stage_changes(replay: &MatchReplay) -> Vec<(u32, ReplayStage)> {
    replay
        .events
        .iter()
        .filter_map(|event| match event {
            ReplayEvent::StageChange {
                timestamp_ms,
                stage,
            } => Some((*timestamp_ms, *stage)),
            ReplayEvent::StatsSnapshot { .. } => None,
        })
        .collect()
}

#[test]
fn quantizes_player_and_ball_positions_with_canonical_axes() {
    let cases = [
        ((12.346, 3.251, 67.894), (1235, 325, 6789)),
        ((-5.0, 0.0, 50.0), (-500, 0, 5000)),
        ((0.0, 0.0, -2.44), (0, 0, -244)),
        ((1.236, 0.556, 2.344), (124, 56, 234)),
        ((400.0, 400.0, 400.0), (i16::MAX, i16::MAX, i16::MAX)),
        ((-400.0, -400.0, -400.0), (i16::MIN, i16::MIN, i16::MIN)),
    ];

    for ((x, y, z), (expected_x, expected_y, expected_z)) in cases {
        let mut game = base_game();
        let position = Point3D::from_meters(x, y, z);
        game.state.player_states[0].position = position;
        game.state.ball_state.position = position;

        let replay = ReplaySampler::new(&game, DEFAULT_SAMPLE_RATE_HZ).finish(&game);

        assert_eq!(replay.frames.len(), 1);
        let frame = &replay.frames[0];
        assert_eq!(
            (frame.players[0].x_cm, frame.players[0].z_cm),
            (expected_x, expected_z),
            "player axes for ({x}, {y}, {z})"
        );
        assert_eq!(
            (frame.ball.x_cm, frame.ball.y_cm, frame.ball.z_cm),
            (expected_x, expected_y, expected_z),
            "ball axes for ({x}, {y}, {z})"
        );
    }
}

#[test]
fn ball_owner_maps_possession_index_or_none() {
    let cases = [(None, None), (Some(0), Some(0)), (Some(1), Some(1))];

    for (possessed_by, expected) in cases {
        let mut game = base_game();
        game.state.ball_state.possessed_by = possessed_by;

        let replay = ReplaySampler::new(&game, DEFAULT_SAMPLE_RATE_HZ).finish(&game);

        assert_eq!(replay.frames[0].ball_owner, expected);
    }
}

#[test]
fn header_projects_metadata_and_deterministically_sorted_zones() {
    let field = FieldBuilder::from_meters(60.0, 100.0, 26, 44)
        .with_zone(Zone::new(
            "penalty_area",
            Some(Team::B),
            ZoneGeometry::Rectangle(Rectangle::from_meters(0.0, 0.0, 16.5, 40.0)),
        ))
        .with_zone(Zone::new(
            "penalty_area",
            Some(Team::A),
            ZoneGeometry::Rectangle(Rectangle::from_meters(0.0, 0.0, 16.5, 40.0)),
        ))
        .with_zone(Zone::new(
            "center_circle",
            None,
            ZoneGeometry::Circle(Circle::from_meters(30.0, 50.0, 9.15)),
        ))
        .with_zone(Zone::new(
            "penalty_arc",
            Some(Team::A),
            ZoneGeometry::Arc(Arc::from_radians(11.0, 50.0, 9.15, 0.0, 1.5)),
        ))
        .with_zone(Zone::new(
            "center_spot",
            None,
            ZoneGeometry::Point(PointZone::from_meters(30.0, 50.0)),
        ))
        .build();
    let config = config_with(
        field,
        vec![
            player_def(Team::B, 1, "Keeper"),
            player_def(Team::A, 9, "Striker"),
        ],
    );
    let game = game_with_config(config);

    let replay = ReplaySampler::new(&game, DEFAULT_SAMPLE_RATE_HZ).finish(&game);
    let header = replay.header;

    assert_eq!(header.width_cm, 6000);
    assert_eq!(header.length_cm, 10000);
    assert_eq!(header.sample_rate_hz, DEFAULT_SAMPLE_RATE_HZ);
    assert_eq!(header.duration_ms, 0);
    assert_eq!(
        header
            .teams
            .iter()
            .map(|team| (team.team_id.as_str(), team.display_name.as_str()))
            .collect::<Vec<_>>(),
        vec![("team_a", "Team A"), ("team_b", "Team B")]
    );
    assert_eq!(
        header
            .players
            .iter()
            .map(|player| (player.team_index, player.number, player.name.as_str()))
            .collect::<Vec<_>>(),
        vec![(1, 1, "Keeper"), (0, 9, "Striker")]
    );

    let zone_keys: Vec<(&str, Option<u8>)> = header
        .zones
        .iter()
        .map(|zone| (zone.name.as_str(), zone.team_index))
        .collect();
    assert_eq!(
        zone_keys,
        vec![
            ("center_circle", None),
            ("center_spot", None),
            ("penalty_arc", Some(0)),
            ("penalty_area", Some(0)),
            ("penalty_area", Some(1)),
        ]
    );
    assert_eq!(
        header.zones[0].geometry,
        ReplayZoneGeometry::Circle {
            center_x_cm: 3000,
            center_z_cm: 5000,
            radius_cm: 915,
        }
    );
    assert_eq!(
        header.zones[1].geometry,
        ReplayZoneGeometry::Point {
            x_cm: 3000,
            z_cm: 5000,
        }
    );
    match header.zones[2].geometry {
        ReplayZoneGeometry::Arc {
            center_x_cm,
            center_z_cm,
            radius_cm,
            start_angle_rad,
            end_angle_rad,
        } => {
            assert_eq!((center_x_cm, center_z_cm, radius_cm), (1100, 5000, 915));
            assert!((start_angle_rad - 0.0).abs() < 1e-6);
            assert!((end_angle_rad - 1.5).abs() < 1e-6);
        }
        ref other => panic!("expected arc, got {other:?}"),
    }
    assert_eq!(
        header.zones[3].geometry,
        ReplayZoneGeometry::Rectangle {
            min_x_cm: 0,
            min_z_cm: 0,
            max_x_cm: 1650,
            max_z_cm: 4000,
        }
    );
    assert_eq!(header.zones[4].geometry, header.zones[3].geometry);
}

#[test]
fn samples_fixed_rate_without_drift_and_captures_final_state_once() {
    let cases = [0u32, 1, 2, 3, 4, 6, 9, 60];

    for steps in cases {
        let mut game = base_game();
        game.state.player_states[0].position = Point3D::from_meters(0.0, 0.0, 50.0);
        let mut sampler = ReplaySampler::new(&game, DEFAULT_SAMPLE_RATE_HZ);

        for step in 1..=steps {
            game.state.player_states[0].position = Point3D::from_meters(step as f32, 0.0, 50.0);
            game.step(TIMESTEP);
            sampler.sample(&game);
        }
        let replay = sampler.finish(&game);

        let mut expected_timestamps = vec![0];
        expected_timestamps.extend((1..=steps).filter(|step| step % 3 == 0).map(elapsed_ms));
        if steps % 3 != 0 {
            expected_timestamps.push(elapsed_ms(steps));
        }

        let timestamps: Vec<u32> = replay
            .frames
            .iter()
            .map(|frame| frame.timestamp_ms)
            .collect();
        assert_eq!(timestamps, expected_timestamps, "steps = {steps}");
        assert_eq!(
            replay.header.duration_ms,
            elapsed_ms(steps),
            "steps = {steps}"
        );

        let final_x_cm = replay.frames[0].players[0].x_cm;
        assert_eq!(final_x_cm, 0, "initial frame for steps = {steps}");
        let last_frame = replay.frames.last().unwrap();
        assert_eq!(
            (last_frame.players[0].x_cm, last_frame.players[0].z_cm),
            (steps as i16 * 100, 5000),
            "final frame for steps = {steps}"
        );
    }
}

#[test]
fn coarse_timestep_captures_single_frame_per_sample_call() {
    let cases = [
        (0.2, 2, vec![0, 200, 400]),
        (0.3, 1, vec![0, 300]),
        (0.075, 2, vec![0, 75, 150]),
    ];

    for (timestep, steps, expected_timestamps) in cases {
        let mut game = base_game();
        let mut sampler = ReplaySampler::new(&game, DEFAULT_SAMPLE_RATE_HZ);

        for _ in 0..steps {
            game.step(timestep);
            sampler.sample(&game);
        }
        let replay = sampler.finish(&game);

        let timestamps: Vec<u32> = replay
            .frames
            .iter()
            .map(|frame| frame.timestamp_ms)
            .collect();
        assert_eq!(
            timestamps, expected_timestamps,
            "timestep = {timestep}, steps = {steps}"
        );
    }
}

#[test]
fn stats_snapshots_emit_initial_full_and_change_events_without_duplicates() {
    let mut game = base_game();
    let mut sampler = ReplaySampler::new(&game, DEFAULT_SAMPLE_RATE_HZ);

    for _ in 0..2 {
        game.step(TIMESTEP);
        sampler.sample(&game);
    }

    game.state
        .team_stats
        .entry(Team::A)
        .or_default()
        .set("score", 1.0);
    game.step(TIMESTEP);
    sampler.sample(&game);

    game.step(TIMESTEP);
    sampler.sample(&game);

    game.state
        .team_stats
        .entry(Team::A)
        .or_default()
        .set("score", 2.0);
    game.state
        .team_stats
        .entry(Team::A)
        .or_default()
        .set("fouls", 3.0);
    game.step(TIMESTEP);
    sampler.sample(&game);

    let replay = sampler.finish(&game);

    let expected_initial = [BTreeMap::new(), BTreeMap::new()];
    let mut first_change = BTreeMap::new();
    first_change.insert("score".to_string(), 1.0);
    let mut second_change = BTreeMap::new();
    second_change.insert("fouls".to_string(), 3.0);
    second_change.insert("score".to_string(), 2.0);

    assert_eq!(
        replay.events,
        vec![
            ReplayEvent::StatsSnapshot {
                timestamp_ms: 0,
                team_stats: expected_initial.to_vec(),
            },
            ReplayEvent::StageChange {
                timestamp_ms: 0,
                stage: ReplayStage::Setup,
            },
            ReplayEvent::StatsSnapshot {
                timestamp_ms: elapsed_ms(3),
                team_stats: vec![first_change, BTreeMap::new()],
            },
            ReplayEvent::StatsSnapshot {
                timestamp_ms: elapsed_ms(5),
                team_stats: vec![second_change, BTreeMap::new()],
            },
        ]
    );
}

#[test]
fn stats_snapshot_is_emitted_for_change_before_finish() {
    let mut game = base_game();
    let mut sampler = ReplaySampler::new(&game, DEFAULT_SAMPLE_RATE_HZ);

    game.step(TIMESTEP);
    sampler.sample(&game);
    game.state
        .team_stats
        .entry(Team::B)
        .or_default()
        .set("score", 1.0);

    let replay = sampler.finish(&game);

    let mut final_stats = BTreeMap::new();
    final_stats.insert("score".to_string(), 1.0);
    assert_eq!(
        replay.events,
        vec![
            ReplayEvent::StatsSnapshot {
                timestamp_ms: 0,
                team_stats: vec![BTreeMap::new(), BTreeMap::new()],
            },
            ReplayEvent::StageChange {
                timestamp_ms: 0,
                stage: ReplayStage::Setup,
            },
            ReplayEvent::StatsSnapshot {
                timestamp_ms: elapsed_ms(1),
                team_stats: vec![BTreeMap::new(), final_stats],
            },
        ]
    );
}

#[test]
fn initial_stage_change_projects_every_game_stage() {
    let cases = [
        (GameStage::Setup("kick off".to_string()), ReplayStage::Setup),
        (GameStage::Restart("corner".to_string()), ReplayStage::Play),
        (GameStage::Play, ReplayStage::Play),
    ];

    for (game_stage, expected_stage) in cases {
        let game = GameBuilder::new(base_config(), deterministic_rng())
            .with_stage(game_stage.clone())
            .build();

        let replay = ReplaySampler::new(&game, DEFAULT_SAMPLE_RATE_HZ).finish(&game);

        assert_eq!(
            stage_changes(&replay),
            vec![(0, expected_stage)],
            "game stage {game_stage:?}"
        );
    }
}

#[test]
fn stage_changes_emit_once_per_projected_stage_transition() {
    let mut game = base_game();
    let mut sampler = ReplaySampler::new(&game, DEFAULT_SAMPLE_RATE_HZ);

    game.step(TIMESTEP);
    sampler.sample(&game);

    game.state.stage = GameStage::Restart("corner".to_string());
    game.step(TIMESTEP);
    sampler.sample(&game);

    game.state.stage = GameStage::Play;
    game.step(TIMESTEP);
    sampler.sample(&game);

    game.state.stage = GameStage::Setup("corner".to_string());
    game.step(TIMESTEP);
    sampler.sample(&game);

    let replay = sampler.finish(&game);

    assert_eq!(
        stage_changes(&replay),
        vec![
            (0, ReplayStage::Setup),
            (elapsed_ms(2), ReplayStage::Play),
            (elapsed_ms(4), ReplayStage::Setup),
        ]
    );
}

#[test]
fn stage_changes_deduplicate_unchanged_projected_stage_and_setup_reasons() {
    let mut game = base_game();
    let mut sampler = ReplaySampler::new(&game, DEFAULT_SAMPLE_RATE_HZ);

    for reason in ["corner", "throw in", "goal kick"] {
        game.state.stage = GameStage::Setup(reason.to_string());
        game.step(TIMESTEP);
        sampler.sample(&game);
    }

    game.state.stage = GameStage::Restart("kick off".to_string());
    game.step(TIMESTEP);
    sampler.sample(&game);

    game.state.stage = GameStage::Play;
    game.step(TIMESTEP);
    sampler.sample(&game);

    game.state.stage = GameStage::Restart("corner".to_string());
    game.step(TIMESTEP);
    sampler.sample(&game);

    let replay = sampler.finish(&game);

    assert_eq!(
        stage_changes(&replay),
        vec![(0, ReplayStage::Setup), (elapsed_ms(4), ReplayStage::Play)]
    );
}

#[test]
fn finish_emits_stage_change_from_final_step() {
    let mut game = base_game();
    let mut sampler = ReplaySampler::new(&game, DEFAULT_SAMPLE_RATE_HZ);

    game.step(TIMESTEP);
    sampler.sample(&game);

    game.state.stage = GameStage::Play;
    game.step(TIMESTEP);

    let replay = sampler.finish(&game);

    assert_eq!(
        stage_changes(&replay),
        vec![(0, ReplayStage::Setup), (elapsed_ms(2), ReplayStage::Play)]
    );
}

#[test]
#[should_panic(expected = "sample_rate_hz must be positive")]
fn zero_sample_rate_panics() {
    let game = base_game();
    let _ = ReplaySampler::new(&game, 0);
}

#[test]
fn stats_change_on_off_grid_step_captures_exact_frame_without_drift() {
    for change_step in [1u32, 2] {
        let mut game = base_game();
        let mut sampler = ReplaySampler::new(&game, DEFAULT_SAMPLE_RATE_HZ);

        for step in 1..=6 {
            if step == change_step {
                game.state
                    .team_stats
                    .entry(Team::A)
                    .or_default()
                    .set("score", 1.0);
            }
            game.state.player_states[0].position = Point3D::from_meters(step as f32, 0.0, 50.0);
            game.step(TIMESTEP);
            sampler.sample(&game);
        }

        let replay = sampler.finish(&game);
        let timestamps: Vec<u32> = replay
            .frames
            .iter()
            .map(|frame| frame.timestamp_ms)
            .collect();
        assert_eq!(
            timestamps,
            vec![0, elapsed_ms(change_step), elapsed_ms(3), elapsed_ms(6)],
            "change_step = {change_step}"
        );
        let change_frame = &replay.frames[1];
        assert_eq!(change_frame.timestamp_ms, elapsed_ms(change_step));
        assert_eq!(
            change_frame.players[0].x_cm,
            change_step as i16 * 100,
            "change_step = {change_step}"
        );
        assert_eq!(
            replay
                .events
                .iter()
                .filter_map(|event| match event {
                    ReplayEvent::StatsSnapshot { timestamp_ms, .. } => Some(*timestamp_ms),
                    ReplayEvent::StageChange { .. } => None,
                })
                .collect::<Vec<_>>(),
            vec![0, elapsed_ms(change_step)],
            "change_step = {change_step}"
        );
    }
}

#[test]
fn stats_change_on_grid_step_captures_single_frame_without_duplicates() {
    for change_step in [3u32, 6] {
        let mut game = base_game();
        let mut sampler = ReplaySampler::new(&game, DEFAULT_SAMPLE_RATE_HZ);

        for step in 1..=6 {
            if step == change_step {
                game.state
                    .team_stats
                    .entry(Team::B)
                    .or_default()
                    .set("score", 1.0);
            }
            game.state.player_states[0].position = Point3D::from_meters(step as f32, 0.0, 50.0);
            game.step(TIMESTEP);
            sampler.sample(&game);
        }

        let replay = sampler.finish(&game);
        let timestamps: Vec<u32> = replay
            .frames
            .iter()
            .map(|frame| frame.timestamp_ms)
            .collect();
        assert_eq!(
            timestamps,
            vec![0, elapsed_ms(3), elapsed_ms(6)],
            "change_step = {change_step}"
        );
        let change_frame = replay
            .frames
            .iter()
            .find(|frame| frame.timestamp_ms == elapsed_ms(change_step))
            .expect("frame captured at the stats change step");
        assert_eq!(
            change_frame.players[0].x_cm,
            change_step as i16 * 100,
            "change_step = {change_step}"
        );
    }
}
