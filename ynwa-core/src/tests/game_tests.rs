use super::*;
use crate::region::GridCell;
use crate::test_utils::deterministic_rng;

fn make_regions(start: Region, attack: Region, defence: Region) -> HashMap<String, Region> {
    HashMap::from([
        (REGION_START_POSITION.to_string(), start),
        ("attack".to_string(), attack),
        ("defence".to_string(), defence),
    ])
}

#[test]
fn game_builder_defaults_to_kick_off_setup_without_restart() {
    let game = GameBuilder::new(create_test_config(), deterministic_rng()).build();

    assert_eq!(game.state().stage, GameStage::Setup("kick off".to_string()));
    assert_eq!(game.state().restart_team, None);
    assert_eq!(game.state().restart_position, None);
}

#[test]
fn game_builder_with_stage_play_requests_decisions() {
    let game = GameBuilder::new(create_test_config(), deterministic_rng())
        .with_stage(GameStage::Play)
        .build();

    for player_state in &game.state().player_states {
        assert_eq!(player_state.decision, DecisionState::Requested);
    }
}

#[test]
fn game_builder_allows_immediate_ball_pickup() {
    for game in [
        GameBuilder::new(create_test_config(), deterministic_rng()).build(),
        GameBuilder::new(create_test_config(), deterministic_rng())
            .with_stage(GameStage::Play)
            .build(),
    ] {
        assert_eq!(game.state().ball_state.possession_cooldown_until, 0.0);
    }
}

#[test]
fn game_builder_with_restart_team_sets_state() {
    let game = GameBuilder::new(create_test_config(), deterministic_rng())
        .with_restart_team(Some(Team::A))
        .build();

    assert_eq!(game.state().restart_team, Some(Team::A));
}

#[test]
fn test_game_initializes_player_stats_parallel_to_players() {
    let config = create_test_config();
    let player_count = config.players.len();
    let game = GameBuilder::new(config, deterministic_rng()).build();
    assert_eq!(game.state.player_stats.len(), player_count);
}

fn create_test_config() -> GameConfig {
    let field = Field::from_meters(100.0, 60.0, 26, 44);
    let grid_dims = field.grid_dimensions();

    let start_region_a1 = grid_dims
        .create_region(GridCell::new(1, 1).unwrap(), GridCell::new(2, 2).unwrap())
        .unwrap();
    let start_region_a2 = grid_dims
        .create_region(GridCell::new(3, 3).unwrap(), GridCell::new(4, 4).unwrap())
        .unwrap();
    let start_region_b = grid_dims
        .create_region(
            GridCell::new(20, 20).unwrap(),
            GridCell::new(21, 21).unwrap(),
        )
        .unwrap();

    let attack_region_a1 = grid_dims
        .create_region(GridCell::new(1, 1).unwrap(), GridCell::new(2, 2).unwrap())
        .unwrap();
    let attack_region_a2 = grid_dims
        .create_region(GridCell::new(3, 3).unwrap(), GridCell::new(4, 4).unwrap())
        .unwrap();
    let attack_region_b = grid_dims
        .create_region(
            GridCell::new(20, 20).unwrap(),
            GridCell::new(21, 21).unwrap(),
        )
        .unwrap();

    let defence_region_a1 = grid_dims
        .create_region(GridCell::new(1, 3).unwrap(), GridCell::new(2, 4).unwrap())
        .unwrap();
    let defence_region_a2 = grid_dims
        .create_region(GridCell::new(3, 5).unwrap(), GridCell::new(4, 6).unwrap())
        .unwrap();
    let defence_region_b = grid_dims
        .create_region(
            GridCell::new(20, 22).unwrap(),
            GridCell::new(21, 23).unwrap(),
        )
        .unwrap();

    GameConfig {
        field,
        players: vec![
            PlayerDef::new(
                Team::A,
                1,
                "Player A1".to_string(),
                "function make_decision() return {} end".to_string(),
                make_regions(start_region_a1, attack_region_a1, defence_region_a1),
            ),
            PlayerDef::new(
                Team::A,
                2,
                "Player A2".to_string(),
                "function make_decision() return {} end".to_string(),
                make_regions(start_region_a2, attack_region_a2, defence_region_a2),
            ),
            PlayerDef::new(
                Team::B,
                1,
                "Player B1".to_string(),
                "function make_decision() return {} end".to_string(),
                make_regions(start_region_b, attack_region_b, defence_region_b),
            ),
        ],
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: ScriptingConfig::empty(),
    }
}

#[test]
fn test_state_indices_match_config() {
    let config = create_test_config();
    let player_count = config.players.len();

    let game = GameBuilder::new(config, deterministic_rng()).build();

    assert_eq!(game.state().player_states.len(), player_count);
}

#[test]
fn test_step_updates_time_and_step_count() {
    let config = create_test_config();
    let mut game = GameBuilder::new(config, deterministic_rng()).build();
    assert_eq!(game.state().step_count, 0);

    game.step(0.016);
    game.step(0.016);

    assert!((game.state().elapsed_time - 0.032).abs() < 0.001);
    assert_eq!(game.state().step_count, 2);
}

#[test]
fn test_player_initial_position_from_start_region() {
    let config = create_test_config();
    let game = GameBuilder::new(config, deterministic_rng())
        .with_stage(GameStage::Play)
        .build();

    let cell_width =
        game.config().field.width().get::<meter>() / game.config().field.grid_columns() as f32;

    let expected_a1_x = 1.0 * cell_width;
    let expected_a1_z = 1.0 * cell_width;
    let expected_a2_x = 3.0 * cell_width;
    let expected_a2_z = 3.0 * cell_width;
    let expected_b1_x = 20.0 * cell_width;
    let expected_b1_z = 20.0 * cell_width;

    assert_eq!(game.state().player_states.len(), 3);

    let tolerance = 0.01;

    assert!(
        (game.state().player_states[0].position.x.get::<meter>() - expected_a1_x).abs() < tolerance
    );
    assert!(
        (game.state().player_states[0].position.z.get::<meter>() - expected_a1_z).abs() < tolerance
    );
    assert!(
        (game.state().player_states[1].position.x.get::<meter>() - expected_a2_x).abs() < tolerance
    );
    assert!(
        (game.state().player_states[1].position.z.get::<meter>() - expected_a2_z).abs() < tolerance
    );
    assert!(
        (game.state().player_states[2].position.x.get::<meter>() - expected_b1_x).abs() < tolerance
    );
    assert!(
        (game.state().player_states[2].position.z.get::<meter>() - expected_b1_z).abs() < tolerance
    );

    for player_state in &game.state().player_states {
        assert_eq!(player_state.position.y.get::<meter>(), 0.0);
    }
}

#[test]
fn apply_state_replaces_state_when_valid() {
    let mut game = GameBuilder::new(create_test_config(), deterministic_rng()).build();
    let mut snapshot = game.state().clone();
    snapshot.elapsed_time = 12.5;
    snapshot.stage = GameStage::Play;
    snapshot.ball_state.position = Point3D::from_meters(1.0, 0.0, 2.0);
    snapshot.ball_state.possessed_by = Some(0);

    game.apply_state(snapshot.clone()).unwrap();

    assert_eq!(game.state(), &snapshot);
}

#[test]
fn apply_state_rejects_wrong_player_states_count() {
    let mut game = GameBuilder::new(create_test_config(), deterministic_rng()).build();
    let mut snapshot = game.state().clone();
    snapshot.player_states.pop();

    let error = game.apply_state(snapshot).unwrap_err();

    assert!(error.contains("player_states length"));
}

#[test]
fn apply_state_rejects_wrong_player_stats_count() {
    let mut game = GameBuilder::new(create_test_config(), deterministic_rng()).build();
    let mut snapshot = game.state().clone();
    snapshot.player_stats.pop();

    let error = game.apply_state(snapshot).unwrap_err();

    assert!(error.contains("player_stats length"));
}

#[test]
fn apply_state_rejects_wrong_referee_states_count() {
    let mut game = GameBuilder::new(create_test_config(), deterministic_rng()).build();
    let mut snapshot = game.state().clone();
    snapshot.referee_states.clear();

    let error = game.apply_state(snapshot).unwrap_err();

    assert!(error.contains("referee_states length"));
}

#[test]
fn apply_state_rejects_out_of_bounds_possession() {
    let mut game = GameBuilder::new(create_test_config(), deterministic_rng()).build();
    let mut snapshot = game.state().clone();
    snapshot.ball_state.possessed_by = Some(99);

    let error = game.apply_state(snapshot).unwrap_err();

    assert!(error.contains("possessed_by"));
}

#[test]
fn apply_state_rejects_team_stats_absent_from_config() {
    let mut config = create_test_config();
    config.players.retain(|player| player.team == Team::A);
    let mut game = GameBuilder::new(config, deterministic_rng()).build();
    let mut snapshot = game.state().clone();
    snapshot.team_stats.insert(Team::B, StatSet::default());

    let error = game.apply_state(snapshot).unwrap_err();

    assert!(error.contains("team_stats"));
}

#[test]
fn test_player_initial_position_in_setup_stage() {
    let config = create_test_config();
    let field_length = config.field.length().get::<meter>();
    let game = GameBuilder::new(config, deterministic_rng())
        .with_stage(GameStage::Setup("start".to_string()))
        .build();

    let expected_x = -5.0;
    let expected_z = field_length / 2.0;

    for player_state in &game.state().player_states {
        assert!(
            (player_state.position.x.get::<meter>() - expected_x).abs() < 0.01,
            "Setup X should be -5, got {}",
            player_state.position.x.get::<meter>()
        );
        assert!(
            (player_state.position.z.get::<meter>() - expected_z).abs() < 0.01,
            "Setup Z should be field_length/2, got {}",
            player_state.position.z.get::<meter>()
        );
    }
}

#[test]
fn setup_stage_initializes_players_as_idle() {
    let game = GameBuilder::new(create_test_config(), deterministic_rng())
        .with_stage(GameStage::Setup("start".to_string()))
        .build();

    for player_state in &game.state().player_states {
        assert_eq!(player_state.decision, DecisionState::Idle);
        assert!(player_state.current_decision().is_none());
    }
}

#[test]
fn play_stage_initializes_players_as_requested() {
    let game = GameBuilder::new(create_test_config(), deterministic_rng())
        .with_stage(GameStage::Play)
        .build();

    for player_state in &game.state().player_states {
        assert_eq!(player_state.decision, DecisionState::Requested);
        assert!(player_state.current_decision().is_none());
    }
}

#[test]
fn current_decision_is_only_present_for_pending_and_active() {
    let decision = Decision::Stop;
    let cases = [
        (DecisionState::Idle, None),
        (DecisionState::Requested, None),
        (DecisionState::Pending(decision.clone()), Some(&decision)),
        (DecisionState::Active(decision.clone()), Some(&decision)),
    ];

    for (state, expected) in cases {
        let player_state = PlayerState {
            decision: state.clone(),
            ..PlayerState::default()
        };
        assert_eq!(
            player_state.current_decision(),
            expected,
            "wrong decision for {state:?}"
        );
    }
}
