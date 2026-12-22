use super::*;
use crate::region::GridCell;
use crate::test_utils::deterministic_rng;

fn make_tactical_positions(
    basic: GridCell,
    attack: GridCell,
    defence: GridCell,
) -> HashMap<String, GridCell> {
    HashMap::from([
        (TACTICAL_POSITION_BASIC.to_string(), basic),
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

    let basic_a1 = GridCell::new(1, 1).unwrap();
    let basic_a2 = GridCell::new(3, 3).unwrap();
    let basic_b = GridCell::new(20, 20).unwrap();

    let attack_a1 = GridCell::new(1, 1).unwrap();
    let attack_a2 = GridCell::new(3, 3).unwrap();
    let attack_b = GridCell::new(20, 20).unwrap();

    let defence_a1 = GridCell::new(1, 3).unwrap();
    let defence_a2 = GridCell::new(3, 5).unwrap();
    let defence_b = GridCell::new(20, 22).unwrap();

    GameConfig {
        field,
        players: vec![
            PlayerDef::new(
                Team::A,
                1,
                "Player A1".to_string(),
                "function make_decision() return {} end".to_string(),
                make_tactical_positions(basic_a1, attack_a1, defence_a1),
            ),
            PlayerDef::new(
                Team::A,
                2,
                "Player A2".to_string(),
                "function make_decision() return {} end".to_string(),
                make_tactical_positions(basic_a2, attack_a2, defence_a2),
            ),
            PlayerDef::new(
                Team::B,
                1,
                "Player B1".to_string(),
                "function make_decision() return {} end".to_string(),
                make_tactical_positions(basic_b, attack_b, defence_b),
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
fn test_player_initial_position_from_basic_tactical_position() {
    let config = create_test_config();
    let grid_dims = config.field.grid_dimensions();
    let field_width = config.field.width().get::<meter>();
    let expected: Vec<Point3D> = config
        .players
        .iter()
        .map(|player| {
            player.tactical_positions[TACTICAL_POSITION_BASIC].center(grid_dims, field_width)
        })
        .collect();

    let game = GameBuilder::new(config, deterministic_rng())
        .with_stage(GameStage::Play)
        .build();

    assert_eq!(game.state().player_states.len(), expected.len());
    for (player_state, expected_position) in game.state().player_states.iter().zip(expected) {
        assert_eq!(player_state.position, expected_position);
        assert_eq!(player_state.position.y.get::<meter>(), 0.0);
    }
}

#[test]
#[should_panic(expected = "basic")]
fn game_builder_with_stage_play_panics_without_basic_tactical_position() {
    let mut config = create_test_config();
    config.players[0]
        .tactical_positions
        .remove(TACTICAL_POSITION_BASIC);

    GameBuilder::new(config, deterministic_rng())
        .with_stage(GameStage::Play)
        .build();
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

#[test]
fn stat_set_iterates_populated_and_empty_entries() {
    let empty = StatSet::default();
    assert_eq!(empty.iter().collect::<Vec<_>>(), Vec::new());

    let mut stats = StatSet::default();
    stats.set("score", 2.0);
    stats.set("fouls", 3.5);

    let mut entries: Vec<(&str, f64)> = stats.iter().collect();
    entries.sort_by(|a, b| a.0.cmp(b.0));

    assert_eq!(entries, vec![("fouls", 3.5), ("score", 2.0)]);
}
