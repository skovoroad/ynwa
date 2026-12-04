use super::*;
use crate::field::zones::{Point3D, Velocity3D};
use crate::field::Field;
use crate::game::{
    BallDef, Decision, DecisionState, DecisionTarget, GameBuilder, GameConfig, GameStage,
    PlayerDef, PlayerState, RefereeDef, REGION_START_POSITION,
};
use crate::journal::{JournalEntry, JournalEvent, JournalPlayerRef};
use crate::region::GridCell;
use crate::rng::RngManager;
use crate::team::Team;
use crate::test_utils::{attach_journal, deterministic_rng, SequenceRngManager};
use std::collections::HashMap;

fn create_test_field() -> Field {
    Field::from_meters(100.0, 60.0, 20, 40)
}

// Possession tests need Play stage — the system is a no-op in Setup.
fn make_play_game(config: GameConfig) -> Game {
    GameBuilder::new(config, deterministic_rng())
        .with_stage(GameStage::Play)
        .build()
}

/// Play-stage game whose RNG draws raw values from `sequence` (repeated cyclically).
fn make_play_game_with(config: GameConfig, sequence: Vec<f32>) -> Game {
    GameBuilder::new(config, Box::new(SequenceRngManager::new(sequence)))
        .with_stage(GameStage::Play)
        .build()
}

fn create_test_player(
    team: Team,
    number: u32,
    tackle_rate: u32,
    position: Point3D,
) -> (PlayerDef, PlayerState) {
    let grid_dims = create_test_field().grid_dimensions();
    let start_region = grid_dims
        .create_region(GridCell::new(1, 1).unwrap(), GridCell::new(1, 1).unwrap())
        .unwrap();

    let player_def = PlayerDef::new(
        team,
        number,
        format!("Player {}", number),
        "function make_decision() return {} end".to_string(),
        HashMap::from([(REGION_START_POSITION.to_string(), start_region)]),
    )
    .with_tackle_rate(tackle_rate);

    let player_state = PlayerState {
        position,
        velocity: Velocity3D::default(),
        last_decision_time: 0.0,
        decision: DecisionState::Idle,
        decision_reason: None,
        last_error: None,
        is_ready: false,
    };

    (player_def, player_state)
}

#[test]
fn test_no_players_nearby() {
    let field = create_test_field();

    // Ball at center
    let ball_pos = Point3D::from_meters(50.0, 30.0, 0.0);

    // Player far away (10m)
    let (player_def, player_state) =
        create_test_player(Team::A, 1, 50, Point3D::from_meters(60.0, 30.0, 0.0));

    let config = GameConfig {
        field,
        players: vec![player_def],
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: crate::game::ScriptingConfig::empty(),
    };

    let mut game = make_play_game(config);
    game.state.ball_state.position = ball_pos;
    game.state.player_states = vec![player_state];
    game.state.ball_state.possessed_by = None;

    let mut system = BallPossessionSystem::new();
    system.update(&mut game, 0.0);

    // No possession should be assigned
    assert_eq!(game.state.ball_state.possessed_by, None);
}

#[test]
fn test_single_player_nearby() {
    let field = create_test_field();

    // Ball at center
    let ball_pos = Point3D::from_meters(50.0, 30.0, 0.0);

    // Player within 1m
    let (player_def, player_state) =
        create_test_player(Team::A, 1, 50, Point3D::from_meters(50.5, 30.0, 0.0));

    let config = GameConfig {
        field,
        players: vec![player_def],
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: crate::game::ScriptingConfig::empty(),
    };

    let mut game = make_play_game(config);
    game.state.ball_state.position = ball_pos;
    game.state.player_states = vec![player_state];
    game.state.ball_state.possessed_by = None;

    let mut system = BallPossessionSystem::new();
    system.update(&mut game, 0.0);

    // Player 0 should have possession
    assert_eq!(game.state.ball_state.possessed_by, Some(0));
}

#[test]
fn test_possession_change_syncs_ball_velocity_to_winner() {
    let field = create_test_field();

    let ball_pos = Point3D::from_meters(50.0, 30.0, 0.0);

    let (player_def, mut player_state) =
        create_test_player(Team::A, 1, 50, Point3D::from_meters(50.5, 30.0, 0.0));
    player_state.velocity = Velocity3D::from_meters_per_second(3.0, 0.0, 4.0);
    let winner_velocity = player_state.velocity;

    let config = GameConfig {
        field,
        players: vec![player_def],
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: crate::game::ScriptingConfig::empty(),
    };

    let mut game = make_play_game(config);
    game.state.ball_state.position = ball_pos;
    game.state.ball_state.velocity = Velocity3D::from_meters_per_second(20.0, 0.0, 0.0);
    game.state.ball_state.possessed_by = None;
    game.state.player_states = vec![player_state];

    let mut system = BallPossessionSystem::new();
    system.update(&mut game, 0.0);

    assert_eq!(game.state.ball_state.possessed_by, Some(0));
    assert_eq!(game.state.ball_state.velocity, winner_velocity);
}

#[test]
fn test_two_players_deterministic_selection() {
    let field = create_test_field();

    // Ball at center
    let ball_pos = Point3D::from_meters(50.0, 30.0, 0.0);

    // Two players within 1m, different tackle rates
    let (player1_def, player1_state) = create_test_player(
        Team::A,
        1,
        80, // High tackle rate
        Point3D::from_meters(50.5, 30.0, 0.0),
    );

    let (player2_def, player2_state) = create_test_player(
        Team::A,
        2,
        40, // Low tackle rate
        Point3D::from_meters(49.5, 30.0, 0.0),
    );

    let config = GameConfig {
        field,
        players: vec![player1_def, player2_def],
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: crate::game::ScriptingConfig::empty(),
    };

    let mut game = make_play_game(config);
    game.state.ball_state.position = ball_pos;
    game.state.player_states = vec![player1_state, player2_state];
    game.state.ball_state.possessed_by = None;

    // Default RNG (temperature 0): scores equal tackle rates, so player 0 (80) wins over player 1 (40)
    let mut system = BallPossessionSystem::new();
    system.update(&mut game, 0.0);

    // Player 0 (tackle_rate=80) should win
    assert_eq!(game.state.ball_state.possessed_by, Some(0));
}

#[test]
fn test_two_players_probabilistic_upset() {
    let field = create_test_field();

    // Ball at center
    let ball_pos = Point3D::from_meters(50.0, 30.0, 0.0);

    // Two players within 1m, different tackle rates
    let (player1_def, player1_state) = create_test_player(
        Team::A,
        1,
        80, // High tackle rate
        Point3D::from_meters(50.5, 30.0, 0.0),
    );

    let (player2_def, player2_state) = create_test_player(
        Team::A,
        2,
        40, // Low tackle rate
        Point3D::from_meters(49.5, 30.0, 0.0),
    );

    let config = GameConfig {
        field,
        players: vec![player1_def, player2_def],
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: crate::game::ScriptingConfig::empty(),
    };

    let mut game = make_play_game_with(config, vec![0.0, 1.0]);
    game.state.ball_state.position = ball_pos;
    game.state.player_states = vec![player1_state, player2_state];
    game.state.ball_state.possessed_by = None;

    let mut system = BallPossessionSystem::new();
    system.update(&mut game, 0.0);

    // Player 1 (index 1) should win due to lucky roll
    assert_eq!(game.state.ball_state.possessed_by, Some(1));
}

#[test]
fn test_extreme_difference_weak_can_still_win() {
    let field = create_test_field();

    // Ball at center
    let ball_pos = Point3D::from_meters(50.0, 30.0, 0.0);

    // Extreme difference: 100 vs 10
    let (player1_def, player1_state) = create_test_player(
        Team::A,
        1,
        100, // Maximum tackle rate
        Point3D::from_meters(50.5, 30.0, 0.0),
    );

    let (player2_def, player2_state) = create_test_player(
        Team::A,
        2,
        10, // Minimum tackle rate
        Point3D::from_meters(49.5, 30.0, 0.0),
    );

    let config = GameConfig {
        field,
        players: vec![player1_def, player2_def],
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: crate::game::ScriptingConfig::empty(),
    };

    let mut game = make_play_game_with(config, vec![0.0, 1.0]);
    game.state.ball_state.position = ball_pos;
    game.state.player_states = vec![player1_state, player2_state];
    game.state.ball_state.possessed_by = None;

    let mut system = BallPossessionSystem::new();
    system.update(&mut game, 0.0);

    // Player 0 still wins (50 > 15)
    assert_eq!(game.state.ball_state.possessed_by, Some(0));
}

#[test]
fn test_moderate_difference_upset_possible() {
    let field = create_test_field();

    // Ball at center
    let ball_pos = Point3D::from_meters(50.0, 30.0, 0.0);

    // Moderate difference where upset is theoretically possible
    let (player1_def, player1_state) = create_test_player(
        Team::A,
        1,
        60, // Good tackle rate
        Point3D::from_meters(50.5, 30.0, 0.0),
    );

    let (player2_def, player2_state) = create_test_player(
        Team::A,
        2,
        45, // Decent tackle rate
        Point3D::from_meters(49.5, 30.0, 0.0),
    );

    let config = GameConfig {
        field,
        players: vec![player1_def, player2_def],
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: crate::game::ScriptingConfig::empty(),
    };

    let mut game = make_play_game_with(config, vec![0.0, 1.0]);
    game.state.ball_state.position = ball_pos;
    game.state.player_states = vec![player1_state, player2_state];
    game.state.ball_state.possessed_by = None;

    let mut system = BallPossessionSystem::new();
    system.update(&mut game, 0.0);

    // Player 1 wins with lucky roll
    assert_eq!(game.state.ball_state.possessed_by, Some(1));
}

#[test]
fn test_possession_cooldown_prevents_immediate_change() {
    let field = create_test_field();

    // Ball at center
    let ball_pos = Point3D::from_meters(50.0, 30.0, 0.0);

    // Two players within 1m
    let (player1_def, player1_state) =
        create_test_player(Team::A, 1, 80, Point3D::from_meters(50.5, 30.0, 0.0));

    let (player2_def, player2_state) =
        create_test_player(Team::A, 2, 70, Point3D::from_meters(49.5, 30.0, 0.0));

    let config = GameConfig {
        field,
        players: vec![player1_def, player2_def],
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: crate::game::ScriptingConfig::empty(),
    };

    let mut game = make_play_game(config);
    game.state.ball_state.position = ball_pos;
    game.state.player_states = vec![player1_state, player2_state];
    game.state.ball_state.possessed_by = None;

    let mut system = BallPossessionSystem::new();

    // First update at t=0.0 - should assign possession
    system.update(&mut game, 0.0);
    let first_owner = game.state.ball_state.possessed_by;
    assert!(first_owner.is_some());
    assert_eq!(game.state.ball_state.possession_cooldown_until, 1.0);

    // Second update at t=0.1 (within cooldown) - should NOT change
    system.update(&mut game, 0.1);
    assert_eq!(game.state.ball_state.possessed_by, first_owner);
    assert_eq!(game.state.ball_state.possession_cooldown_until, 1.0); // Unchanged

    // Third update at t=0.99 (still within cooldown) - should NOT change
    system.update(&mut game, 0.99);
    assert_eq!(game.state.ball_state.possessed_by, first_owner);
    assert_eq!(game.state.ball_state.possession_cooldown_until, 1.0); // Unchanged
}

#[test]
fn test_possession_cooldown_allows_change_after_timeout() {
    let field = create_test_field();

    // Ball at center
    let ball_pos = Point3D::from_meters(50.0, 30.0, 0.0);

    // Two players within 1m - DIFFERENT TEAMS
    let (player1_def, player1_state) =
        create_test_player(Team::A, 1, 80, Point3D::from_meters(50.5, 30.0, 0.0));

    let (player2_def, player2_state) = create_test_player(
        Team::B, // Different team!
        7,
        90,
        Point3D::from_meters(49.5, 30.0, 0.0),
    );

    let config = GameConfig {
        field,
        players: vec![player1_def, player2_def],
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: crate::game::ScriptingConfig::empty(),
    };

    let mut game = make_play_game(config);
    game.state.ball_state.position = ball_pos;
    game.state.player_states = vec![player1_state, player2_state];

    // Team A player 0 owns the ball, the cooldown has already elapsed.
    game.state.ball_state.possessed_by = Some(0);
    game.state.ball_state.possession_cooldown_until = 2.0;

    let mut system = BallPossessionSystem::new();

    // Update just before the cooldown expires - the stronger challenger is blocked.
    system.update(&mut game, 1.99);
    assert_eq!(game.state.ball_state.possessed_by, Some(0));
    assert_eq!(game.state.ball_state.possession_cooldown_until, 2.0);

    // Update after the cooldown - the stronger challenger steals.
    system.update(&mut game, 2.01);
    assert_eq!(game.state.ball_state.possessed_by, Some(1));
    assert_eq!(game.state.ball_state.possession_cooldown_until, 3.01);
}

#[test]
fn test_two_player_contest_does_not_bounce_after_change() {
    let field = create_test_field();
    let ball_pos = Point3D::from_meters(50.0, 30.0, 0.0);

    let (player1_def, player1_state) =
        create_test_player(Team::A, 1, 80, Point3D::from_meters(50.5, 30.0, 0.0));
    let (player2_def, player2_state) =
        create_test_player(Team::B, 7, 90, Point3D::from_meters(49.5, 30.0, 0.0));

    let config = GameConfig {
        field,
        players: vec![player1_def, player2_def],
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: crate::game::ScriptingConfig::empty(),
    };

    let mut game = make_play_game(config);
    game.state.ball_state.position = ball_pos;
    game.state.player_states = vec![player1_state, player2_state];
    game.state.ball_state.possessed_by = Some(0);
    game.state.ball_state.possession_cooldown_until = 0.0;

    let mut system = BallPossessionSystem::new();

    // The stronger challenger wins the first tackle.
    system.update(&mut game, 0.0);
    assert_eq!(game.state.ball_state.possessed_by, Some(1));
    assert_eq!(game.state.ball_state.possession_cooldown_until, 1.0);

    // Immediate next tick is within the cooldown: possession must not bounce back.
    system.update(&mut game, 0.5);
    assert_eq!(game.state.ball_state.possessed_by, Some(1));
    assert_eq!(game.state.ball_state.possession_cooldown_until, 1.0);

    // The former owner re-contests after the cooldown but is weaker and cannot win back.
    system.update(&mut game, 1.01);
    assert_eq!(game.state.ball_state.possessed_by, Some(1));
    assert_eq!(game.state.ball_state.possession_cooldown_until, 2.01);
}

/// Offsets (dx, dz) that place up to four players within `POSSESSION_RADIUS` around the ball.
const CONTEST_OFFSETS: [(f32, f32); 4] = [(0.5, 0.0), (-0.5, 0.0), (0.0, 0.5), (0.0, -0.5)];

/// Play-stage game on a centred ball with `(team, number, tackle_rate)` players around it.
fn contest_game_with_rng(
    players: Vec<(Team, u32, u32)>,
    owner: Option<usize>,
    rng: Box<dyn RngManager>,
) -> Game {
    let mut defs = Vec::new();
    let mut states = Vec::new();
    for (index, (team, number, tackle_rate)) in players.into_iter().enumerate() {
        let (dx, dz) = CONTEST_OFFSETS[index % CONTEST_OFFSETS.len()];
        let (def, state) = create_test_player(
            team,
            number,
            tackle_rate,
            Point3D::from_meters(50.0 + dx, 30.0, dz),
        );
        defs.push(def);
        states.push(state);
    }

    let config = GameConfig {
        field: create_test_field(),
        players: defs,
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: crate::game::ScriptingConfig::empty(),
    };

    let mut game = GameBuilder::new(config, rng)
        .with_stage(GameStage::Play)
        .build();
    game.state.ball_state.position = Point3D::from_meters(50.0, 30.0, 0.0);
    game.state.player_states = states;
    game.state.ball_state.possessed_by = owner;
    game.state.ball_state.possession_cooldown_until = 0.0;
    game
}

fn contest_game(players: Vec<(Team, u32, u32)>, owner: Option<usize>) -> Game {
    contest_game_with_rng(players, owner, deterministic_rng())
}

fn player_ref(game: &Game, index: usize) -> JournalPlayerRef {
    let player = &game.config().players[index];
    JournalPlayerRef {
        player_index: index,
        team: player.team,
        number: player.number,
    }
}

#[test]
fn defended_tackle_records_contest_without_possession_change() {
    let mut game = contest_game(vec![(Team::A, 1, 90), (Team::B, 2, 40)], Some(0));
    let collection = attach_journal(&mut game);

    BallPossessionSystem::new().update(&mut game, 1.0);

    assert_eq!(
        collection.borrow().as_slice(),
        &[JournalEntry {
            timestamp: 1.0,
            event: JournalEvent::PossessionContest {
                previous_owner: Some(player_ref(&game, 0)),
                candidates: vec![player_ref(&game, 0), player_ref(&game, 1)],
                winner: player_ref(&game, 0),
            },
        }]
    );
    assert_eq!(game.state.ball_state.possessed_by, Some(0));
}

#[test]
fn won_tackle_records_contest_before_possession_change() {
    let mut game = contest_game(vec![(Team::A, 1, 60), (Team::B, 2, 80)], Some(0));
    let collection = attach_journal(&mut game);

    BallPossessionSystem::new().update(&mut game, 1.0);

    let entries = collection.borrow();
    assert_eq!(entries.len(), 2);
    assert_eq!(
        entries[0].event,
        JournalEvent::PossessionContest {
            previous_owner: Some(player_ref(&game, 0)),
            candidates: vec![player_ref(&game, 0), player_ref(&game, 1)],
            winner: player_ref(&game, 1),
        }
    );
    assert_eq!(
        entries[1].event,
        JournalEvent::PossessionChange {
            possessed_by: Some(1),
            possessed_by_team: Some(Team::B),
            possessed_by_number: Some(2),
            last_possessing_team: Some(Team::B),
        }
    );
    assert_eq!(entries[0].timestamp, entries[1].timestamp);
}

#[test]
fn contested_free_ball_records_contest_before_possession_change() {
    let mut game = contest_game(vec![(Team::A, 1, 70), (Team::B, 2, 70)], None);
    let collection = attach_journal(&mut game);

    BallPossessionSystem::new().update(&mut game, 1.0);

    let entries = collection.borrow();
    assert_eq!(entries.len(), 2);
    assert_eq!(
        entries[0].event,
        JournalEvent::PossessionContest {
            previous_owner: None,
            candidates: vec![player_ref(&game, 0), player_ref(&game, 1)],
            winner: player_ref(&game, 0),
        }
    );
    assert_eq!(
        entries[1].event,
        JournalEvent::PossessionChange {
            possessed_by: Some(0),
            possessed_by_team: Some(Team::A),
            possessed_by_number: Some(1),
            last_possessing_team: Some(Team::A),
        }
    );
    assert_eq!(entries[0].timestamp, entries[1].timestamp);
}

#[test]
fn uncontested_free_ball_pickup_records_no_contest() {
    let mut game = possession_game(
        Point3D::from_meters(50.0, 30.0, 0.0),
        Point3D::from_meters(50.5, 30.0, 0.0),
    );
    let collection = attach_journal(&mut game);

    BallPossessionSystem::new().update(&mut game, 1.0);

    let entries = collection.borrow().to_vec();
    assert_eq!(entries.len(), 1);
    assert!(matches!(
        entries[0].event,
        JournalEvent::PossessionChange { .. }
    ));
}

#[test]
fn uncontested_free_ball_pickup_leaves_cooldown_unchanged() {
    for prior_cooldown in [0.0, 0.5] {
        let mut game = possession_game(
            Point3D::from_meters(50.0, 30.0, 0.0),
            Point3D::from_meters(50.5, 30.0, 0.0),
        );
        game.state.ball_state.possession_cooldown_until = prior_cooldown;

        BallPossessionSystem::new().update(&mut game, 1.0);

        assert_eq!(game.state.ball_state.possessed_by, Some(0));
        assert_eq!(
            game.state.ball_state.possession_cooldown_until, prior_cooldown,
            "an uncontested pickup must not start the tackle cooldown (prior {prior_cooldown})"
        );
    }
}

#[test]
fn opponent_can_tackle_immediately_after_uncontested_pickup() {
    let mut game = contest_game(vec![(Team::A, 1, 60), (Team::B, 2, 80)], None);
    // The stronger opponent starts outside the contest radius.
    game.state.player_states[1].position = Point3D::from_meters(60.0, 30.0, 0.0);
    let mut system = BallPossessionSystem::new();

    // The lone player claims the free ball without starting the cooldown.
    system.update(&mut game, 1.0);
    assert_eq!(game.state.ball_state.possessed_by, Some(0));
    assert_eq!(game.state.ball_state.possession_cooldown_until, 0.0);

    // The opponent closes in on the next tick and contests immediately.
    game.state.player_states[1].position = Point3D::from_meters(49.5, 30.0, 0.5);
    system.update(&mut game, 1.1);

    assert_eq!(game.state.ball_state.possessed_by, Some(1));
    assert_eq!(game.state.ball_state.possession_cooldown_until, 2.1);
}

#[test]
fn teammates_only_proximity_records_no_contest() {
    let mut game = contest_game(vec![(Team::A, 1, 70), (Team::A, 2, 70)], Some(0));
    let collection = attach_journal(&mut game);

    BallPossessionSystem::new().update(&mut game, 1.0);

    assert!(collection.borrow().is_empty());
    assert_eq!(game.state.ball_state.possessed_by, Some(0));
}

#[test]
fn owner_retains_against_weaker_challenger() {
    let mut game = contest_game(vec![(Team::A, 1, 100), (Team::B, 2, 10)], Some(0));
    let collection = attach_journal(&mut game);

    let mut system = BallPossessionSystem::new();
    system.update(&mut game, 1.0);

    assert_eq!(game.state.ball_state.possessed_by, Some(0));
    assert_eq!(game.state.ball_state.possession_cooldown_until, 2.0);
    let entries = collection.borrow();
    assert_eq!(
        entries.len(),
        1,
        "a defended tackle must record exactly one contest"
    );
    assert!(matches!(
        entries[0].event,
        JournalEvent::PossessionContest { .. }
    ));
}

#[test]
fn equal_tackle_rate_tie_favours_current_owner() {
    for owner in [0, 1] {
        let mut game = contest_game(vec![(Team::A, 1, 70), (Team::B, 2, 70)], Some(owner));
        let collection = attach_journal(&mut game);

        let mut system = BallPossessionSystem::new();
        system.update(&mut game, 1.0);

        assert_eq!(
            game.state.ball_state.possessed_by,
            Some(owner),
            "owner {owner} must retain possession on an equal-rate tie"
        );
        assert_eq!(game.state.ball_state.possession_cooldown_until, 2.0);
        let entries = collection.borrow();
        assert_eq!(
            entries.as_slice(),
            &[JournalEntry {
                timestamp: 1.0,
                event: JournalEvent::PossessionContest {
                    previous_owner: Some(player_ref(&game, owner)),
                    candidates: vec![player_ref(&game, 0), player_ref(&game, 1)],
                    winner: player_ref(&game, owner),
                },
            }]
        );
    }
}

#[test]
fn free_ball_tie_breaks_by_lowest_index() {
    let mut game = contest_game(vec![(Team::A, 1, 70), (Team::B, 2, 70)], None);
    let collection = attach_journal(&mut game);

    let mut system = BallPossessionSystem::new();
    system.update(&mut game, 1.0);

    assert_eq!(game.state.ball_state.possessed_by, Some(0));
    assert_eq!(game.state.ball_state.possession_cooldown_until, 2.0);
    assert_eq!(collection.borrow().len(), 2);
    assert_eq!(
        game.state.player_states[0].decision,
        DecisionState::Requested,
        "only the lowest-index winner must wake"
    );
    assert_eq!(
        game.state.player_states[1].decision,
        DecisionState::Idle,
        "the losing tied candidate must keep its prior decision"
    );
}

#[test]
fn owner_retains_against_multiple_weaker_challengers() {
    let mut game = contest_game(
        vec![(Team::A, 1, 90), (Team::B, 2, 50), (Team::B, 3, 60)],
        Some(0),
    );

    let mut system = BallPossessionSystem::new();
    system.update(&mut game, 1.0);

    assert_eq!(game.state.ball_state.possessed_by, Some(0));
    assert_eq!(game.state.ball_state.possession_cooldown_until, 2.0);
}

#[test]
fn strongest_challenger_wins_multi_opponent_contest() {
    let mut game = contest_game(
        vec![(Team::A, 1, 40), (Team::B, 2, 50), (Team::B, 3, 80)],
        Some(0),
    );
    let collection = attach_journal(&mut game);

    let mut system = BallPossessionSystem::new();
    system.update(&mut game, 1.0);

    assert_eq!(game.state.ball_state.possessed_by, Some(2));
    assert_eq!(game.state.ball_state.possession_cooldown_until, 2.0);
    let entries = collection.borrow();
    assert_eq!(entries.len(), 2);
    assert_eq!(
        entries[0].event,
        JournalEvent::PossessionContest {
            previous_owner: Some(player_ref(&game, 0)),
            candidates: vec![
                player_ref(&game, 0),
                player_ref(&game, 1),
                player_ref(&game, 2),
            ],
            winner: player_ref(&game, 2),
        }
    );
    assert_eq!(
        entries[1].event,
        JournalEvent::PossessionChange {
            possessed_by: Some(2),
            possessed_by_team: Some(Team::B),
            possessed_by_number: Some(3),
            last_possessing_team: Some(Team::B),
        }
    );
}

#[test]
fn candidates_are_listed_in_ascending_player_index_order() {
    let mut game = contest_game(
        vec![
            (Team::B, 1, 10),
            (Team::B, 2, 10),
            (Team::A, 1, 100),
            (Team::B, 3, 10),
        ],
        Some(2),
    );
    let collection = attach_journal(&mut game);

    BallPossessionSystem::new().update(&mut game, 1.0);

    let entries = collection.borrow();
    let JournalEvent::PossessionContest {
        previous_owner,
        candidates,
        winner,
    } = &entries[0].event
    else {
        panic!("expected a possession contest, got {:?}", entries[0].event);
    };
    assert_eq!(*previous_owner, Some(player_ref(&game, 2)));
    assert_eq!(*winner, player_ref(&game, 2));
    assert_eq!(
        candidates,
        &vec![
            player_ref(&game, 0),
            player_ref(&game, 1),
            player_ref(&game, 2),
            player_ref(&game, 3),
        ]
    );
}

#[test]
fn repeated_contests_each_record_a_contest() {
    let mut game = contest_game(vec![(Team::A, 1, 100), (Team::B, 2, 10)], Some(0));
    let collection = attach_journal(&mut game);
    let mut system = BallPossessionSystem::new();

    let timestamps = [1.0, 2.5, 4.0];
    for timestamp in timestamps {
        system.update(&mut game, timestamp);
    }

    let entries = collection.borrow();
    assert_eq!(entries.len(), timestamps.len());
    for (entry, timestamp) in entries.iter().zip(timestamps) {
        assert_eq!(entry.timestamp, timestamp);
        assert_eq!(
            entry.event,
            JournalEvent::PossessionContest {
                previous_owner: Some(player_ref(&game, 0)),
                candidates: vec![player_ref(&game, 0), player_ref(&game, 1)],
                winner: player_ref(&game, 0),
            }
        );
    }
    assert_eq!(game.state.ball_state.possessed_by, Some(0));
    assert_eq!(game.state.ball_state.possession_cooldown_until, 5.0);
}

#[test]
fn setup_and_restart_stages_record_no_contest() {
    for stage in [
        GameStage::Setup("test".to_string()),
        GameStage::Restart("test".to_string()),
    ] {
        let mut game = contest_game(vec![(Team::A, 1, 100), (Team::B, 2, 10)], Some(0));
        game.state.stage = stage;
        let collection = attach_journal(&mut game);

        BallPossessionSystem::new().update(&mut game, 1.0);

        assert!(
            collection.borrow().is_empty(),
            "Setup/Restart must not record a contest"
        );
        assert_eq!(game.state.ball_state.possessed_by, Some(0));
    }
}

#[test]
fn non_winners_keep_their_decision_state_on_transfer() {
    let mut game = contest_game(
        vec![
            (Team::A, 1, 60),
            (Team::B, 2, 80),
            (Team::A, 3, 50),
            (Team::A, 4, 40),
        ],
        Some(0),
    );
    game.state.player_states[0].decision = DecisionState::Idle;
    game.state.player_states[1].decision = DecisionState::Idle;
    game.state.player_states[2].decision = DecisionState::Requested;
    game.state.player_states[3].decision = DecisionState::Active(Decision::Stop);

    let mut system = BallPossessionSystem::new();
    system.update(&mut game, 1.0);

    assert_eq!(game.state.ball_state.possessed_by, Some(1));
    assert_eq!(
        game.state.player_states[1].decision,
        DecisionState::Requested,
        "winner must wake"
    );
    assert_eq!(
        game.state.player_states[0].decision,
        DecisionState::Idle,
        "idle former owner must keep its decision"
    );
    assert_eq!(
        game.state.player_states[2].decision,
        DecisionState::Requested,
        "already-requested non-winner must keep its decision"
    );
    assert_eq!(
        game.state.player_states[3].decision,
        DecisionState::Active(Decision::Stop),
        "active non-winner must keep its decision"
    );
}

#[test]
fn weaker_challenger_can_win_probabilistic_upset() {
    let mut game = contest_game_with_rng(
        vec![(Team::A, 1, 60), (Team::B, 2, 30)],
        Some(0),
        Box::new(SequenceRngManager::new(vec![0.0, 1.0])),
    );

    let mut system = BallPossessionSystem::new();
    system.update(&mut game, 1.0);

    assert_eq!(game.state.ball_state.possessed_by, Some(1));
    assert_eq!(game.state.ball_state.possession_cooldown_until, 2.0);
}

#[test]
fn failed_tackle_sets_cooldown_without_transition() {
    let mut game = contest_game(
        vec![(Team::A, 1, 90), (Team::B, 2, 40), (Team::B, 3, 100)],
        Some(0),
    );
    // The strongest challenger starts outside the contest radius.
    game.state.player_states[2].position = Point3D::from_meters(60.0, 30.0, 0.0);
    game.state.player_states[0].decision = DecisionState::Idle;
    game.state.player_states[1].decision = DecisionState::Active(Decision::Stop);
    game.state.player_states[2].decision = DecisionState::Requested;
    let collection = attach_journal(&mut game);
    let mut system = BallPossessionSystem::new();

    // The weaker challenger loses, so the owner retains and the tackle cooldown starts.
    system.update(&mut game, 1.0);
    assert_eq!(game.state.ball_state.possessed_by, Some(0));
    assert_eq!(game.state.ball_state.possession_cooldown_until, 2.0);
    let entries = collection.borrow();
    assert_eq!(
        entries.len(),
        1,
        "a failed tackle must record only the contest"
    );
    assert!(matches!(
        entries[0].event,
        JournalEvent::PossessionContest { .. }
    ));
    drop(entries);
    assert_eq!(game.state.player_states[0].decision, DecisionState::Idle);
    assert_eq!(
        game.state.player_states[1].decision,
        DecisionState::Active(Decision::Stop)
    );
    assert_eq!(
        game.state.player_states[2].decision,
        DecisionState::Requested
    );

    // The strongest challenger closes in, but the cooldown still blocks the contest.
    game.state.player_states[2].position = Point3D::from_meters(49.5, 30.0, 0.5);
    system.update(&mut game, 1.9);
    assert_eq!(game.state.ball_state.possessed_by, Some(0));
    assert_eq!(game.state.ball_state.possession_cooldown_until, 2.0);
    assert_eq!(collection.borrow().len(), 1);

    // Once the cooldown expires, the stronger challenger steals the ball.
    system.update(&mut game, 2.01);
    assert_eq!(game.state.ball_state.possessed_by, Some(2));
    assert_eq!(game.state.ball_state.possession_cooldown_until, 3.01);
    assert_eq!(collection.borrow().len(), 3);
}

#[test]
fn test_no_possession_change_updates_timestamp() {
    let field = create_test_field();

    // Ball at center
    let ball_pos = Point3D::from_meters(50.0, 30.0, 0.0);

    // Single player
    let (player_def, player_state) =
        create_test_player(Team::A, 1, 50, Point3D::from_meters(50.5, 30.0, 0.0));

    let config = GameConfig {
        field,
        players: vec![player_def],
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: crate::game::ScriptingConfig::empty(),
    };

    let mut game = make_play_game(config);
    game.state.ball_state.position = ball_pos;
    game.state.player_states = vec![player_state];
    game.state.ball_state.possessed_by = None;

    let mut system = BallPossessionSystem::new();

    // First update - gets possession without starting the tackle cooldown
    system.update(&mut game, 0.0);
    assert_eq!(game.state.ball_state.possessed_by, Some(0));
    assert_eq!(game.state.ball_state.possession_cooldown_until, 0.0);

    // Second update - same player, no change
    system.update(&mut game, 2.0);
    assert_eq!(game.state.ball_state.possessed_by, Some(0));
    // Cooldown should NOT update because no opponent contested the ball
    assert_eq!(game.state.ball_state.possession_cooldown_until, 0.0);
}

#[test]
fn test_possession_change_wakes_only_winner() {
    let field = create_test_field();

    // Ball at center
    let ball_pos = Point3D::from_meters(50.0, 30.0, 0.0);

    // Three players: 2 near ball, 1 far away
    let (player1_def, mut player1_state) = create_test_player(
        Team::A,
        1,
        80,
        Point3D::from_meters(50.5, 30.0, 0.0), // Near ball
    );

    let (player2_def, mut player2_state) = create_test_player(
        Team::A,
        2,
        70,
        Point3D::from_meters(49.5, 30.0, 0.0), // Near ball
    );

    let (player3_def, mut player3_state) = create_test_player(
        Team::B,
        7,
        60,
        Point3D::from_meters(70.0, 30.0, 0.0), // Far from ball
    );

    // Set all players idle initially
    player1_state.decision = DecisionState::Idle;
    player2_state.decision = DecisionState::Idle;
    player3_state.decision = DecisionState::Idle;

    let config = GameConfig {
        field,
        players: vec![player1_def, player2_def, player3_def],
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: crate::game::ScriptingConfig::empty(),
    };

    let mut game = make_play_game(config);
    game.state.ball_state.position = ball_pos;
    game.state.player_states = vec![player1_state, player2_state, player3_state];
    game.state.ball_state.possessed_by = None;

    let mut system = BallPossessionSystem::new();

    // First update - possession changes from None to Some
    system.update(&mut game, 0.0);

    // Only the winner is woken up on possession change; non-winners keep their prior state.
    assert_eq!(
        game.state.player_states[0].decision,
        DecisionState::Requested,
        "winner should request a decision"
    );
    assert_eq!(
        game.state.player_states[1].decision,
        DecisionState::Idle,
        "losing nearby candidate should keep its prior decision"
    );
    assert_eq!(
        game.state.player_states[2].decision,
        DecisionState::Idle,
        "distant non-winner should keep its prior decision"
    );
}

#[test]
fn test_no_possession_change_no_decision_trigger() {
    let field = create_test_field();

    // Ball at center
    let ball_pos = Point3D::from_meters(50.0, 30.0, 0.0);

    // Two players near ball
    let (player1_def, player1_state) =
        create_test_player(Team::A, 1, 80, Point3D::from_meters(50.5, 30.0, 0.0));

    let (player2_def, player2_state) = create_test_player(
        Team::A,
        2,
        70,
        Point3D::from_meters(70.0, 30.0, 0.0), // Far away
    );

    let config = GameConfig {
        field,
        players: vec![player1_def, player2_def],
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: crate::game::ScriptingConfig::empty(),
    };

    let mut game = make_play_game(config);
    game.state.ball_state.position = ball_pos;
    game.state.player_states = vec![player1_state, player2_state];
    game.state.ball_state.possessed_by = None;

    let mut system = BallPossessionSystem::new();

    // First update - player 0 gets possession
    system.update(&mut game, 0.0);
    assert_eq!(game.state.ball_state.possessed_by, Some(0));

    // Reset decisions to idle
    game.state.player_states[0].decision = DecisionState::Idle;
    game.state.player_states[1].decision = DecisionState::Idle;

    // Second update after cooldown - same player still near ball, no change
    system.update(&mut game, 2.0);
    assert_eq!(game.state.ball_state.possessed_by, Some(0));

    // Decisions should stay idle because possession didn't change
    assert_eq!(
        game.state.player_states[0].decision,
        DecisionState::Idle,
        "Player 0 should stay idle"
    );
    assert_eq!(
        game.state.player_states[1].decision,
        DecisionState::Idle,
        "Player 1 should stay idle"
    );
}

#[test]
fn test_possession_transfer_wakes_only_challenger() {
    let field = create_test_field();

    // Ball at center
    let ball_pos = Point3D::from_meters(50.0, 30.0, 0.0);

    // Two players near ball
    let (player1_def, player1_state) =
        create_test_player(Team::A, 1, 70, Point3D::from_meters(50.5, 30.0, 0.0));

    let (player2_def, player2_state) = create_test_player(
        Team::B, // Different team!
        2,
        80,
        Point3D::from_meters(49.5, 30.0, 0.0),
    );

    let config = GameConfig {
        field,
        players: vec![player1_def, player2_def],
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: crate::game::ScriptingConfig::empty(),
    };

    let mut game = make_play_game(config);
    game.state.ball_state.position = ball_pos;
    game.state.player_states = vec![player1_state, player2_state];

    // Player 0 (Team A) owns the ball, the stronger opponent is in contact.
    game.state.ball_state.possessed_by = Some(0);
    game.state.ball_state.possession_cooldown_until = 0.0;

    let mut system = BallPossessionSystem::new();

    // Reset decisions
    game.state.player_states[0].decision = DecisionState::Idle;
    game.state.player_states[1].decision = DecisionState::Idle;

    // Update - the stronger challenger wins the tackle
    system.update(&mut game, 1.5);
    assert_eq!(game.state.ball_state.possessed_by, Some(1));

    // Only the challenger is woken up; the former owner keeps its prior decision.
    assert_eq!(
        game.state.player_states[1].decision,
        DecisionState::Requested,
        "challenger should request a decision after gaining the ball"
    );
    assert_eq!(
        game.state.player_states[0].decision,
        DecisionState::Idle,
        "former owner should keep its prior decision after losing the ball"
    );
}

#[test]
fn test_teammates_dont_steal_from_each_other() {
    let field = create_test_field();

    // Ball at center
    let ball_pos = Point3D::from_meters(50.0, 30.0, 0.0);

    // Three players from Team A, all near ball
    let (player1_def, player1_state) = create_test_player(
        Team::A,
        1,
        80, // High tackle rate
        Point3D::from_meters(50.5, 30.0, 0.0),
    );

    let (player2_def, player2_state) = create_test_player(
        Team::A,
        2,
        90, // Even higher tackle rate
        Point3D::from_meters(49.5, 30.0, 0.0),
    );

    let (player3_def, player3_state) =
        create_test_player(Team::A, 3, 70, Point3D::from_meters(50.0, 30.5, 0.0));

    let config = GameConfig {
        field,
        players: vec![player1_def, player2_def, player3_def],
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: crate::game::ScriptingConfig::empty(),
    };

    let mut game = make_play_game(config);
    game.state.ball_state.position = ball_pos;
    game.state.player_states = vec![player1_state, player2_state, player3_state];

    // Player 0 already has possession
    game.state.ball_state.possessed_by = Some(0);
    game.state.ball_state.possession_cooldown_until = 0.0;

    let mut system = BallPossessionSystem::new();

    // Update after cooldown - should NOT change (all teammates)
    system.update(&mut game, 2.0);

    // Player 0 should still have possession and no contest should have started
    assert_eq!(game.state.ball_state.possessed_by, Some(0));
    assert_eq!(game.state.ball_state.possession_cooldown_until, 0.0);
}

#[test]
fn test_opponents_can_steal_from_owner() {
    let field = create_test_field();

    // Ball at center
    let ball_pos = Point3D::from_meters(50.0, 30.0, 0.0);

    // Two players near ball - different teams
    let (player1_def, player1_state) =
        create_test_player(Team::A, 1, 70, Point3D::from_meters(50.5, 30.0, 0.0));

    let (player2_def, player2_state) = create_test_player(
        Team::B,
        7,
        80, // Higher tackle rate
        Point3D::from_meters(49.5, 30.0, 0.0),
    );

    let config = GameConfig {
        field,
        players: vec![player1_def, player2_def],
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: crate::game::ScriptingConfig::empty(),
    };

    let mut game = make_play_game(config);
    game.state.ball_state.position = ball_pos;
    game.state.player_states = vec![player1_state, player2_state];

    // Player 0 (Team A) has possession
    game.state.ball_state.possessed_by = Some(0);
    game.state.ball_state.possession_cooldown_until = 0.0;

    let mut system = BallPossessionSystem::new();

    // Update after cooldown - opponent can steal
    system.update(&mut game, 2.0);

    // Player 1 should steal the ball
    assert_eq!(game.state.ball_state.possessed_by, Some(1));
}

#[test]
fn test_teammates_nearby_opponent_far_keeps_possession() {
    let field = create_test_field();

    // Ball at center
    let ball_pos = Point3D::from_meters(50.0, 30.0, 0.0);

    // Two teammates near ball
    let (player1_def, player1_state) =
        create_test_player(Team::A, 1, 70, Point3D::from_meters(50.5, 30.0, 0.0));

    let (player2_def, player2_state) =
        create_test_player(Team::A, 2, 60, Point3D::from_meters(49.5, 30.0, 0.0));

    // Opponent far away
    let (player3_def, player3_state) = create_test_player(
        Team::B,
        7,
        90,
        Point3D::from_meters(60.0, 30.0, 0.0), // 10m away
    );

    let config = GameConfig {
        field,
        players: vec![player1_def, player2_def, player3_def],
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: crate::game::ScriptingConfig::empty(),
    };

    let mut game = make_play_game(config);
    game.state.ball_state.position = ball_pos;
    game.state.player_states = vec![player1_state, player2_state, player3_state];

    // Player 0 has possession
    game.state.ball_state.possessed_by = Some(0);
    game.state.ball_state.possession_cooldown_until = 0.0;

    let mut system = BallPossessionSystem::new();

    // Update after cooldown
    system.update(&mut game, 2.0);

    // Should keep possession (only teammates nearby)
    assert_eq!(game.state.ball_state.possessed_by, Some(0));
}

#[test]
fn test_ball_possession_system_exists() {
    let _system = BallPossessionSystem::new();
}

#[test]
fn test_skipped_during_setup_stage() {
    // In Setup the ball is fixed and possession is meaningless — system must be a no-op.
    let field = create_test_field();
    let ball_pos = Point3D::from_meters(50.0, 30.0, 0.0);
    let (player_def, mut player_state) =
        create_test_player(Team::A, 1, 80, Point3D::from_meters(50.5, 30.0, 0.0));
    player_state.decision = DecisionState::Idle;

    let config = GameConfig {
        field,
        players: vec![player_def],
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: crate::game::ScriptingConfig::empty(),
    };

    let mut game = GameBuilder::new(config, deterministic_rng())
        .with_stage(GameStage::Setup("start".to_string()))
        .build();
    game.state.ball_state.position = ball_pos;
    game.state.player_states = vec![player_state];

    let mut system = BallPossessionSystem::new();
    system.update(&mut game, 0.0);

    assert_eq!(
        game.state.ball_state.possessed_by, None,
        "possession must not be assigned in Setup"
    );
    assert_eq!(
        game.state.player_states[0].decision,
        DecisionState::Idle,
        "decision must stay idle in Setup"
    );
}

#[test]
fn test_last_possessing_team_tracks_during_pass() {
    let field = create_test_field();
    let ball_pos = Point3D::from_meters(50.0, 30.0, 0.0);

    // Team A player near ball
    let (player1_def, player1_state) =
        create_test_player(Team::A, 1, 70, Point3D::from_meters(50.5, 30.0, 0.0));

    // Team B player far away
    let (player2_def, player2_state) =
        create_test_player(Team::B, 2, 60, Point3D::from_meters(60.0, 30.0, 0.0));

    let config = GameConfig {
        field,
        players: vec![player1_def, player2_def],
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: crate::game::ScriptingConfig::empty(),
    };

    let mut game = make_play_game(config);
    game.state.ball_state.position = ball_pos;
    game.state.player_states = vec![player1_state, player2_state];

    // Initial state: ball is neutral, no owner
    game.state.ball_state.possessed_by = None;
    game.state.ball_state.possession_cooldown_until = 0.0;
    assert_eq!(game.state.ball_state.last_possessing_team, None);

    let mut system = BallPossessionSystem::new();

    // Player 0 (Team A) gains possession (nearby, ball is free)
    system.update(&mut game, 0.0);

    // Team A should be recorded
    assert_eq!(game.state.ball_state.possessed_by, Some(0));
    assert_eq!(game.state.ball_state.last_possessing_team, Some(Team::A));

    // Simulate pass: ball is free (possessed_by = None)
    game.state.ball_state.possessed_by = None;

    // last_possessing_team should still be Team A during the pass
    assert_eq!(game.state.ball_state.last_possessing_team, Some(Team::A));
}

#[test]
fn test_last_possessing_team_changes_on_interception() {
    let field = create_test_field();
    let ball_pos = Point3D::from_meters(50.0, 30.0, 0.0);

    // Team A player
    let (player1_def, mut player1_state) =
        create_test_player(Team::A, 1, 70, Point3D::from_meters(50.5, 30.0, 0.0));

    // Team B player nearby to intercept
    let (player2_def, player2_state) =
        create_test_player(Team::B, 2, 80, Point3D::from_meters(50.3, 30.0, 0.0));

    let config = GameConfig {
        field,
        players: vec![player1_def, player2_def],
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: crate::game::ScriptingConfig::empty(),
    };

    let mut game = make_play_game(config);
    game.state.ball_state.position = ball_pos;

    // Team A has the ball
    player1_state.decision = DecisionState::Idle;
    game.state.player_states = vec![player1_state, player2_state];
    game.state.ball_state.possessed_by = Some(0);
    game.state.ball_state.possession_cooldown_until = 0.0;
    game.state.ball_state.last_possessing_team = Some(Team::A);

    let mut system = BallPossessionSystem::new();

    // Update after cooldown - Team B can intercept
    system.update(&mut game, 2.0);

    // Team B should now have possession
    assert_eq!(game.state.ball_state.possessed_by, Some(1));
    assert_eq!(game.state.ball_state.last_possessing_team, Some(Team::B));
}

fn possession_game(ball_pos: Point3D, player_pos: Point3D) -> Game {
    let (player_def, player_state) = create_test_player(Team::A, 1, 50, player_pos);
    let config = GameConfig {
        field: create_test_field(),
        players: vec![player_def],
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: crate::game::ScriptingConfig::empty(),
    };

    let mut game = make_play_game(config);
    game.state.ball_state.position = ball_pos;
    game.state.player_states = vec![player_state];
    game.state.ball_state.possessed_by = None;
    game
}

fn decision_states() -> Vec<DecisionState> {
    vec![
        DecisionState::Idle,
        DecisionState::Requested,
        DecisionState::Pending(Decision::Stop),
        DecisionState::Active(Decision::Run(DecisionTarget::Point(Point3D::from_meters(
            10.0, 0.0, 10.0,
        )))),
    ]
}

fn possession_game_with_decision(stage: GameStage, decision: DecisionState) -> Game {
    let (player_def, mut player_state) =
        create_test_player(Team::A, 1, 50, Point3D::from_meters(50.5, 30.0, 0.0));
    player_state.decision = decision;

    let config = GameConfig {
        field: create_test_field(),
        players: vec![player_def],
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: crate::game::ScriptingConfig::empty(),
    };

    let mut game = GameBuilder::new(config, deterministic_rng())
        .with_stage(stage)
        .build();
    game.state.ball_state.position = Point3D::from_meters(50.0, 30.0, 0.0);
    game.state.player_states = vec![player_state];
    game.state.ball_state.possessed_by = None;
    game
}

#[test]
fn possession_change_requests_decision_from_every_initial_state() {
    for initial in decision_states() {
        let mut game = possession_game_with_decision(GameStage::Play, initial.clone());
        let mut system = BallPossessionSystem::new();

        system.update(&mut game, 0.0);

        assert_eq!(game.state.ball_state.possessed_by, Some(0));
        assert_eq!(
            game.state.player_states[0].decision,
            DecisionState::Requested,
            "possession change must request a decision from {initial:?}"
        );
    }
}

#[test]
fn unchanged_possession_leaves_every_initial_state_untouched() {
    for initial in decision_states() {
        let mut game = possession_game_with_decision(GameStage::Play, initial.clone());
        let mut system = BallPossessionSystem::new();

        system.update(&mut game, 0.0);
        game.state.player_states[0].decision = initial.clone();

        system.update(&mut game, 2.0);

        assert_eq!(game.state.ball_state.possessed_by, Some(0));
        assert_eq!(
            game.state.player_states[0].decision, initial,
            "no possession change must leave {initial:?} untouched"
        );
    }
}

#[test]
fn setup_stage_leaves_every_initial_state_untouched() {
    for initial in decision_states() {
        let mut game =
            possession_game_with_decision(GameStage::Setup("start".to_string()), initial.clone());
        let mut system = BallPossessionSystem::new();

        system.update(&mut game, 0.0);

        assert_eq!(game.state.ball_state.possessed_by, None);
        assert_eq!(
            game.state.player_states[0].decision, initial,
            "Setup must leave {initial:?} untouched"
        );
    }
}

#[test]
fn restart_stage_leaves_every_initial_state_untouched() {
    for initial in decision_states() {
        let mut game = possession_game_with_decision(
            GameStage::Restart("corner".to_string()),
            initial.clone(),
        );
        let mut system = BallPossessionSystem::new();

        system.update(&mut game, 0.0);

        assert_eq!(game.state.ball_state.possessed_by, None);
        assert_eq!(
            game.state.player_states[0].decision, initial,
            "Restart must leave {initial:?} untouched"
        );
    }
}

#[test]
fn test_records_possession_change() {
    let mut game = possession_game(
        Point3D::from_meters(50.0, 30.0, 0.0),
        Point3D::from_meters(50.5, 30.0, 0.0),
    );
    let collection = attach_journal(&mut game);

    let mut system = BallPossessionSystem::new();
    system.update(&mut game, 2.0);

    let entries = collection.borrow().to_vec();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].timestamp, 2.0);
    assert_eq!(
        entries[0].event,
        JournalEvent::PossessionChange {
            possessed_by: Some(0),
            possessed_by_team: Some(Team::A),
            possessed_by_number: Some(1),
            last_possessing_team: Some(Team::A),
        }
    );
}

#[test]
fn test_no_record_when_possession_does_not_change() {
    let mut game = possession_game(
        Point3D::from_meters(50.0, 30.0, 0.0),
        Point3D::from_meters(50.5, 30.0, 0.0),
    );
    let collection = attach_journal(&mut game);

    let mut system = BallPossessionSystem::new();
    system.update(&mut game, 2.0);
    system.update(&mut game, 3.0);

    assert_eq!(collection.borrow().len(), 1);
}
