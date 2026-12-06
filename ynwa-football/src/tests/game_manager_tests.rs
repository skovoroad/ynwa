use crate::events::FootballEvent;
use crate::game_manager::FootballGameManager;
use crate::statistics::{BallControlEvent, FOOTBALL_STAT_EVENT_KIND};
use crate::test_utils::{attach_journal, deterministic_rng};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use uom::si::f32::Length;
use uom::si::length::meter;
use ynwa_core::field::zones::{Point3D, Rectangle, Velocity3D, ZoneGeometry};
use ynwa_core::field::{Field, FieldBuilder, Zone};
use ynwa_core::game::{
    BallDef, Decision, DecisionState, DecisionTarget, Game, GameBuilder, GameConfig, GameStage,
    PlayerDef, RefereeDef, REGION_START_POSITION,
};
use ynwa_core::journal::{JournalEntry, JournalEvent};
use ynwa_core::region::{GridCell, Region};
use ynwa_core::system::System;
use ynwa_core::systems::decision::ARRIVAL_THRESHOLD_METERS;
use ynwa_core::systems::{DecisionSystem, PlayerReactionSystem};
use ynwa_core::team::Team;

fn start_regions(r: Region) -> HashMap<String, Region> {
    HashMap::from([(REGION_START_POSITION.to_string(), r)])
}

fn create_test_game_setup() -> Game {
    let field = Field::from_meters(100.0, 60.0, 26, 44);
    let grid_dims = field.grid_dimensions();

    let start_region = grid_dims
        .create_region(
            GridCell::new(10, 10).unwrap(),
            GridCell::new(11, 11).unwrap(),
        )
        .unwrap();

    let config = GameConfig {
        field,
        players: vec![
            PlayerDef::new(
                Team::A,
                1,
                "Test Player 1".to_string(),
                "function make_decision() return {} end".to_string(),
                start_regions(start_region.clone()),
            ),
            PlayerDef::new(
                Team::A,
                2,
                "Test Player 2".to_string(),
                "function make_decision() return {} end".to_string(),
                start_regions(start_region),
            ),
        ],
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: ynwa_core::game::ScriptingConfig::empty(),
    };

    GameBuilder::new(config, deterministic_rng())
        .with_stage(GameStage::Setup("Prepare".to_string()))
        .build()
}

#[test]
fn test_players_start_at_edge_in_setup() {
    let game = create_test_game_setup();

    let field_length = game.config().field.length().get::<meter>();
    let expected_x = -5.0;
    let expected_z = field_length / 2.0;

    for (idx, player_state) in game.state.player_states.iter().enumerate() {
        assert!(
            (player_state.position.x.get::<meter>() - expected_x).abs() < 0.01,
            "Player {} X: {} vs expected {}",
            idx,
            player_state.position.x.get::<meter>(),
            expected_x
        );
        assert!(
            (player_state.position.z.get::<meter>() - expected_z).abs() < 0.01,
            "Player {} Z: {} vs expected {}",
            idx,
            player_state.position.z.get::<meter>(),
            expected_z
        );
        assert!(!player_state.is_ready);
    }
}

#[test]
fn test_check_player_readiness_when_not_in_region() {
    let mut game = create_test_game_setup();
    let mut manager = FootballGameManager::new();

    // Players have no decision — should not be marked ready
    manager.update(&mut game, 0.0);

    assert_eq!(game.state.stage, GameStage::Setup("Prepare".to_string()));
    assert!(!game.state.player_states[0].is_ready);
    assert!(!game.state.player_states[1].is_ready);
}

#[test]
fn test_check_player_readiness_when_in_region() {
    let mut game = create_test_game_setup();
    let mut manager = FootballGameManager::new();

    game.state.player_states[0].decision = DecisionState::Active(Decision::Stop);

    manager.update(&mut game, 0.0);

    assert!(game.state.player_states[0].is_ready);
    assert!(!game.state.player_states[1].is_ready);
    assert_eq!(game.state.stage, GameStage::Setup("Prepare".to_string()));
}

#[test]
fn test_transition_to_play_when_all_ready() {
    let mut game = create_test_game_setup();
    let mut manager = FootballGameManager::new();

    for player_state in game.state.player_states.iter_mut() {
        player_state.decision = DecisionState::Active(Decision::Stop);
    }

    manager.update(&mut game, 0.0);

    assert!(game.state.player_states[0].is_ready);
    assert!(game.state.player_states[1].is_ready);
    assert_eq!(game.state.stage, GameStage::Play);
    for player_state in &game.state.player_states {
        assert_eq!(player_state.decision, DecisionState::Requested);
    }
}

#[test]
fn test_no_updates_in_play_stage() {
    let field = Field::from_meters(100.0, 60.0, 26, 44);
    let grid_dims = field.grid_dimensions();
    let start_region = grid_dims
        .create_region(
            GridCell::new(10, 10).unwrap(),
            GridCell::new(11, 11).unwrap(),
        )
        .unwrap();

    let config = GameConfig {
        field,
        players: vec![PlayerDef::new(
            Team::A,
            1,
            "Test Player".to_string(),
            "function make_decision() return {} end".to_string(),
            start_regions(start_region),
        )],
        ball: BallDef {
            initial_position: Point3D::new(
                Length::new::<meter>(50.0),
                Length::new::<meter>(0.0),
                Length::new::<meter>(30.0),
            ),
        },
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: ynwa_core::game::ScriptingConfig::empty(),
    };

    let mut game = GameBuilder::new(config, deterministic_rng())
        .with_stage(GameStage::Play)
        .build();
    let mut manager = FootballGameManager::new();

    let initial_stage = game.state.stage.clone();
    manager.update(&mut game, 0.0);

    assert_eq!(game.state.stage, initial_stage);
}

#[test]
fn test_game_resumes_after_event_triggered_setup() {
    let field = FieldBuilder::from_meters(60.0, 100.0, 26, 44)
        .with_zone(Zone::new(
            "goal",
            Some(Team::A),
            ZoneGeometry::Rectangle(Rectangle::from_meters(-2.0, 27.32, 0.0, 32.68)),
        ))
        .with_zone(Zone::new(
            "goal",
            Some(Team::B),
            ZoneGeometry::Rectangle(Rectangle::from_meters(100.0, 27.32, 102.0, 32.68)),
        ))
        .build();

    let grid_dims = field.grid_dimensions();
    let start_region = grid_dims
        .create_region(
            GridCell::new(10, 10).unwrap(),
            GridCell::new(11, 11).unwrap(),
        )
        .unwrap();

    let config = GameConfig {
        field,
        players: vec![PlayerDef::new(
            Team::A,
            1,
            "Test Player".to_string(),
            "function make_decision() return {} end".to_string(),
            start_regions(start_region.clone()),
        )
        .with_set_piece_roles(HashSet::from(["kick off own".to_string()]))],
        ball: BallDef {
            initial_position: Point3D::new(
                Length::new::<meter>(50.0),
                Length::new::<meter>(0.0),
                Length::new::<meter>(30.0),
            ),
        },
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: ynwa_core::game::ScriptingConfig::empty(),
    };

    let mut game = GameBuilder::new(config, deterministic_rng())
        .with_stage(GameStage::Play)
        .build();
    let mut manager = FootballGameManager::new();

    assert_eq!(game.state.stage, GameStage::Play);
    manager.update(&mut game, 0.0);
    assert_eq!(game.state.stage, GameStage::Play, "Should remain in Play");

    game.state.ball_state.position = Point3D::new(
        Length::new::<meter>(-1.0),
        Length::new::<meter>(0.0),
        Length::new::<meter>(30.0),
    );

    manager.update(&mut game, 0.0);
    match &game.state.stage {
        GameStage::Setup(reason) => {
            assert_eq!(reason, "kick off", "Should transition to kick off setup");
        }
        _ => panic!(
            "Expected Setup stage after goal, got {:?}",
            game.state.stage
        ),
    }

    assert!(
        !game.state.player_states[0].is_ready,
        "Player should not be ready initially"
    );

    game.state.player_states[0].position = game.config().ball.initial_position;
    game.state.player_states[0].decision = DecisionState::Active(Decision::Stop);

    manager.update(&mut game, 0.0);
    assert!(
        game.state.player_states[0].is_ready,
        "Player should be marked ready"
    );

    assert_eq!(
        game.state.stage,
        GameStage::Restart("kick off".to_string()),
        "Game should enter Restart once the taker is ready"
    );
    assert_eq!(game.state.ball_state.possessed_by, Some(0));
    assert_eq!(
        game.state.player_states[0].decision,
        DecisionState::Requested
    );

    // The taker's kick releases the ball on the next tick, waking everyone into Play.
    game.state.ball_state.possessed_by = None;
    manager.update(&mut game, 0.0);
    assert_eq!(game.state.stage, GameStage::Play);
}

#[test]
fn test_ball_resets_to_initial_position_in_setup() {
    let field = Field::from_meters(100.0, 60.0, 26, 44);
    let grid_dims = field.grid_dimensions();
    let start_region = grid_dims
        .create_region(
            GridCell::new(10, 10).unwrap(),
            GridCell::new(11, 11).unwrap(),
        )
        .unwrap();

    let initial_ball_position = Point3D::new(
        Length::new::<meter>(50.0),
        Length::new::<meter>(0.0),
        Length::new::<meter>(30.0),
    );

    let config = GameConfig {
        field,
        players: vec![PlayerDef::new(
            Team::A,
            1,
            "Test Player".to_string(),
            "function make_decision() return {} end".to_string(),
            start_regions(start_region),
        )],
        ball: BallDef {
            initial_position: initial_ball_position,
        },
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: ynwa_core::game::ScriptingConfig::empty(),
    };

    let mut game = GameBuilder::new(config, deterministic_rng())
        .with_stage(GameStage::Play)
        .build();

    game.state.ball_state.position = Point3D::new(
        Length::new::<meter>(10.0),
        Length::new::<meter>(0.0),
        Length::new::<meter>(5.0),
    );
    game.state.ball_state.velocity =
        ynwa_core::field::zones::Velocity3D::from_meters_per_second(2.0, 1.0, 3.0);

    assert_ne!(
        game.state.ball_state.position.x.get::<meter>(),
        initial_ball_position.x.get::<meter>()
    );

    game.state.stage = GameStage::Setup("kick off".to_string());

    let mut manager = FootballGameManager::new();
    manager.update(&mut game, 0.0);

    assert_eq!(
        game.state.ball_state.position.x.get::<meter>(),
        initial_ball_position.x.get::<meter>(),
        "Ball X position should be reset"
    );
    assert_eq!(
        game.state.ball_state.position.y.get::<meter>(),
        initial_ball_position.y.get::<meter>(),
        "Ball Y position should be reset"
    );
    assert_eq!(
        game.state.ball_state.position.z.get::<meter>(),
        initial_ball_position.z.get::<meter>(),
        "Ball Z position should be reset"
    );

    use uom::si::velocity::meter_per_second;
    assert_eq!(
        game.state.ball_state.velocity.x.get::<meter_per_second>(),
        0.0
    );
    assert_eq!(
        game.state.ball_state.velocity.y.get::<meter_per_second>(),
        0.0
    );
    assert_eq!(
        game.state.ball_state.velocity.z.get::<meter_per_second>(),
        0.0
    );
}

#[test]
fn test_ball_ownership_resets_in_setup_stage() {
    let mut game = create_test_game_setup();

    game.state.stage = GameStage::Play;
    game.state.ball_state.possessed_by = Some(0);
    game.state.ball_state.last_possessing_team = Some(Team::A);

    assert_eq!(game.state.ball_state.possessed_by, Some(0));
    assert_eq!(game.state.ball_state.last_possessing_team, Some(Team::A));

    game.state.stage = GameStage::Setup("kick off".to_string());

    let mut manager = FootballGameManager::new();
    manager.update(&mut game, 0.0);

    assert_eq!(game.state.ball_state.possessed_by, None);
    assert_eq!(game.state.ball_state.last_possessing_team, None);
}

#[test]
fn test_handle_event_resets_decision_to_idle() {
    let field = FieldBuilder::from_meters(60.0, 100.0, 26, 44)
        .with_zone(Zone::new(
            "goal",
            Some(Team::A),
            ZoneGeometry::Rectangle(Rectangle::from_meters(-2.0, 27.32, 0.0, 32.68)),
        ))
        .build();

    let grid_dims = field.grid_dimensions();
    let start_region = grid_dims
        .create_region(
            GridCell::new(10, 10).unwrap(),
            GridCell::new(11, 11).unwrap(),
        )
        .unwrap();

    let config = GameConfig {
        field,
        players: vec![PlayerDef::new(
            Team::A,
            1,
            "Test Player".to_string(),
            "function make_decision() return {} end".to_string(),
            start_regions(start_region),
        )],
        ball: BallDef {
            initial_position: Point3D::new(
                Length::new::<meter>(50.0),
                Length::new::<meter>(0.0),
                Length::new::<meter>(30.0),
            ),
        },
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: ynwa_core::game::ScriptingConfig::empty(),
    };

    let mut game = GameBuilder::new(config, deterministic_rng())
        .with_stage(GameStage::Play)
        .build();
    let mut manager = FootballGameManager::new();

    game.state.player_states[0].decision = DecisionState::Active(Decision::Stop);

    game.state.ball_state.position = Point3D::new(
        Length::new::<meter>(-1.0),
        Length::new::<meter>(0.0),
        Length::new::<meter>(30.0),
    );

    manager.update(&mut game, 0.0);

    assert!(
        matches!(game.state.stage, GameStage::Setup(_)),
        "Expected Setup stage"
    );
    assert_eq!(
        game.state.player_states[0].decision,
        DecisionState::Idle,
        "decision must be Idle after Play→Setup transition"
    );
    assert!(
        !game.state.player_states[0].is_ready,
        "player must not be ready after Play→Setup transition"
    );
}

/// Standard football field (production orientation) with one player per team.
/// Team A goal: z < 0, Team B goal: z > field_length.
fn create_standard_game() -> Game {
    create_standard_game_with_ball(BallDef::default())
}

/// Same as [`create_standard_game`], but with a custom initial ball position.
fn create_standard_game_with_ball(ball: BallDef) -> Game {
    use crate::field_builder::create_football_field;

    let field = create_football_field();
    let grid_dims = field.grid_dimensions();
    let start_region = grid_dims
        .create_region(
            GridCell::new(10, 10).unwrap(),
            GridCell::new(11, 11).unwrap(),
        )
        .unwrap();

    let config = GameConfig {
        field,
        players: vec![
            PlayerDef::new(
                Team::A,
                1,
                "A".to_string(),
                "function make_decision() return {} end".to_string(),
                start_regions(start_region.clone()),
            ),
            PlayerDef::new(
                Team::B,
                1,
                "B".to_string(),
                "function make_decision() return {} end".to_string(),
                start_regions(start_region),
            ),
        ],
        ball,
        referees: vec![],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: ynwa_core::game::ScriptingConfig::empty(),
    };

    GameBuilder::new(config, deterministic_rng())
        .with_stage(GameStage::Play)
        .build()
}

#[test]
fn test_team_stats_initialized_for_all_teams() {
    let game = create_standard_game();
    assert_eq!(game.state.team_stats[&Team::A].get("score"), 0.0);
    assert_eq!(game.state.team_stats[&Team::B].get("score"), 0.0);
}

#[test]
fn test_goal_increments_score() {
    let mut game = create_standard_game();
    let mut manager = FootballGameManager::new();
    let field_width = game.config().field.width().get::<meter>();

    // Ball inside Team A goal (z = -0.5, centered on X) — Team B scores
    game.state.ball_state.position = Point3D::new(
        Length::new::<meter>(field_width / 2.0),
        Length::new::<meter>(0.0),
        Length::new::<meter>(-0.5),
    );
    manager.update(&mut game, 0.0);

    assert_eq!(game.state.team_stats[&Team::B].get("score"), 1.0);
    assert_eq!(game.state.team_stats[&Team::A].get("score"), 0.0);

    // Second goal in the same net
    game.state.stage = GameStage::Play;
    game.state.ball_state.position = Point3D::new(
        Length::new::<meter>(field_width / 2.0),
        Length::new::<meter>(0.0),
        Length::new::<meter>(-0.5),
    );
    manager.update(&mut game, 0.0);

    assert_eq!(game.state.team_stats[&Team::B].get("score"), 2.0);
}

#[test]
fn test_goal_scored_in_standard_field_credits_correct_team() {
    // Ball in Team B's goal (z > field_length) → Team A scores.
    let mut game = create_standard_game();
    let mut manager = FootballGameManager::new();
    let field_length = game.config().field.length().get::<meter>();
    let field_width = game.config().field.width().get::<meter>();

    game.state.ball_state.position = Point3D::new(
        Length::new::<meter>(field_width / 2.0),
        Length::new::<meter>(0.0),
        Length::new::<meter>(field_length + 0.5),
    );
    manager.update(&mut game, 0.0);

    assert_eq!(
        game.state.team_stats[&Team::A].get("score"),
        1.0,
        "Team A should score when ball enters Team B's goal"
    );
    assert_eq!(game.state.team_stats[&Team::B].get("score"), 0.0);
}

#[test]
fn test_goal_in_team_a_net_scores_for_team_b() {
    // Ball in Team A's goal (z < 0) → Team B scores.
    let mut game = create_standard_game();
    let mut manager = FootballGameManager::new();
    let field_width = game.config().field.width().get::<meter>();

    game.state.ball_state.position = Point3D::new(
        Length::new::<meter>(field_width / 2.0),
        Length::new::<meter>(0.0),
        Length::new::<meter>(-0.5),
    );
    manager.update(&mut game, 0.0);

    assert_eq!(
        game.state.team_stats[&Team::B].get("score"),
        1.0,
        "Team B should score when ball enters Team A's goal"
    );
    assert_eq!(game.state.team_stats[&Team::A].get("score"), 0.0);
}

#[test]
fn test_goal_records_stat_reset_restart_and_stage() {
    let mut game = create_standard_game();
    let collection = attach_journal(&mut game);
    let field_width = game.config().field.width().get::<meter>();

    // Ball inside Team A's goal → Team B scores; Team A restarts from the centre.
    set_ball_pos(&mut game, field_width / 2.0, -0.5);
    FootballGameManager::new().update(&mut game, 7.0);

    let entries = collection.borrow().to_vec();
    assert_eq!(entries.len(), 5);
    assert_eq!(
        entries[0].event,
        JournalEvent::External {
            kind: "football_event".to_string(),
            data: serde_json::to_value(FootballEvent::Goal(Team::A)).unwrap(),
        }
    );
    assert_eq!(
        entries[1].event,
        JournalEvent::StatUpdate {
            team: Team::B,
            key: "score".to_string(),
            delta: 1.0,
        }
    );
    assert_eq!(entries[2].event, JournalEvent::DecisionsReset);
    assert_eq!(
        entries[3].event,
        JournalEvent::RestartSet {
            restart_position: None,
            restart_team: Some(Team::A),
        }
    );
    assert_eq!(
        entries[4].event,
        JournalEvent::StageChange {
            stage: GameStage::Setup("kick off".to_string()),
        }
    );
    assert_eq!(game.state.team_stats[&Team::B].get("score"), 1.0);
}

// --- restart_position / restart_team from handle_event ---

fn set_ball_pos(game: &mut Game, x: f32, z: f32) {
    game.state.ball_state.position = Point3D::new(
        Length::new::<meter>(x),
        Length::new::<meter>(0.0),
        Length::new::<meter>(z),
    );
}

#[test]
fn test_touchline_sets_restart_position_and_team() {
    let mut game = create_standard_game();
    let mut manager = FootballGameManager::new();
    let field_width = game.config().field.width().get::<meter>();

    game.state.ball_state.last_possessing_team = Some(Team::A);
    set_ball_pos(&mut game, -(0.12 + 0.01), 30.0); // over left sideline

    manager.update(&mut game, 0.0);

    assert_eq!(game.state.stage, GameStage::Setup("throw in".to_string()));
    let rp = game
        .state
        .restart_position
        .expect("restart_position must be set");
    assert!((rp.z.get::<meter>() - 30.0).abs() < 0.01);
    assert_eq!(game.state.restart_team, Some(Team::B)); // opposite of last_team A
    let _ = field_width;
}

#[test]
fn test_touchline_clamps_restart_position_to_field() {
    let field_width = create_standard_game().config().field.width().get::<meter>();
    let field_length = create_standard_game()
        .config()
        .field
        .length()
        .get::<meter>();

    let cases = [
        (
            Point3D::from_meters(-1.0, 0.0, 30.0),
            Point3D::from_meters(0.0, 0.0, 30.0),
        ),
        (
            Point3D::from_meters(field_width + 1.0, 0.0, 30.0),
            Point3D::from_meters(field_width, 0.0, 30.0),
        ),
        (
            Point3D::from_meters(-1.0, 0.0, -1.0),
            Point3D::from_meters(0.0, 0.0, 0.0),
        ),
        (
            Point3D::from_meters(field_width + 1.0, 0.0, field_length + 1.0),
            Point3D::from_meters(field_width, 0.0, field_length),
        ),
    ];

    for (ball_out, expected) in cases {
        let mut game = create_standard_game();
        game.state.ball_state.position = ball_out;
        game.state.ball_state.last_possessing_team = Some(Team::A);

        FootballGameManager::new().update(&mut game, 0.0);

        assert_eq!(game.state.stage, GameStage::Setup("throw in".to_string()));
        let rp = game
            .state
            .restart_position
            .expect("restart_position must be set");
        assert!(
            (rp.x.get::<meter>() - expected.x.get::<meter>()).abs() < 0.01,
            "x: {} vs {}",
            rp.x.get::<meter>(),
            expected.x.get::<meter>()
        );
        assert!((rp.y.get::<meter>()).abs() < 0.01);
        assert!(
            (rp.z.get::<meter>() - expected.z.get::<meter>()).abs() < 0.01,
            "z: {} vs {}",
            rp.z.get::<meter>(),
            expected.z.get::<meter>()
        );
    }
}

#[test]
fn test_goal_line_attacking_team_gives_goal_kick() {
    // Team B attacked toward z=0 (Team A's goal) and last touched — goal kick for Team A
    let mut game = create_standard_game();
    let mut manager = FootballGameManager::new();
    let field_width = game.config().field.width().get::<meter>();

    game.state.ball_state.last_possessing_team = Some(Team::B);
    // Ball outside goalposts near z=0
    set_ball_pos(&mut game, 0.5, -(0.12 + 0.01));

    manager.update(&mut game, 0.0);

    assert_eq!(game.state.stage, GameStage::Setup("goal kick".to_string()));
    let rp = game
        .state
        .restart_position
        .expect("restart_position must be set");
    assert!((rp.x.get::<meter>() - field_width / 2.0).abs() < 0.01);
    assert!((rp.z.get::<meter>() - 5.5).abs() < 0.01);
    assert_eq!(game.state.restart_team, Some(Team::A));
}

#[test]
fn test_goal_line_defending_team_gives_corner() {
    // Team A (defending) last touched past z=0 — corner for Team B (attacking)
    let mut game = create_standard_game();
    let mut manager = FootballGameManager::new();
    let field_width = game.config().field.width().get::<meter>();

    game.state.ball_state.last_possessing_team = Some(Team::A);
    set_ball_pos(&mut game, 0.5, -(0.12 + 0.01));

    manager.update(&mut game, 0.0);

    assert_eq!(game.state.stage, GameStage::Setup("corner".to_string()));
    let rp = game
        .state
        .restart_position
        .expect("restart_position must be set");
    // Nearest corner to (0.5, ~0) is (0, 0)
    assert!((rp.x.get::<meter>()).abs() < 0.01);
    assert!((rp.z.get::<meter>()).abs() < 0.01);
    assert_eq!(game.state.restart_team, Some(Team::B)); // attacking team takes corner
    let _ = field_width;
}

#[test]
fn test_goal_line_far_end_attacking_team_gives_goal_kick() {
    // Team A attacked toward z=field_length and last touched — goal kick for Team B
    let mut game = create_standard_game();
    let mut manager = FootballGameManager::new();
    let field_length = game.config().field.length().get::<meter>();
    let field_width = game.config().field.width().get::<meter>();

    game.state.ball_state.last_possessing_team = Some(Team::A);
    set_ball_pos(&mut game, field_width - 0.5, field_length + 0.12 + 0.01);

    manager.update(&mut game, 0.0);

    assert_eq!(game.state.stage, GameStage::Setup("goal kick".to_string()));
    let rp = game
        .state
        .restart_position
        .expect("restart_position must be set");
    assert!((rp.x.get::<meter>() - field_width / 2.0).abs() < 0.01);
    assert!((rp.z.get::<meter>() - (field_length - 5.5)).abs() < 0.01);
    assert_eq!(game.state.restart_team, Some(Team::B));
}

#[test]
fn test_goal_line_far_end_defending_team_gives_corner() {
    // Team B (defending) last touched past z=field_length — corner for Team A (attacking)
    let mut game = create_standard_game();
    let mut manager = FootballGameManager::new();
    let field_length = game.config().field.length().get::<meter>();
    let field_width = game.config().field.width().get::<meter>();

    game.state.ball_state.last_possessing_team = Some(Team::B);
    set_ball_pos(&mut game, field_width - 0.5, field_length + 0.12 + 0.01);

    manager.update(&mut game, 0.0);

    assert_eq!(game.state.stage, GameStage::Setup("corner".to_string()));
    let rp = game
        .state
        .restart_position
        .expect("restart_position must be set");
    // Nearest corner to (field_width - 0.5, ~field_length) is (field_width, field_length)
    assert!((rp.x.get::<meter>() - field_width).abs() < 0.01);
    assert!((rp.z.get::<meter>() - field_length).abs() < 0.01);
    assert_eq!(game.state.restart_team, Some(Team::A)); // attacking team takes corner
}

#[test]
fn test_setup_tick_places_ball_at_restart_position() {
    let mut game = create_standard_game();
    let mut manager = FootballGameManager::new();

    game.state.ball_state.last_possessing_team = Some(Team::A);
    let field_width = game.config().field.width().get::<meter>();
    set_ball_pos(&mut game, 0.5, -(0.12 + 0.01)); // corner scenario: defending Team A last touched

    manager.update(&mut game, 0.0); // Play tick → corner Setup

    // Manually move ball away to verify Setup tick restores restart_position
    set_ball_pos(&mut game, 99.0, 99.0);
    manager.update(&mut game, 0.0); // Setup tick

    let ball_x = game.state.ball_state.position.x.get::<meter>();
    let ball_z = game.state.ball_state.position.z.get::<meter>();
    // Corner (0, 0) was set as restart_position
    assert!(ball_x.abs() < 0.01, "ball x should be at corner: {ball_x}");
    assert!(ball_z.abs() < 0.01, "ball z should be at corner: {ball_z}");
    let _ = field_width;
}

#[test]
fn setup_throw_in_requests_scripted_decisions_and_pins_ball() {
    let mut game = create_standard_game();
    let restart = Point3D::from_meters(0.0, 0.0, 30.0);
    game.state.stage = GameStage::Setup("throw in".to_string());
    game.state.restart_position = Some(restart);
    game.state.restart_team = Some(Team::B);
    for player_state in &mut game.state.player_states {
        player_state.decision = DecisionState::Idle;
    }

    FootballGameManager::new().update(&mut game, 0.0);

    let ball = &game.state.ball_state.position;
    assert!((ball.x.get::<meter>() - 0.0).abs() < 0.01);
    assert!((ball.z.get::<meter>() - 30.0).abs() < 0.01);

    for (index, player_state) in game.state.player_states.iter().enumerate() {
        assert_eq!(
            player_state.decision,
            DecisionState::Requested,
            "player {index} must be asked for a scripted throw-in decision"
        );
        assert_eq!(
            player_state.current_decision(),
            None,
            "player {index} must be left for DecisionSystem to fill"
        );
        assert!(player_state.last_error.is_none(), "player {index}");
        assert!(!player_state.is_ready, "player {index}");
    }
}

#[test]
fn setup_throw_in_transitions_to_play_once_all_players_are_ready() {
    let mut game = create_standard_game();
    game.state.stage = GameStage::Setup("throw in".to_string());
    game.state.restart_position = Some(Point3D::from_meters(0.0, 0.0, 30.0));
    game.state.restart_team = Some(Team::B);
    game.state.player_states[1].position = Point3D::from_meters(0.0, 0.0, 30.0);
    for player_state in &mut game.state.player_states {
        player_state.decision = DecisionState::Idle;
    }

    let mut manager = FootballGameManager::new();
    manager.update(&mut game, 0.0);
    assert_eq!(game.state.stage, GameStage::Setup("throw in".to_string()));
    for player_state in &game.state.player_states {
        assert_eq!(player_state.decision, DecisionState::Requested);
    }

    for player_state in &mut game.state.player_states {
        player_state.decision = DecisionState::Active(Decision::Stop);
    }

    manager.update(&mut game, 0.1);

    assert_eq!(game.state.stage, GameStage::Restart("throw in".to_string()));
    assert_eq!(game.state.ball_state.possessed_by, Some(1));

    // The taker's kick releases the ball on the next tick, waking everyone into Play.
    game.state.ball_state.possessed_by = None;
    manager.update(&mut game, 0.2);

    assert_eq!(game.state.stage, GameStage::Play);
    for player_state in &game.state.player_states {
        assert!(player_state.is_ready);
        assert_eq!(player_state.decision, DecisionState::Requested);
    }
}

#[test]
fn setup_throw_in_extra_pass_sends_closest_attacker_and_holds_setup() {
    let mut game = create_standard_game();
    let restart = Point3D::from_meters(20.0, 0.0, 30.0);
    game.state.stage = GameStage::Setup("throw in".to_string());
    game.state.restart_position = Some(restart);
    game.state.restart_team = Some(Team::B);
    game.state.player_states[0].position = Point3D::from_meters(0.0, 0.0, 30.0);
    game.state.player_states[1].position = Point3D::from_meters(15.0, 0.0, 30.0);
    for player_state in &mut game.state.player_states {
        player_state.decision = DecisionState::Active(Decision::Stop);
    }
    let collection = attach_journal(&mut game);
    let mut manager = FootballGameManager::new();

    manager.update(&mut game, 0.0);

    assert_eq!(game.state.stage, GameStage::Setup("throw in".to_string()));
    assert!(
        game.state.player_states[0].is_ready,
        "non-taker stays ready"
    );
    assert!(!game.state.player_states[1].is_ready, "taker must run");
    assert_eq!(
        game.state.player_states[1].decision,
        DecisionState::Pending(Decision::Run(DecisionTarget::Point(restart)))
    );

    let entries = collection.borrow().to_vec();
    assert_eq!(
        entries.last().map(|entry| &entry.event),
        Some(&JournalEvent::DecisionAssigned {
            player_index: 1,
            team: Team::B,
            number: 1,
            decision: Decision::Run(DecisionTarget::Point(restart)),
            reason: None,
        })
    );

    manager.update(&mut game, 0.1);
    assert_eq!(
        game.state.stage,
        GameStage::Setup("throw in".to_string()),
        "Setup must wait until the assigned taker arrives"
    );

    game.state.player_states[1].position = restart;
    game.state.player_states[1].decision = DecisionState::Active(Decision::Stop);
    manager.update(&mut game, 0.2);

    assert_eq!(game.state.stage, GameStage::Restart("throw in".to_string()));
    assert_eq!(game.state.ball_state.possessed_by, Some(1));

    game.state.ball_state.possessed_by = None;
    manager.update(&mut game, 0.3);

    assert_eq!(game.state.stage, GameStage::Play);
    assert!(game.state.player_states.iter().all(|p| p.is_ready));
}

#[test]
fn setup_throw_in_extra_pass_breaks_distance_ties_by_player_index() {
    let mut game = create_test_game_setup();
    let restart = Point3D::from_meters(0.0, 0.0, 30.0);
    game.state.stage = GameStage::Setup("throw in".to_string());
    game.state.restart_position = Some(restart);
    game.state.restart_team = Some(Team::A);
    for player_state in &mut game.state.player_states {
        player_state.decision = DecisionState::Active(Decision::Stop);
    }

    FootballGameManager::new().update(&mut game, 0.0);

    assert_eq!(
        game.state.player_states[0].decision,
        DecisionState::Pending(Decision::Run(DecisionTarget::Point(restart)))
    );
    assert_eq!(
        game.state.player_states[1].decision,
        DecisionState::Active(Decision::Stop)
    );
    assert!(!game.state.player_states[0].is_ready);
    assert!(game.state.player_states[1].is_ready);
    assert_eq!(game.state.stage, GameStage::Setup("throw in".to_string()));
}

#[test]
fn test_kick_off_has_no_restart_position() {
    let mut game = create_standard_game();
    let mut manager = FootballGameManager::new();
    let field_width = game.config().field.width().get::<meter>();

    set_ball_pos(&mut game, field_width / 2.0, -0.5);
    manager.update(&mut game, 0.0);

    assert_eq!(game.state.stage, GameStage::Setup("kick off".to_string()));
    assert!(game.state.restart_position.is_none());
}

// --- resolve_set_piece_key ---

use crate::game_manager::resolve_set_piece_key;

#[test]
fn test_resolve_kick_off() {
    let field_width = 68.0_f32;
    assert_eq!(
        resolve_set_piece_key("kick off", Team::A, Some(Team::A), None, field_width),
        Some("kick off own")
    );
    assert_eq!(
        resolve_set_piece_key("kick off", Team::A, Some(Team::B), None, field_width),
        Some("kick off opp")
    );
    assert_eq!(
        resolve_set_piece_key("kick off", Team::B, Some(Team::B), None, field_width),
        Some("kick off own")
    );
}

#[test]
fn test_resolve_goal_kick() {
    let fw = 68.0_f32;
    let pos = Some(Point3D::from_meters(34.0, 0.0, 5.5));
    assert_eq!(
        resolve_set_piece_key("goal kick", Team::A, Some(Team::A), pos, fw),
        Some("goal kick own")
    );
    assert_eq!(
        resolve_set_piece_key("goal kick", Team::B, Some(Team::A), pos, fw),
        Some("goal kick opp")
    );
}

#[test]
fn test_resolve_corner_left_right() {
    let fw = 68.0_f32;
    let corner_left_a = Some(Point3D::from_meters(0.0, 0.0, 0.0));
    assert_eq!(
        resolve_set_piece_key("corner", Team::A, Some(Team::B), corner_left_a, fw),
        Some("corner opp left")
    );
    assert_eq!(
        resolve_set_piece_key("corner", Team::B, Some(Team::B), corner_left_a, fw),
        Some("corner own right")
    );

    let corner_right_a = Some(Point3D::from_meters(fw, 0.0, 0.0));
    assert_eq!(
        resolve_set_piece_key("corner", Team::A, Some(Team::A), corner_right_a, fw),
        Some("corner own right")
    );
    assert_eq!(
        resolve_set_piece_key("corner", Team::B, Some(Team::A), corner_right_a, fw),
        Some("corner opp left")
    );
}

#[test]
fn test_resolve_unknown_reason_returns_none() {
    assert_eq!(
        resolve_set_piece_key("unknown", Team::A, None, None, 68.0),
        None
    );
    assert_eq!(
        resolve_set_piece_key(
            "throw in",
            Team::A,
            Some(Team::A),
            Some(Point3D::from_meters(10.0, 0.0, 20.0)),
            68.0
        ),
        None,
        "floating throw-ins must be delegated to scripts, not resolved to a tactical key"
    );
}

// --- assign_setup_decisions ---

#[test]
fn test_assign_setup_decisions_sends_non_taker_to_region() {
    use crate::field_builder::create_football_field;
    let field = create_football_field();
    let grid_dims = field.grid_dimensions();
    let region = grid_dims
        .create_region(GridCell::new(5, 5).unwrap(), GridCell::new(6, 6).unwrap())
        .unwrap();

    let mut regions = HashMap::new();
    regions.insert(REGION_START_POSITION.to_string(), region.clone());
    regions.insert("goal kick opp".to_string(), region.clone());

    let config = GameConfig {
        field,
        players: vec![PlayerDef::new(
            Team::A,
            1,
            "A".to_string(),
            "function make_decision() return {} end".to_string(),
            regions,
        )],
        ball: BallDef::default(),
        referees: vec![],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: ynwa_core::game::ScriptingConfig::empty(),
    };

    let mut game = GameBuilder::new(config, deterministic_rng())
        .with_stage(GameStage::Setup("goal kick".to_string()))
        .build();
    game.state.restart_team = Some(Team::B); // Team B takes goal kick → Team A is defender (opp)
    game.state.restart_position = Some(Point3D::new(
        Length::new::<meter>(34.0),
        Length::new::<meter>(0.0),
        Length::new::<meter>(5.5),
    ));

    let mut manager = FootballGameManager::new();
    manager.update(&mut game, 0.0);

    assert!(
        matches!(
            game.state.player_states[0].current_decision(),
            Some(Decision::Run(_))
        ),
        "non-taker should get a Run decision"
    );
}

#[test]
fn test_assign_setup_decisions_sends_taker_to_restart_position() {
    use crate::field_builder::create_football_field;
    let field = create_football_field();
    let grid_dims = field.grid_dimensions();
    let region = grid_dims
        .create_region(GridCell::new(5, 5).unwrap(), GridCell::new(6, 6).unwrap())
        .unwrap();

    let mut regions = HashMap::new();
    regions.insert(REGION_START_POSITION.to_string(), region.clone());

    let mut roles = std::collections::HashSet::new();
    roles.insert("goal kick own".to_string());

    let config = GameConfig {
        field,
        players: vec![PlayerDef::new(
            Team::A,
            1,
            "A".to_string(),
            "function make_decision() return {} end".to_string(),
            regions,
        )
        .with_set_piece_roles(roles)],
        ball: BallDef::default(),
        referees: vec![],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: ynwa_core::game::ScriptingConfig::empty(),
    };

    let restart = Point3D::new(
        Length::new::<meter>(34.0),
        Length::new::<meter>(0.0),
        Length::new::<meter>(5.5),
    );
    let mut game = GameBuilder::new(config, deterministic_rng())
        .with_stage(GameStage::Setup("goal kick".to_string()))
        .build();
    game.state.restart_team = Some(Team::A); // Team A takes goal kick → own
    game.state.restart_position = Some(restart);

    let mut manager = FootballGameManager::new();
    manager.update(&mut game, 0.0);

    match game.state.player_states[0].current_decision() {
        Some(Decision::Run(DecisionTarget::Point(p))) => {
            assert!((p.x.get::<meter>() - 34.0).abs() < 0.01);
            assert!((p.z.get::<meter>() - 5.5).abs() < 0.01);
        }
        other => panic!("expected Run(Point(restart_pos)), got {other:?}"),
    }
}

#[test]
fn test_assign_setup_decisions_sets_error_for_missing_region() {
    use crate::field_builder::create_football_field;
    let field = create_football_field();
    let grid_dims = field.grid_dimensions();
    let region = grid_dims
        .create_region(GridCell::new(5, 5).unwrap(), GridCell::new(6, 6).unwrap())
        .unwrap();

    // Player has no "goal kick opp" region
    let regions = HashMap::from([(REGION_START_POSITION.to_string(), region)]);

    let config = GameConfig {
        field,
        players: vec![PlayerDef::new(
            Team::A,
            1,
            "A".to_string(),
            "function make_decision() return {} end".to_string(),
            regions,
        )],
        ball: BallDef::default(),
        referees: vec![],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: ynwa_core::game::ScriptingConfig::empty(),
    };

    let mut game = GameBuilder::new(config, deterministic_rng())
        .with_stage(GameStage::Setup("goal kick".to_string()))
        .build();
    game.state.restart_team = Some(Team::B); // Team A is opp → needs "goal kick opp" region

    let mut manager = FootballGameManager::new();
    manager.update(&mut game, 0.0);

    assert!(game.state.player_states[0].current_decision().is_none());
    assert_eq!(
        game.state.player_states[0].decision,
        DecisionState::Idle,
        "error must leave the player Idle"
    );
    assert!(
        game.state.player_states[0].last_error.is_some(),
        "last_error must be set for missing region"
    );
}

#[test]
fn test_assign_setup_skips_players_that_are_not_idle() {
    let mut game = create_test_game_setup();
    game.state.player_states[0].decision = DecisionState::Active(Decision::Stop);

    let mut manager = FootballGameManager::new();
    manager.update(&mut game, 0.0);

    // Player 0 was not Idle, so assign_setup_decisions must not overwrite it. The setup
    // reason cannot be resolved for player 1, so it stays Idle and the game does not
    // transition to Play.
    assert_eq!(
        game.state.player_states[0].decision,
        DecisionState::Active(Decision::Stop)
    );
    assert_eq!(game.state.player_states[1].decision, DecisionState::Idle);
}

#[test]
fn handle_event_resets_players_so_same_tick_systems_do_not_preempt_setup() {
    let events = [
        FootballEvent::Goal(Team::A),
        FootballEvent::Touchline(Point3D::from_meters(-1.0, 0.0, 30.0), Team::A),
        FootballEvent::GoalLine(Point3D::from_meters(50.0, 0.0, -1.0), Team::A),
    ];

    for event in events {
        let mut game = create_test_game_setup();
        game.state.stage = GameStage::Play;
        for player_state in &mut game.state.player_states {
            player_state.decision = DecisionState::Active(Decision::Run(DecisionTarget::Point(
                Point3D::from_meters(10.0, 0.0, 10.0),
            )));
            player_state.is_ready = true;
        }

        FootballGameManager::new().handle_event(&mut game, event.clone(), 0.0);
        PlayerReactionSystem::new().update(&mut game, 0.0);
        DecisionSystem::new().update(&mut game, 0.0);

        for (index, player_state) in game.state.player_states.iter().enumerate() {
            assert_eq!(
                player_state.decision,
                DecisionState::Idle,
                "{event:?} player {index} must be Idle so Setup assignment is not preempted"
            );
            assert!(player_state.last_error.is_none(), "player {index}");
        }
    }
}

#[test]
fn test_assign_setup_skips_pending_and_requested_players() {
    let cell = GridCell::new(5, 5).unwrap();
    let states = [
        DecisionState::Requested,
        DecisionState::Pending(Decision::Run(DecisionTarget::GridCell(cell))),
    ];

    for initial in states {
        let mut game = create_test_game_setup();
        game.state.player_states[0].decision = initial.clone();

        let mut manager = FootballGameManager::new();
        manager.update(&mut game, 0.0);

        assert_eq!(
            game.state.player_states[0].decision, initial,
            "assign_setup_decisions must not overwrite {initial:?}"
        );
    }
}

#[test]
fn handle_event_resets_every_decision_state_to_idle() {
    let cell = GridCell::new(5, 5).unwrap();
    let states = vec![
        DecisionState::Idle,
        DecisionState::Requested,
        DecisionState::Pending(Decision::Run(DecisionTarget::GridCell(cell))),
        DecisionState::Active(Decision::Run(DecisionTarget::GridCell(cell))),
    ];
    let events = vec![
        FootballEvent::Goal(Team::A),
        FootballEvent::Touchline(Point3D::from_meters(-1.0, 0.0, 30.0), Team::A),
        FootballEvent::GoalLine(Point3D::from_meters(50.0, 0.0, -1.0), Team::A),
    ];

    for event in events {
        for initial in &states {
            let mut game = create_test_game_setup();
            game.state.stage = GameStage::Play;
            for player_state in &mut game.state.player_states {
                player_state.decision = initial.clone();
            }

            FootballGameManager::new().handle_event(&mut game, event.clone(), 0.0);

            for (index, player_state) in game.state.player_states.iter().enumerate() {
                assert_eq!(
                    player_state.decision,
                    DecisionState::Idle,
                    "{event:?} must reset player {index} from {initial:?} to Idle"
                );
            }
        }
    }
}

#[test]
fn setup_error_survives_reaction_and_decision_systems() {
    let cases = [
        GameStage::Setup("bogus".to_string()),
        GameStage::Setup("goal kick".to_string()),
    ];

    for stage in cases {
        let mut game = create_test_game_setup();
        game.state.stage = stage;
        // Team B takes the goal kick, so Team A needs its "goal kick opp" region,
        // which this game does not define.
        game.state.restart_team = Some(Team::B);

        let mut manager = FootballGameManager::new();
        manager.update(&mut game, 0.0);

        let errors: Vec<_> = game
            .state
            .player_states
            .iter()
            .map(|player_state| player_state.last_error.clone())
            .collect();
        assert!(
            errors.iter().all(Option::is_some),
            "manager must set last_error for invalid setup"
        );

        PlayerReactionSystem::new().update(&mut game, 0.0);
        DecisionSystem::new().update(&mut game, 0.0);

        for (index, player_state) in game.state.player_states.iter().enumerate() {
            assert_eq!(player_state.decision, DecisionState::Idle, "player {index}");
            assert_eq!(
                player_state.last_error, errors[index],
                "player {index} last_error must be preserved"
            );
        }
    }
}

// --- defensive clearance during Setup ---

const THROW_IN_CLEARANCE_METERS: f32 = 2.0;
const STANDARD_CLEARANCE_METERS: f32 = 9.15;
const CLEARANCE_TOLERANCE: f32 = 1e-3;

struct ClearanceCase {
    reason: &'static str,
    restart_position: Option<Point3D>,
    ball: BallDef,
    radius: f32,
    violating_point: Point3D,
}

impl ClearanceCase {
    fn origin(&self) -> Point3D {
        self.restart_position.unwrap_or(self.ball.initial_position)
    }
}

fn clearance_cases(field_width: f32, field_length: f32) -> Vec<ClearanceCase> {
    let center = Point3D::on_ground(field_width / 2.0, field_length / 2.0);
    vec![
        ClearanceCase {
            reason: "throw in",
            restart_position: Some(Point3D::from_meters(0.0, 0.0, 30.0)),
            ball: BallDef::default(),
            radius: THROW_IN_CLEARANCE_METERS,
            violating_point: Point3D::from_meters(1.0, 0.0, 30.0),
        },
        ClearanceCase {
            reason: "corner",
            restart_position: Some(Point3D::from_meters(0.0, 0.0, 0.0)),
            ball: BallDef::default(),
            radius: STANDARD_CLEARANCE_METERS,
            violating_point: Point3D::from_meters(5.0, 0.0, 0.0),
        },
        ClearanceCase {
            reason: "kick off",
            restart_position: None,
            ball: BallDef {
                initial_position: center,
            },
            radius: STANDARD_CLEARANCE_METERS,
            violating_point: Point3D::on_ground(
                center.x.get::<meter>() + 5.0,
                center.z.get::<meter>(),
            ),
        },
        ClearanceCase {
            reason: "goal kick",
            restart_position: Some(Point3D::from_meters(field_width / 2.0, 0.0, 5.5)),
            ball: BallDef::default(),
            radius: STANDARD_CLEARANCE_METERS,
            violating_point: Point3D::from_meters(field_width / 2.0, 0.0, 10.0),
        },
    ]
}

fn horizontal_distance(a: Point3D, b: Point3D) -> f32 {
    let dx = a.x.get::<meter>() - b.x.get::<meter>();
    let dz = a.z.get::<meter>() - b.z.get::<meter>();
    (dx * dx + dz * dz).sqrt()
}

/// Asserts that `pushed` sits `radius` from `origin` on the ray `origin -> reference`.
fn assert_pushed_toward(
    pushed: Point3D,
    origin: Point3D,
    reference: Point3D,
    radius: f32,
    label: &str,
) {
    let px = pushed.x.get::<meter>() - origin.x.get::<meter>();
    let pz = pushed.z.get::<meter>() - origin.z.get::<meter>();
    let rx = reference.x.get::<meter>() - origin.x.get::<meter>();
    let rz = reference.z.get::<meter>() - origin.z.get::<meter>();

    let pushed_length = (px * px + pz * pz).sqrt();
    let reference_length = (rx * rx + rz * rz).sqrt();

    assert!(
        (horizontal_distance(pushed, origin) - radius).abs() < CLEARANCE_TOLERANCE,
        "{label}: pushed distance {} must equal {radius}",
        horizontal_distance(pushed, origin)
    );

    let dot = (px * rx + pz * rz) / (pushed_length * reference_length);
    let cross = (px * rz - pz * rx) / (pushed_length * reference_length);
    assert!(
        dot > 0.0,
        "{label}: push must move away from the restart spot"
    );
    assert!(
        cross.abs() < CLEARANCE_TOLERANCE,
        "{label}: push must stay on the ray toward the reference point (cross={cross})"
    );
}

fn assert_on_pitch(point: Point3D, field_width: f32, field_length: f32, label: &str) {
    let x = point.x.get::<meter>();
    let z = point.z.get::<meter>();
    assert!(
        (-CLEARANCE_TOLERANCE..=field_width + CLEARANCE_TOLERANCE).contains(&x),
        "{label}: pushed x={x} outside pitch"
    );
    assert!(
        (-CLEARANCE_TOLERANCE..=field_length + CLEARANCE_TOLERANCE).contains(&z),
        "{label}: pushed z={z} outside pitch"
    );
}

#[test]
fn defensive_run_target_inside_clearance_is_pushed_out_by_reason() {
    let field = crate::field_builder::create_football_field();
    let field_width = field.width().get::<meter>();
    let field_length = field.length().get::<meter>();

    for case in clearance_cases(field_width, field_length) {
        let origin = case.origin();
        let mut game = create_standard_game_with_ball(case.ball);
        game.state.stage = GameStage::Setup(case.reason.to_string());
        game.state.restart_position = case.restart_position;
        game.state.restart_team = Some(Team::A);
        game.state.player_states[1].decision =
            DecisionState::Pending(Decision::Run(DecisionTarget::Point(case.violating_point)));
        game.state.player_states[0].decision = DecisionState::Active(Decision::Stop);
        let collection = attach_journal(&mut game);

        FootballGameManager::new().update(&mut game, 0.0);

        let pushed = match game.state.player_states[1].current_decision() {
            Some(Decision::Run(DecisionTarget::Point(point))) => *point,
            other => panic!("{}: expected pushed Run(Point), got {other:?}", case.reason),
        };
        assert_pushed_toward(
            pushed,
            origin,
            case.violating_point,
            case.radius + ARRIVAL_THRESHOLD_METERS,
            case.reason,
        );
        assert_on_pitch(pushed, field_width, field_length, case.reason);
        assert!(
            !game.state.player_states[1].is_ready,
            "{}: defender must not be ready after push-out",
            case.reason
        );

        let expected = Decision::Run(DecisionTarget::Point(pushed));
        let emitted = collection.borrow().iter().any(|entry| {
            let JournalEvent::DecisionAssigned {
                player_index,
                decision,
                ..
            } = &entry.event
            else {
                return false;
            };
            *player_index == 1 && *decision == expected
        });
        assert!(
            emitted,
            "{}: push-out must emit DecisionAssigned",
            case.reason
        );
    }
}

#[test]
fn defensive_stop_position_inside_clearance_is_pushed_out_by_reason() {
    let field = crate::field_builder::create_football_field();
    let field_width = field.width().get::<meter>();
    let field_length = field.length().get::<meter>();

    for case in clearance_cases(field_width, field_length) {
        let origin = case.origin();
        let mut game = create_standard_game_with_ball(case.ball);
        game.state.stage = GameStage::Setup(case.reason.to_string());
        game.state.restart_position = case.restart_position;
        game.state.restart_team = Some(Team::A);
        game.state.player_states[1].position = case.violating_point;
        game.state.player_states[1].decision = DecisionState::Active(Decision::Stop);
        game.state.player_states[0].decision =
            DecisionState::Pending(Decision::Run(DecisionTarget::Point(origin)));

        FootballGameManager::new().update(&mut game, 0.0);

        let pushed = match game.state.player_states[1].current_decision() {
            Some(Decision::Run(DecisionTarget::Point(point))) => *point,
            other => panic!("{}: expected pushed Run(Point), got {other:?}", case.reason),
        };
        assert_pushed_toward(
            pushed,
            origin,
            case.violating_point,
            case.radius + ARRIVAL_THRESHOLD_METERS,
            case.reason,
        );
        assert_on_pitch(pushed, field_width, field_length, case.reason);
        assert!(
            !game.state.player_states[1].is_ready,
            "{}: defender must not be ready after push-out",
            case.reason
        );
    }
}

#[test]
fn coincident_defender_falls_back_to_own_goal_direction() {
    let field = crate::field_builder::create_football_field();
    let field_width = field.width().get::<meter>();
    let field_length = field.length().get::<meter>();
    let origin = Point3D::from_meters(0.0, 0.0, 0.0);
    // Team B defends the far goal at z = field_length.
    let own_goal_center = Point3D::on_ground(field_width / 2.0, field_length);

    let cases = [
        (
            DecisionState::Pending(Decision::Run(DecisionTarget::Point(origin))),
            None,
        ),
        (DecisionState::Active(Decision::Stop), Some(origin)),
    ];

    for (decision, position) in cases {
        let mut game = create_standard_game();
        game.state.stage = GameStage::Setup("corner".to_string());
        game.state.restart_position = Some(origin);
        game.state.restart_team = Some(Team::A);
        if let Some(position) = position {
            game.state.player_states[1].position = position;
        }
        game.state.player_states[1].decision = decision;
        game.state.player_states[0].decision =
            DecisionState::Pending(Decision::Run(DecisionTarget::Point(origin)));

        FootballGameManager::new().update(&mut game, 0.0);

        let pushed = match game.state.player_states[1].current_decision() {
            Some(Decision::Run(DecisionTarget::Point(point))) => *point,
            other => panic!("expected pushed Run(Point), got {other:?}"),
        };
        assert_pushed_toward(
            pushed,
            origin,
            own_goal_center,
            STANDARD_CLEARANCE_METERS + ARRIVAL_THRESHOLD_METERS,
            "coincident",
        );
        assert_on_pitch(pushed, field_width, field_length, "coincident");
    }
}

#[test]
fn corner_clamping_falls_back_toward_pitch_center() {
    let field = crate::field_builder::create_football_field();
    let field_width = field.width().get::<meter>();
    let field_length = field.length().get::<meter>();
    let origin = Point3D::from_meters(0.0, 0.0, 0.0);
    let pitch_center = Point3D::on_ground(field_width / 2.0, field_length / 2.0);

    let mut game = create_standard_game();
    game.state.stage = GameStage::Setup("corner".to_string());
    game.state.restart_position = Some(origin);
    game.state.restart_team = Some(Team::A);
    // Ray from the corner leaves the field through the goal line, so clamping would
    // shorten the push below the clearance radius.
    game.state.player_states[1].decision = DecisionState::Pending(Decision::Run(
        DecisionTarget::Point(Point3D::from_meters(0.5, 0.0, -0.5)),
    ));
    game.state.player_states[0].decision =
        DecisionState::Pending(Decision::Run(DecisionTarget::Point(origin)));

    FootballGameManager::new().update(&mut game, 0.0);

    let pushed = match game.state.player_states[1].current_decision() {
        Some(Decision::Run(DecisionTarget::Point(point))) => *point,
        other => panic!("expected pushed Run(Point), got {other:?}"),
    };
    assert_pushed_toward(
        pushed,
        origin,
        pitch_center,
        STANDARD_CLEARANCE_METERS + ARRIVAL_THRESHOLD_METERS,
        "corner clamp",
    );
    assert_on_pitch(pushed, field_width, field_length, "corner clamp");
}

#[test]
fn defender_at_or_beyond_clearance_radius_is_left_untouched() {
    let field = crate::field_builder::create_football_field();
    let field_width = field.width().get::<meter>();
    let field_length = field.length().get::<meter>();

    for case in clearance_cases(field_width, field_length) {
        let origin = case.origin();
        let untouched_target = Point3D::on_ground(
            origin.x.get::<meter>(),
            origin.z.get::<meter>() + case.radius + 1.0,
        );
        let decision =
            DecisionState::Pending(Decision::Run(DecisionTarget::Point(untouched_target)));

        let mut game = create_standard_game_with_ball(case.ball);
        game.state.stage = GameStage::Setup(case.reason.to_string());
        game.state.restart_position = case.restart_position;
        game.state.restart_team = Some(Team::A);
        game.state.player_states[1].decision = decision.clone();
        game.state.player_states[0].decision = DecisionState::Active(Decision::Stop);

        FootballGameManager::new().update(&mut game, 0.0);

        assert_eq!(
            game.state.player_states[1].decision, decision,
            "{}: defender beyond the clearance radius must be untouched",
            case.reason
        );
    }
}

#[test]
fn attacking_player_inside_clearance_is_not_pushed() {
    let origin = Point3D::from_meters(0.0, 0.0, 0.0);

    let mut game = create_standard_game();
    game.state.stage = GameStage::Setup("corner".to_string());
    game.state.restart_position = Some(origin);
    game.state.restart_team = Some(Team::A);
    let attacker_decision = DecisionState::Pending(Decision::Run(DecisionTarget::Point(origin)));
    game.state.player_states[0].decision = attacker_decision.clone();
    game.state.player_states[1].decision = attacker_decision.clone();

    FootballGameManager::new().update(&mut game, 0.0);

    assert_eq!(
        game.state.player_states[0].decision, attacker_decision,
        "attacking player of restart_team must not be pushed"
    );
    assert!(
        matches!(
            game.state.player_states[1].current_decision(),
            Some(Decision::Run(DecisionTarget::Point(point))) if *point != origin
        ),
        "defending player at the restart spot must be pushed out"
    );
}

#[test]
fn neutral_kick_off_does_not_push_either_team() {
    let field = crate::field_builder::create_football_field();
    let center = Point3D::on_ground(
        field.width().get::<meter>() / 2.0,
        field.length().get::<meter>() / 2.0,
    );

    let mut game = create_standard_game_with_ball(BallDef {
        initial_position: center,
    });
    game.state.stage = GameStage::Setup("kick off".to_string());
    game.state.restart_position = None;
    game.state.restart_team = None;
    let decision = DecisionState::Pending(Decision::Run(DecisionTarget::Point(center)));
    for player_state in &mut game.state.player_states {
        player_state.decision = decision.clone();
    }

    FootballGameManager::new().update(&mut game, 0.0);

    for (index, player_state) in game.state.player_states.iter().enumerate() {
        assert_eq!(
            player_state.decision, decision,
            "player {index} must be untouched when restart_team is None"
        );
    }
}

#[test]
fn setup_grants_possession_and_requests_only_the_taker_then_enters_restart() {
    let field = Field::from_meters(100.0, 60.0, 26, 44);
    let grid_dims = field.grid_dimensions();
    let start_region = grid_dims
        .create_region(
            GridCell::new(10, 10).unwrap(),
            GridCell::new(11, 11).unwrap(),
        )
        .unwrap();

    let player = |team: Team, number: u32, roles: &[&str]| {
        PlayerDef::new(
            team,
            number,
            format!("Player {number}"),
            "function make_decision() return {} end".to_string(),
            start_regions(start_region.clone()),
        )
        .with_set_piece_roles(roles.iter().map(|role| role.to_string()).collect())
    };

    let config = GameConfig {
        field,
        players: vec![
            player(Team::A, 1, &["kick off own"]),
            player(Team::B, 1, &["kick off opp"]),
        ],
        ball: BallDef {
            initial_position: Point3D::from_meters(50.0, 0.0, 30.0),
        },
        referees: vec![],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: ynwa_core::game::ScriptingConfig::empty(),
    };

    let mut game = GameBuilder::new(config, deterministic_rng())
        .with_stage(GameStage::Setup("kick off".to_string()))
        .build();
    game.state.restart_team = Some(Team::A);
    game.state.player_states[0].position = game.config().ball.initial_position;
    for player_state in &mut game.state.player_states {
        player_state.decision = DecisionState::Active(Decision::Stop);
    }
    let journal = attach_journal(&mut game);

    FootballGameManager::new().update(&mut game, 0.0);

    assert_eq!(game.state.stage, GameStage::Restart("kick off".to_string()));
    assert_eq!(game.state.ball_state.possessed_by, Some(0));
    assert_eq!(game.state.ball_state.last_possessing_team, Some(Team::A));
    assert_eq!(
        game.state.player_states[0].decision,
        DecisionState::Requested
    );
    assert_eq!(game.state.player_states[1].decision, DecisionState::Idle);

    let events = journal.borrow();
    assert!(events.iter().any(|entry| matches!(
        &entry.event,
        JournalEvent::PossessionChange {
            possessed_by: Some(0),
            possessed_by_team: Some(Team::A),
            last_possessing_team: Some(Team::A),
            ..
        }
    )));
    assert!(events.iter().any(|entry| matches!(
        &entry.event,
        JournalEvent::StageChange {
            stage: GameStage::Restart(reason)
        } if reason == "kick off"
    )));
}

// --- ball control interval journaling ---

/// `Play`-stage game with one player per given team/number pair.
fn create_control_game(players: &[(Team, u32)]) -> Game {
    let field = Field::from_meters(100.0, 60.0, 26, 44);
    let grid_dims = field.grid_dimensions();
    let start_region = grid_dims
        .create_region(
            GridCell::new(10, 10).unwrap(),
            GridCell::new(11, 11).unwrap(),
        )
        .unwrap();

    let player_defs = players
        .iter()
        .map(|(team, number)| {
            PlayerDef::new(
                *team,
                *number,
                format!("{team:?}{number}"),
                String::new(),
                start_regions(start_region.clone()),
            )
        })
        .collect();

    let config = GameConfig {
        field,
        players: player_defs,
        ball: BallDef {
            initial_position: Point3D::on_ground(50.0, 30.0),
        },
        referees: vec![],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: ynwa_core::game::ScriptingConfig::empty(),
    };

    GameBuilder::new(config, deterministic_rng())
        .with_stage(GameStage::Play)
        .build()
}

fn place_player(game: &mut Game, index: usize, x: f32, z: f32) {
    game.state.player_states[index].position = Point3D::on_ground(x, z);
}

/// Places the ball at player `owner`'s feet with zero velocity.
fn give_ball_to(game: &mut Game, owner: usize) {
    let team = game.config().players[owner].team;
    let position = game.state.player_states[owner].position;
    game.state.ball_state.position = position;
    game.state.ball_state.velocity = Velocity3D::zero();
    game.state.ball_state.possessed_by = Some(owner);
    game.state.ball_state.last_possessing_team = Some(team);
}

/// Releases the ball at `position` with `velocity`, keeping `last_team` as last possessor.
fn release_ball(game: &mut Game, position: Point3D, velocity: Velocity3D, last_team: Team) {
    game.state.ball_state.position = position;
    game.state.ball_state.velocity = velocity;
    game.state.ball_state.possessed_by = None;
    game.state.ball_state.last_possessing_team = Some(last_team);
}

fn control_events(journal: &[JournalEntry]) -> Vec<BallControlEvent> {
    journal
        .iter()
        .filter_map(|entry| match &entry.event {
            JournalEvent::External { kind, data } if kind == FOOTBALL_STAT_EVENT_KIND => {
                Some(serde_json::from_value(data.clone()).expect("ball control event"))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn loose_kick_records_control_loss() {
    let mut game = create_control_game(&[(Team::A, 1)]);
    place_player(&mut game, 0, 50.0, 30.0);
    give_ball_to(&mut game, 0);
    let journal = attach_journal(&mut game);
    let mut manager = FootballGameManager::new();

    manager.update(&mut game, 0.0);
    release_ball(
        &mut game,
        Point3D::on_ground(50.0, 30.0),
        Velocity3D::from_meters_per_second(-10.0, 0.0, 0.0),
        Team::A,
    );
    manager.update(&mut game, 0.1);

    assert_eq!(
        control_events(&journal.borrow()),
        vec![
            BallControlEvent::Achieved(Team::A),
            BallControlEvent::Lost(Team::A)
        ]
    );
}

#[test]
fn physical_pickup_records_control_achieved() {
    let mut game = create_control_game(&[(Team::A, 1)]);
    place_player(&mut game, 0, 50.0, 30.0);
    release_ball(
        &mut game,
        Point3D::on_ground(50.0, 30.0),
        Velocity3D::zero(),
        Team::A,
    );
    let journal = attach_journal(&mut game);
    let mut manager = FootballGameManager::new();

    manager.update(&mut game, 0.0);
    give_ball_to(&mut game, 0);
    manager.update(&mut game, 0.1);

    assert_eq!(
        control_events(&journal.borrow()),
        vec![BallControlEvent::Achieved(Team::A)]
    );
}

/// A#1 has just passed to teammate A#2: the ball is free but still controlled by team A.
fn controlled_pass_in_flight() -> (Game, FootballGameManager, Rc<RefCell<Vec<JournalEntry>>>) {
    let mut game = create_control_game(&[(Team::A, 1), (Team::A, 2)]);
    place_player(&mut game, 0, 50.0, 30.0);
    place_player(&mut game, 1, 55.0, 30.0);
    give_ball_to(&mut game, 0);
    let journal = attach_journal(&mut game);
    let mut manager = FootballGameManager::new();

    manager.update(&mut game, 0.0);
    release_ball(
        &mut game,
        Point3D::on_ground(50.0, 30.0),
        Velocity3D::from_meters_per_second(10.0, 0.0, 0.0),
        Team::A,
    );
    manager.update(&mut game, 0.1);

    (game, manager, journal)
}

#[test]
fn controlled_pass_records_no_control_loss() {
    let (_, _, journal) = controlled_pass_in_flight();

    assert_eq!(
        control_events(&journal.borrow()),
        vec![BallControlEvent::Achieved(Team::A)]
    );
}

#[test]
fn controlled_pass_reception_records_no_control_achieved() {
    let (mut game, mut manager, journal) = controlled_pass_in_flight();

    give_ball_to(&mut game, 1);
    manager.update(&mut game, 0.2);

    assert_eq!(
        control_events(&journal.borrow()),
        vec![BallControlEvent::Achieved(Team::A)]
    );
}

#[test]
fn tackle_records_control_loss_then_achieved() {
    let mut game = create_control_game(&[(Team::A, 1), (Team::B, 1)]);
    place_player(&mut game, 0, 50.0, 30.0);
    place_player(&mut game, 1, 50.5, 30.0);
    give_ball_to(&mut game, 0);
    let journal = attach_journal(&mut game);
    let mut manager = FootballGameManager::new();

    manager.update(&mut game, 0.0);
    give_ball_to(&mut game, 1);
    manager.update(&mut game, 0.1);

    assert_eq!(
        control_events(&journal.borrow()),
        vec![
            BallControlEvent::Achieved(Team::A),
            BallControlEvent::Lost(Team::A),
            BallControlEvent::Achieved(Team::B)
        ]
    );
}

#[test]
fn revival_without_touch_records_control_achieved() {
    let mut game = create_control_game(&[(Team::A, 1)]);
    place_player(&mut game, 0, 40.0, 30.0);
    release_ball(
        &mut game,
        Point3D::on_ground(50.0, 30.0),
        Velocity3D::from_meters_per_second(10.0, 0.0, 0.0),
        Team::A,
    );
    let journal = attach_journal(&mut game);
    let mut manager = FootballGameManager::new();

    manager.update(&mut game, 0.0);
    place_player(&mut game, 0, 55.0, 30.0);
    manager.update(&mut game, 0.1);

    assert_eq!(
        control_events(&journal.borrow()),
        vec![BallControlEvent::Achieved(Team::A)]
    );
}

#[test]
fn restart_possession_opens_an_interval_closed_by_an_uncontrolled_kick() {
    let mut game = create_control_game(&[(Team::A, 1)]);
    place_player(&mut game, 0, 50.0, 30.0);
    give_ball_to(&mut game, 0);
    game.state.stage = GameStage::Restart("kick off".to_string());
    let journal = attach_journal(&mut game);
    let mut manager = FootballGameManager::new();

    manager.update(&mut game, 0.0);
    release_ball(
        &mut game,
        Point3D::on_ground(50.0, 30.0),
        Velocity3D::zero(),
        Team::A,
    );
    manager.update(&mut game, 0.1);

    assert_eq!(game.state.stage, GameStage::Play);
    assert_eq!(
        control_events(&journal.borrow()),
        vec![
            BallControlEvent::Achieved(Team::A),
            BallControlEvent::Lost(Team::A)
        ]
    );
}

#[test]
fn stoppage_closes_open_control_interval() {
    let mut game = create_control_game(&[(Team::A, 1)]);
    place_player(&mut game, 0, 50.0, 30.0);
    give_ball_to(&mut game, 0);
    let journal = attach_journal(&mut game);
    let mut manager = FootballGameManager::new();

    manager.update(&mut game, 0.0);
    game.state.ball_state.position = Point3D::on_ground(-1.0, 30.0);
    manager.update(&mut game, 0.1);

    assert!(matches!(game.state.stage, GameStage::Setup(_)));
    assert_eq!(
        control_events(&journal.borrow()),
        vec![
            BallControlEvent::Achieved(Team::A),
            BallControlEvent::Lost(Team::A)
        ]
    );
}
