use super::*;
use crate::field::Field;
use crate::game::{
    BallDef, DecisionState, GameBuilder, GameConfig, GameStage, PlayerDef, RefereeDef,
    TACTICAL_POSITION_BASIC,
};
use crate::journal::JournalEvent;
use crate::region::{GridCell, Region};
use crate::team::Team;
use crate::test_utils::{attach_journal, deterministic_rng, SequenceRngManager};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use uom::si::length::meter;

fn create_test_config() -> GameConfig {
    let field = Field::from_meters(100.0, 60.0, 26, 44);

    let start_region = GridCell::new(1, 1).unwrap();

    GameConfig {
        field,
        players: vec![PlayerDef::new(
            Team::A,
            1,
            "Test Player".to_string(),
            "function make_decision() return {} end".to_string(),
            HashMap::from([(TACTICAL_POSITION_BASIC.to_string(), start_region)]),
        )],
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: crate::game::ScriptingConfig::empty(),
    }
}

fn create_test_game() -> Game {
    GameBuilder::new(create_test_config(), deterministic_rng())
        .with_stage(GameStage::Play)
        .build()
}

/// Game whose RNG draws raw values from `sequence` (repeated cyclically).
fn create_test_game_with_rng(sequence: Vec<f32>) -> Game {
    GameBuilder::new(
        create_test_config(),
        Box::new(SequenceRngManager::new(sequence)),
    )
    .with_stage(GameStage::Play)
    .build()
}

#[test]
fn test_idle_player_does_not_invoke_script() {
    let mut game = create_test_game();
    let mut system = DecisionSystem::new().with_decision_maker(Box::new(ErrorDecisionMaker));

    game.state.player_states[0].decision = DecisionState::Idle;
    game.state.player_states[0].last_decision_time = 0.0;

    system.update(&mut game, 1.0);

    assert_eq!(game.state.player_states[0].decision, DecisionState::Idle);
    assert_eq!(game.state.player_states[0].last_decision_time, 0.0);
    assert!(
        game.state.player_states[0].last_error.is_none(),
        "script must not be called for Idle"
    );
}

#[test]
fn test_requested_player_gets_pending_decision() {
    let mut game = create_test_game();
    let mut system = DecisionSystem::new();

    game.state.player_states[0].decision = DecisionState::Requested;

    system.update(&mut game, 1.0);

    assert!(matches!(
        game.state.player_states[0].decision,
        DecisionState::Pending(_)
    ));
    assert_eq!(game.state.player_states[0].last_decision_time, 1.0);
}

#[test]
fn test_decision_system_creates_run_decision() {
    let mut game = create_test_game();
    let mut system = DecisionSystem::new();

    game.state.player_states[0].decision = DecisionState::Requested;

    system.update(&mut game, 1.0);

    match game.state.player_states[0].current_decision() {
        Some(Decision::Run(DecisionTarget::Region(region))) => {
            let grid_dims = game.config().field.grid_dimensions();
            assert_eq!(
                region.top_left, region.bottom_right,
                "expected a single-cell region"
            );
            assert!(region.top_left.col >= 1 && region.top_left.col <= grid_dims.columns);
            assert!(region.top_left.row >= 1 && region.top_left.row <= grid_dims.rows);
        }
        other => panic!("Expected Run decision with single-cell Region target, got {other:?}"),
    }
}

#[test]
fn test_decision_system_preserves_active_decision() {
    let mut game = create_test_game();
    let mut system = DecisionSystem::new().with_decision_maker(Box::new(ErrorDecisionMaker));

    let decision = Decision::Run(DecisionTarget::Point(
        crate::field::zones::Point3D::from_meters(90.0, 0.0, 50.0),
    ));
    game.state.player_states[0].decision = DecisionState::Active(decision.clone());

    system.update(&mut game, 2.0);

    assert_eq!(
        game.state.player_states[0].decision,
        DecisionState::Active(decision)
    );
    assert!(
        game.state.player_states[0].last_error.is_none(),
        "Active decision must not invoke the script"
    );
}

#[test]
fn test_placeholder_decision_maker() {
    let game = create_test_game();
    let mut maker = PlaceholderDecisionMaker::new();

    let (decision, reason) = maker.make_decision(&game, 0).expect("Should not error");

    match decision {
        Decision::Run(DecisionTarget::Region(region)) => {
            let grid_dims = game.config().field.grid_dimensions();
            assert_eq!(
                region.top_left, region.bottom_right,
                "expected a single-cell region"
            );
            assert!(region.top_left.col >= 1 && region.top_left.col <= grid_dims.columns);
            assert!(region.top_left.row >= 1 && region.top_left.row <= grid_dims.rows);
        }
        _ => panic!("Expected Run decision with single-cell Region target"),
    }
    assert_eq!(reason, None); // Placeholder doesn't provide reasons
}

#[test]
fn test_placeholder_decision_maker_maps_raw_value_to_cell() {
    // Grid is 26 columns × 44 rows; raw values map uniformly onto 1..=26 and 1..=44.
    let cases = [
        (vec![0.0_f32, 0.0_f32], (1, 1)),
        (vec![0.5, 0.5], (14, 23)),
        (vec![0.999, 0.999], (26, 44)),
    ];

    for (sequence, (expected_col, expected_row)) in cases {
        let game = create_test_game_with_rng(sequence.clone());
        let mut maker = PlaceholderDecisionMaker::new();

        let (decision, _) = maker.make_decision(&game, 0).expect("Should not error");

        match decision {
            Decision::Run(DecisionTarget::Region(region)) => assert_eq!(
                (region.top_left.col, region.top_left.row),
                (expected_col, expected_row),
                "wrong cell for raw values {:?}",
                sequence
            ),
            other => panic!("Expected Run decision with single-cell Region target, got {other:?}"),
        }
    }
}

// Test error handling
struct ErrorDecisionMaker;

impl DecisionMaker for ErrorDecisionMaker {
    fn make_decision(
        &mut self,
        _game: &Game,
        _player_index: usize,
    ) -> Result<(Decision, Option<String>), DecisionError> {
        Err(DecisionError::ScriptError("Test error".to_string()))
    }
}

#[test]
fn test_decision_system_handles_error_with_default_handler() {
    let mut game = create_test_game();
    let mut system = DecisionSystem::new().with_decision_maker(Box::new(ErrorDecisionMaker));

    game.state.player_states[0].decision = DecisionState::Requested;

    system.update(&mut game, 1.0);

    // Default handler returns None - no decision, back to Idle (rate-limited, no immediate retry)
    assert_eq!(game.state.player_states[0].decision, DecisionState::Idle);
    assert!(game.state.player_states[0].current_decision().is_none());
    assert_eq!(game.state.player_states[0].last_decision_time, 1.0);
}

#[test]
fn test_decision_system_with_custom_error_handler() {
    let mut game = create_test_game();

    // Custom handler that returns a specific single-cell region on error
    let mut system = DecisionSystem::new()
        .with_decision_maker(Box::new(ErrorDecisionMaker))
        .with_error_handler(|_error, _idx| {
            let cell = GridCell::new(13, 22).unwrap();
            Some(Decision::Run(DecisionTarget::Region(Region::new(
                cell, cell,
            ))))
        });

    game.state.player_states[0].decision = DecisionState::Requested;

    system.update(&mut game, 1.0);

    match game.state.player_states[0].current_decision() {
        Some(Decision::Run(DecisionTarget::Region(region))) => {
            assert_eq!(region.top_left, GridCell::new(13, 22).unwrap());
        }
        other => panic!("Expected custom Run decision, got {other:?}"),
    }
    assert!(matches!(
        game.state.player_states[0].decision,
        DecisionState::Pending(_)
    ));
}

#[test]
fn test_decision_system_updates_timestamp_on_error() {
    let mut game = create_test_game();
    let mut system = DecisionSystem::new().with_decision_maker(Box::new(ErrorDecisionMaker));

    game.state.player_states[0].decision = DecisionState::Requested;
    game.state.player_states[0].last_decision_time = 5.0;

    system.update(&mut game, 10.0);

    // timestamp SHOULD be updated even when handler returns None (rate-limited approach)
    assert_eq!(game.state.player_states[0].last_decision_time, 10.0);
    assert_eq!(game.state.player_states[0].decision, DecisionState::Idle);
    assert!(game.state.player_states[0].current_decision().is_none());
}

#[test]
fn test_decision_system_rate_limits_errors() {
    use std::sync::{Arc, Mutex};

    struct FlakeyDecisionMaker {
        attempts: Arc<Mutex<usize>>,
    }

    impl DecisionMaker for FlakeyDecisionMaker {
        fn make_decision(
            &mut self,
            _game: &Game,
            _player_index: usize,
        ) -> Result<(Decision, Option<String>), DecisionError> {
            *self.attempts.lock().unwrap() += 1;
            Err(DecisionError::ScriptError("flakey".to_string()))
        }
    }

    let attempts = Arc::new(Mutex::new(0));
    let mut game = create_test_game();
    let mut system = DecisionSystem::new().with_decision_maker(Box::new(FlakeyDecisionMaker {
        attempts: Arc::clone(&attempts),
    }));

    game.state.player_states[0].decision = DecisionState::Requested;

    // First update: error, should be rate-limited (no immediate retry)
    system.update(&mut game, 1.0);
    assert_eq!(game.state.player_states[0].decision, DecisionState::Idle);
    assert!(game.state.player_states[0].current_decision().is_none());
    assert_eq!(*attempts.lock().unwrap(), 1);

    // Second update: nothing happens (state is Idle)
    system.update(&mut game, 2.0);
    assert_eq!(game.state.player_states[0].decision, DecisionState::Idle);
    assert_eq!(*attempts.lock().unwrap(), 1); // No second call!

    // Player must be marked as Requested by PlayerReactionSystem to try again.
}

#[test]
fn test_decision_error_timeout_variant() {
    struct TimeoutDecisionMaker;

    impl DecisionMaker for TimeoutDecisionMaker {
        fn make_decision(
            &mut self,
            _game: &Game,
            _player_index: usize,
        ) -> Result<(Decision, Option<String>), DecisionError> {
            Err(DecisionError::Timeout("timed out".to_string()))
        }
    }

    let mut game = create_test_game();
    let mut system = DecisionSystem::new().with_decision_maker(Box::new(TimeoutDecisionMaker));

    game.state.player_states[0].decision = DecisionState::Requested;

    system.update(&mut game, 1.0);

    // Should handle Timeout error with rate-limiting
    assert!(game.state.player_states[0].current_decision().is_none());
    assert_eq!(game.state.player_states[0].decision, DecisionState::Idle);
    assert_eq!(game.state.player_states[0].last_decision_time, 1.0);
}

#[test]
fn test_decision_error_runtime_variant() {
    struct RuntimeErrorDecisionMaker;

    impl DecisionMaker for RuntimeErrorDecisionMaker {
        fn make_decision(
            &mut self,
            _game: &Game,
            _player_index: usize,
        ) -> Result<(Decision, Option<String>), DecisionError> {
            Err(DecisionError::RuntimeError("boom".to_string()))
        }
    }

    let mut game = create_test_game();
    let mut system = DecisionSystem::new().with_decision_maker(Box::new(RuntimeErrorDecisionMaker));

    game.state.player_states[0].decision = DecisionState::Requested;

    system.update(&mut game, 1.0);

    // Should handle RuntimeError with rate-limiting
    assert!(game.state.player_states[0].current_decision().is_none());
    assert_eq!(game.state.player_states[0].decision, DecisionState::Idle);
    assert_eq!(game.state.player_states[0].last_decision_time, 1.0);
}

#[test]
fn test_error_handler_receives_correct_player_index() {
    fn indexed_handler(_error: &DecisionError, idx: usize) -> Option<Decision> {
        let cell = GridCell::new(1, idx as u32 + 1).unwrap();
        Some(Decision::Run(DecisionTarget::Region(Region::new(
            cell, cell,
        ))))
    }

    let mut game = create_test_game();
    let mut system = DecisionSystem::new()
        .with_decision_maker(Box::new(ErrorDecisionMaker))
        .with_error_handler(indexed_handler);

    game.state.player_states[0].decision = DecisionState::Requested;

    system.update(&mut game, 1.0);

    // Check that handler was called with player_index=0
    match game.state.player_states[0].current_decision() {
        Some(Decision::Run(DecisionTarget::Region(region))) => {
            assert_eq!(region.top_left.row, 1); // idx=0 → row=1
        }
        other => panic!("Expected indexed Run decision, got {other:?}"),
    }
}

#[test]
fn test_custom_handler_returning_none_explicitly() {
    let mut game = create_test_game();

    // Custom handler that explicitly returns None (same as default)
    let mut system = DecisionSystem::new()
        .with_decision_maker(Box::new(ErrorDecisionMaker))
        .with_error_handler(|_error, _idx| None);

    game.state.player_states[0].decision = DecisionState::Requested;
    game.state.player_states[0].last_decision_time = 3.0;

    system.update(&mut game, 5.0);

    // Should behave like default handler with rate-limiting
    assert!(game.state.player_states[0].current_decision().is_none());
    assert_eq!(game.state.player_states[0].decision, DecisionState::Idle);
    assert_eq!(game.state.player_states[0].last_decision_time, 5.0); // Updated
}

#[test]
fn test_error_message_saved_to_player_state() {
    let mut game = create_test_game();
    let mut system = DecisionSystem::new().with_decision_maker(Box::new(ErrorDecisionMaker));

    game.state.player_states[0].decision = DecisionState::Requested;

    system.update(&mut game, 1.0);

    // Error message should be saved
    assert!(game.state.player_states[0].last_error.is_some());
    let error_msg = game.state.player_states[0].last_error.as_ref().unwrap();
    assert!(error_msg.contains("Test error"));
}

#[test]
fn test_error_cleared_on_successful_decision() {
    let mut game = create_test_game();

    // First: cause an error
    let mut system = DecisionSystem::new().with_decision_maker(Box::new(ErrorDecisionMaker));

    game.state.player_states[0].decision = DecisionState::Requested;
    system.update(&mut game, 1.0);

    assert!(game.state.player_states[0].last_error.is_some());

    // Now: switch to working decision maker
    let mut system = DecisionSystem::new();
    game.state.player_states[0].decision = DecisionState::Requested;

    system.update(&mut game, 2.0);

    // Error should be cleared
    assert!(game.state.player_states[0].last_error.is_none());
    assert!(game.state.player_states[0].current_decision().is_some());
}

// ── Setup stage: arrival check ───────────────────────────────────────────────

fn make_setup_game_with_player_at(x: f32, z: f32) -> Game {
    make_setup_game_with_team_and_player_at(Team::A, x, z)
}

fn make_setup_game_with_team_and_player_at(team: Team, x: f32, z: f32) -> Game {
    let field = Field::from_meters(100.0, 60.0, 26, 44);
    let start_region = GridCell::new(1, 1).unwrap();

    let config = GameConfig {
        field,
        players: vec![PlayerDef::new(
            team,
            1,
            "Test Player".to_string(),
            "function make_decision() return {} end".to_string(),
            HashMap::from([(TACTICAL_POSITION_BASIC.to_string(), start_region)]),
        )],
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
    game.state.player_states[0].position = crate::field::zones::Point3D::from_meters(x, 0.0, z);
    game
}

#[test]
fn test_setup_arrival_check_stops_player_when_close_to_target() {
    // Player is within 0.5m of the Run target → DecisionSystem must override with Stop
    let target_x = 30.0_f32;
    let target_z = 20.0_f32;
    let mut game = make_setup_game_with_player_at(target_x + 0.3, target_z + 0.3);
    let mut system = DecisionSystem::new();

    // Give the player a Run decision pointing to (target_x, target_z)
    let target = crate::field::zones::Point3D::from_meters(target_x, 0.0, target_z);
    game.state.player_states[0].decision =
        DecisionState::Pending(Decision::Run(DecisionTarget::Point(target)));
    game.state.player_states[0].decision_reason = Some("set piece".to_string());

    system.update(&mut game, 1.0);

    assert_eq!(
        game.state.player_states[0].decision,
        DecisionState::Pending(Decision::Stop),
        "Expected Pending(Stop) when player is within arrival threshold"
    );
    assert_eq!(
        game.state.player_states[0].decision_reason.as_deref(),
        Some("set piece"),
        "arrival must preserve the decision reason"
    );
}

#[test]
fn test_setup_arrival_check_does_not_stop_player_when_far() {
    // Player is more than 0.5m away → decision must remain Run
    let target_x = 30.0_f32;
    let target_z = 20.0_f32;
    let mut game = make_setup_game_with_player_at(target_x + 5.0, target_z);
    let mut system = DecisionSystem::new();

    let target = crate::field::zones::Point3D::from_meters(target_x, 0.0, target_z);
    let decision = Decision::Run(DecisionTarget::Point(target));
    game.state.player_states[0].decision = DecisionState::Active(decision.clone());

    system.update(&mut game, 1.0);

    assert_eq!(
        game.state.player_states[0].decision,
        DecisionState::Active(decision),
        "Expected Run to be preserved when player is far from target"
    );
}

#[test]
fn test_setup_arrival_check_skipped_when_idle() {
    // Player is Idle → arrival check must not panic or assign Stop
    let mut game = make_setup_game_with_player_at(50.0, 30.0);
    let mut system = DecisionSystem::new();

    game.state.player_states[0].decision = DecisionState::Idle;

    system.update(&mut game, 1.0);

    assert_eq!(game.state.player_states[0].decision, DecisionState::Idle);
}

#[test]
fn test_setup_arrival_check_skipped_when_decision_is_stop() {
    // Player already has Stop (already arrived) → no change
    let mut game = make_setup_game_with_player_at(30.0, 20.0);
    let mut system = DecisionSystem::new();

    game.state.player_states[0].decision = DecisionState::Active(Decision::Stop);

    system.update(&mut game, 1.0);

    assert_eq!(
        game.state.player_states[0].decision,
        DecisionState::Active(Decision::Stop)
    );
}

#[test]
fn test_play_stage_arrival_check_fires_and_stops_player() {
    // In Play stage the arrival check MUST override a Run decision with Stop
    // when the player reaches their target. This prevents overshooting caused
    // by the reaction-rate gap between script calls.
    let field = Field::from_meters(100.0, 60.0, 26, 44);
    let start_region = GridCell::new(1, 1).unwrap();
    let config = GameConfig {
        field,
        players: vec![PlayerDef::new(
            Team::A,
            1,
            "Test Player".to_string(),
            "function make_decision() return {} end".to_string(),
            HashMap::from([(TACTICAL_POSITION_BASIC.to_string(), start_region)]),
        )],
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
    let target = crate::field::zones::Point3D::from_meters(30.0, 0.0, 20.0);
    // Put player right on top of the target
    game.state.player_states[0].position =
        crate::field::zones::Point3D::from_meters(30.0, 0.0, 20.0);
    game.state.player_states[0].decision =
        DecisionState::Active(Decision::Run(DecisionTarget::Point(target)));

    let mut system = DecisionSystem::new();
    system.update(&mut game, 1.0);

    // Arrival check must have replaced Run with Pending(Stop)
    assert_eq!(
        game.state.player_states[0].decision,
        DecisionState::Pending(Decision::Stop),
        "Arrival check must fire in Play stage and replace Run with Stop"
    );
}

#[test]
fn test_setup_arrival_check_does_not_call_script() {
    // When arrival check fires, the script must not be called.
    // We verify this by using an ErrorDecisionMaker: if the script were called it would
    // wipe the decision; since it must not be called, Stop must remain and no error recorded.
    let target_x = 30.0_f32;
    let target_z = 20.0_f32;
    let mut game = make_setup_game_with_player_at(target_x + 0.1, target_z);

    let target = crate::field::zones::Point3D::from_meters(target_x, 0.0, target_z);
    game.state.player_states[0].decision =
        DecisionState::Pending(Decision::Run(DecisionTarget::Point(target)));

    let mut system = DecisionSystem::new().with_decision_maker(Box::new(ErrorDecisionMaker));

    system.update(&mut game, 1.0);

    // Arrival check fired → Stop; ErrorDecisionMaker was NOT called
    assert_eq!(
        game.state.player_states[0].decision,
        DecisionState::Pending(Decision::Stop),
    );
    // No error must have been recorded
    assert!(game.state.player_states[0].last_error.is_none());
}

#[test]
fn test_setup_idle_players_never_invoke_script() {
    // In Setup the manager assigns decisions; an Idle player must never be polled.
    let mut game = make_setup_game_with_player_at(30.0, 20.0);
    game.state.player_states[0].decision = DecisionState::Idle;

    let mut system = DecisionSystem::new().with_decision_maker(Box::new(ErrorDecisionMaker));
    system.update(&mut game, 1.0);

    assert_eq!(game.state.player_states[0].decision, DecisionState::Idle);
    assert!(
        game.state.player_states[0].last_error.is_none(),
        "script must not have been called"
    );
}

#[test]
fn test_decision_system_records_assigned_decision() {
    let mut game = create_test_game();
    let collection = attach_journal(&mut game);

    game.state.player_states[0].decision = DecisionState::Requested;
    let mut system = DecisionSystem::new();
    system.update(&mut game, 1.0);

    let entries = collection.borrow().to_vec();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].timestamp, 1.0);
    match &entries[0].event {
        JournalEvent::DecisionAssigned {
            player_index,
            team,
            number,
            decision,
            reason,
        } => {
            assert_eq!(*player_index, 0);
            assert_eq!(*team, Team::A);
            assert_eq!(*number, 1);
            assert_eq!(
                Some(decision),
                game.state.player_states[0].current_decision()
            );
            assert_eq!(*reason, None);
        }
        other => panic!("expected DecisionAssigned, got {other:?}"),
    }
}

#[test]
fn test_decision_system_records_arrival_stop() {
    let target = crate::field::zones::Point3D::from_meters(30.0, 0.0, 20.0);
    let mut game = make_setup_game_with_player_at(30.0, 20.0);
    let collection = attach_journal(&mut game);

    game.state.player_states[0].decision =
        DecisionState::Pending(Decision::Run(DecisionTarget::Point(target)));

    let mut system = DecisionSystem::new();
    system.update(&mut game, 1.0);

    let entries = collection.borrow().to_vec();
    assert_eq!(
        entries[0].event,
        JournalEvent::DecisionAssigned {
            player_index: 0,
            team: Team::A,
            number: 1,
            decision: Decision::Stop,
            reason: None,
        }
    );
}

#[test]
fn test_decision_system_records_error_handler_fallback() {
    let mut game = create_test_game();
    let collection = attach_journal(&mut game);

    let mut system = DecisionSystem::new()
        .with_decision_maker(Box::new(ErrorDecisionMaker))
        .with_error_handler(|_error, _idx| Some(Decision::Stop));

    game.state.player_states[0].decision = DecisionState::Requested;
    system.update(&mut game, 1.0);

    let entries = collection.borrow().to_vec();
    assert_eq!(entries.len(), 1);
    assert_eq!(
        entries[0].event,
        JournalEvent::DecisionAssigned {
            player_index: 0,
            team: Team::A,
            number: 1,
            decision: Decision::Stop,
            reason: None,
        }
    );
}

#[test]
fn test_decision_system_records_nothing_when_error_has_no_fallback() {
    let mut game = create_test_game();
    let collection = attach_journal(&mut game);

    let mut system = DecisionSystem::new().with_decision_maker(Box::new(ErrorDecisionMaker));
    game.state.player_states[0].decision = DecisionState::Requested;
    system.update(&mut game, 1.0);

    assert!(collection.borrow().is_empty());
}

#[test]
fn test_non_arrived_assigned_decisions_are_untouched() {
    let target = crate::field::zones::Point3D::from_meters(30.0, 0.0, 20.0);
    let decisions = [
        Decision::Run(DecisionTarget::Point(target)),
        Decision::Stop,
        Decision::Kick {
            target,
            speed: 17.0,
        },
    ];

    for decision in decisions {
        for initial in [
            DecisionState::Pending(decision.clone()),
            DecisionState::Active(decision.clone()),
        ] {
            let mut game = make_setup_game_with_player_at(35.0, 20.0);
            game.state.player_states[0].decision = initial.clone();

            let mut system =
                DecisionSystem::new().with_decision_maker(Box::new(ErrorDecisionMaker));
            system.update(&mut game, 1.0);

            assert_eq!(
                game.state.player_states[0].decision, initial,
                "{initial:?} must be untouched when the target is not reached"
            );
            assert!(
                game.state.player_states[0].last_error.is_none(),
                "script must not be called for {initial:?}"
            );
        }
    }
}

// ── Setup stage: script invocation on Requested ─────────────────────────────

struct CountingDecisionMaker {
    calls: Arc<Mutex<usize>>,
    decision: Decision,
}

impl DecisionMaker for CountingDecisionMaker {
    fn make_decision(
        &mut self,
        _game: &Game,
        _player_index: usize,
    ) -> Result<(Decision, Option<String>), DecisionError> {
        *self.calls.lock().unwrap() += 1;
        Ok((self.decision.clone(), Some("setup-decision".to_string())))
    }
}

#[test]
fn test_setup_requested_player_invokes_decision_maker_and_transitions_to_pending() {
    let calls = Arc::new(Mutex::new(0));
    let decision = Decision::Run(DecisionTarget::Point(
        crate::field::zones::Point3D::from_meters(10.0, 0.0, 20.0),
    ));
    let mut game = make_setup_game_with_player_at(50.0, 30.0);
    let mut system = DecisionSystem::new().with_decision_maker(Box::new(CountingDecisionMaker {
        calls: Arc::clone(&calls),
        decision: decision.clone(),
    }));

    game.state.player_states[0].decision = DecisionState::Requested;

    system.update(&mut game, 1.0);

    assert_eq!(
        *calls.lock().unwrap(),
        1,
        "DecisionMaker must be invoked once"
    );
    assert_eq!(
        game.state.player_states[0].decision,
        DecisionState::Pending(decision),
        "Team A output must pass through to Pending unchanged"
    );
    assert_eq!(
        game.state.player_states[0].decision_reason.as_deref(),
        Some("setup-decision")
    );
    assert_eq!(game.state.player_states[0].last_decision_time, 1.0);
    assert!(game.state.player_states[0].last_error.is_none());
}

#[test]
fn test_setup_team_b_output_flipped_to_display_orientation() {
    let calls = Arc::new(Mutex::new(0));
    let decision = Decision::Run(DecisionTarget::Point(
        crate::field::zones::Point3D::from_meters(10.0, 0.0, 20.0),
    ));
    let mut game = make_setup_game_with_team_and_player_at(Team::B, 50.0, 30.0);
    let mut system = DecisionSystem::new().with_decision_maker(Box::new(CountingDecisionMaker {
        calls: Arc::clone(&calls),
        decision,
    }));

    game.state.player_states[0].decision = DecisionState::Requested;

    system.update(&mut game, 1.0);

    assert_eq!(*calls.lock().unwrap(), 1);
    match &game.state.player_states[0].decision {
        DecisionState::Pending(Decision::Run(DecisionTarget::Point(p))) => {
            assert!((p.x.get::<meter>() - 90.0).abs() < 0.01);
            assert!((p.z.get::<meter>() - 40.0).abs() < 0.01);
        }
        other => panic!("expected flipped Pending(Run(Point)), got {other:?}"),
    }
}

#[test]
fn test_setup_does_not_reinvoke_decision_maker_while_pending_or_active() {
    let calls = Arc::new(Mutex::new(0));
    let mut game = make_setup_game_with_player_at(50.0, 30.0);
    let mut system = DecisionSystem::new().with_decision_maker(Box::new(CountingDecisionMaker {
        calls: Arc::clone(&calls),
        decision: Decision::Stop,
    }));

    game.state.player_states[0].decision = DecisionState::Requested;
    system.update(&mut game, 1.0);
    assert_eq!(*calls.lock().unwrap(), 1);

    system.update(&mut game, 2.0);
    assert_eq!(
        *calls.lock().unwrap(),
        1,
        "Pending(Stop) must not re-invoke"
    );

    game.state.player_states[0].decision = DecisionState::Active(Decision::Stop);
    system.update(&mut game, 3.0);
    assert_eq!(*calls.lock().unwrap(), 1, "Active(Stop) must not re-invoke");
}

// ── Setup stage: allowlist enforcement ──────────────────────────────────────

#[test]
fn test_setup_rejects_non_positioning_decision_with_stop_fallback() {
    let calls = Arc::new(Mutex::new(0));
    let kick = Decision::Kick {
        target: crate::field::zones::Point3D::from_meters(10.0, 0.0, 20.0),
        speed: 15.0,
    };
    let mut game = GameBuilder::new(create_test_config(), deterministic_rng())
        .with_stage(GameStage::Setup("throw in".to_string()))
        .build();
    let journal = attach_journal(&mut game);
    let mut system = DecisionSystem::new().with_decision_maker(Box::new(CountingDecisionMaker {
        calls: Arc::clone(&calls),
        decision: kick,
    }));

    game.state.player_states[0].decision = DecisionState::Requested;
    system.update(&mut game, 2.5);

    assert_eq!(*calls.lock().unwrap(), 1);
    let state = &game.state.player_states[0];
    assert!(
        state.last_error.is_some(),
        "disallowed decision in Setup must record last_error"
    );
    assert_eq!(state.decision, DecisionState::Pending(Decision::Stop));
    assert_eq!(state.decision_reason, None);
    assert_eq!(state.last_decision_time, 2.5);

    let events = journal.borrow();
    assert!(
        events.iter().any(|entry| matches!(
            &entry.event,
            JournalEvent::DecisionAssigned {
                player_index: 0,
                decision: Decision::Stop,
                reason: None,
                ..
            }
        )),
        "expected DecisionAssigned(Stop, reason: None), got {events:?}"
    );
}

#[test]
fn test_setup_allows_run_and_stop_without_error() {
    let allowed = [
        Decision::Run(DecisionTarget::Point(
            crate::field::zones::Point3D::from_meters(10.0, 0.0, 20.0),
        )),
        Decision::Stop,
    ];

    for decision in allowed {
        let calls = Arc::new(Mutex::new(0));
        let mut game = make_setup_game_with_player_at(50.0, 30.0);
        let mut system =
            DecisionSystem::new().with_decision_maker(Box::new(CountingDecisionMaker {
                calls: Arc::clone(&calls),
                decision: decision.clone(),
            }));

        game.state.player_states[0].decision = DecisionState::Requested;
        system.update(&mut game, 1.0);

        let state = &game.state.player_states[0];
        assert!(
            state.last_error.is_none(),
            "allowed decision {decision:?} in Setup must not set last_error"
        );
        assert_eq!(state.decision, DecisionState::Pending(decision));
        assert_eq!(state.decision_reason.as_deref(), Some("setup-decision"));
    }
}

#[test]
fn test_play_accepts_kick_decision_without_error() {
    let calls = Arc::new(Mutex::new(0));
    let kick = Decision::Kick {
        target: crate::field::zones::Point3D::from_meters(10.0, 0.0, 20.0),
        speed: 15.0,
    };
    let mut game = create_test_game();
    let mut system = DecisionSystem::new().with_decision_maker(Box::new(CountingDecisionMaker {
        calls: Arc::clone(&calls),
        decision: kick.clone(),
    }));

    game.state.player_states[0].decision = DecisionState::Requested;
    system.update(&mut game, 1.0);

    let state = &game.state.player_states[0];
    assert!(state.last_error.is_none());
    assert_eq!(state.decision, DecisionState::Pending(kick));
}

// ── Restart stage: taker-only dispatch and forced kick fallback ────────────

fn make_restart_game_with_teammates() -> Game {
    make_restart_game_with_taker_team(Team::A)
}

fn make_restart_game_with_taker_team(taker_team: Team) -> Game {
    let field = Field::from_meters(100.0, 60.0, 26, 44);
    let start_region = GridCell::new(1, 1).unwrap();
    let opponent_team = if taker_team == Team::A {
        Team::B
    } else {
        Team::A
    };

    let player = |team: Team, number: u32| {
        PlayerDef::new(
            team,
            number,
            format!("Player {number}"),
            "function make_decision() return {} end".to_string(),
            HashMap::from([(TACTICAL_POSITION_BASIC.to_string(), start_region)]),
        )
    };

    let config = GameConfig {
        field,
        players: vec![
            player(taker_team, 1),
            player(taker_team, 2),
            player(taker_team, 3),
            player(opponent_team, 1),
        ],
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: crate::game::ScriptingConfig::empty(),
    };

    let mut game = GameBuilder::new(config, deterministic_rng())
        .with_stage(GameStage::Restart("corner".to_string()))
        .build();

    // Taker at (50, 30); near teammate at (55, 30); far teammate at (70, 30); opponent at (0, 0).
    game.state.player_states[0].position =
        crate::field::zones::Point3D::from_meters(50.0, 0.0, 30.0);
    game.state.player_states[1].position =
        crate::field::zones::Point3D::from_meters(55.0, 0.0, 30.0);
    game.state.player_states[2].position =
        crate::field::zones::Point3D::from_meters(70.0, 0.0, 30.0);
    game.state.player_states[3].position = crate::field::zones::Point3D::from_meters(0.0, 0.0, 0.0);

    game.state.player_states[0].decision = DecisionState::Requested;
    game
}

#[test]
fn test_restart_invokes_decision_maker_only_for_requested_taker() {
    let calls = Arc::new(Mutex::new(0));
    let mut game = make_restart_game_with_teammates();
    let mut system = DecisionSystem::new().with_decision_maker(Box::new(CountingDecisionMaker {
        calls: Arc::clone(&calls),
        decision: Decision::Stop,
    }));

    system.update(&mut game, 1.0);

    assert_eq!(*calls.lock().unwrap(), 1, "only the taker may be invoked");
}

#[test]
fn test_restart_passes_through_kick_decision() {
    let kick = Decision::Kick {
        target: crate::field::zones::Point3D::from_meters(60.0, 0.0, 30.0),
        speed: 12.0,
    };
    let mut game = make_restart_game_with_teammates();
    let mut system = DecisionSystem::new().with_decision_maker(Box::new(CountingDecisionMaker {
        calls: Arc::new(Mutex::new(0)),
        decision: kick.clone(),
    }));

    system.update(&mut game, 1.0);

    let state = &game.state.player_states[0];
    assert!(state.last_error.is_none());
    assert_eq!(state.decision, DecisionState::Pending(kick));
    assert_eq!(state.decision_reason.as_deref(), Some("setup-decision"));
}

#[test]
fn test_restart_falls_back_to_nearest_teammate_on_non_kick() {
    let non_kicks = [
        Decision::Run(DecisionTarget::Point(
            crate::field::zones::Point3D::from_meters(80.0, 0.0, 30.0),
        )),
        Decision::Stop,
    ];

    for non_kick in non_kicks {
        let mut game = make_restart_game_with_teammates();
        let mut system =
            DecisionSystem::new().with_decision_maker(Box::new(CountingDecisionMaker {
                calls: Arc::new(Mutex::new(0)),
                decision: non_kick,
            }));

        system.update(&mut game, 1.0);

        let state = &game.state.player_states[0];
        assert!(
            state.last_error.is_some(),
            "non-Kick must record last_error"
        );
        match &state.decision {
            DecisionState::Pending(Decision::Kick { target, speed }) => {
                assert!((target.x.get::<meter>() - 55.0).abs() < 0.01);
                assert!((target.z.get::<meter>() - 30.0).abs() < 0.01);
                assert_eq!(*speed, 17.0);
            }
            other => panic!("expected Pending(Kick) toward nearest teammate, got {other:?}"),
        }
        assert_eq!(state.decision_reason, None);
    }
}

#[test]
fn test_restart_falls_back_to_nearest_teammate_on_error() {
    let mut game = make_restart_game_with_teammates();
    let mut system = DecisionSystem::new().with_decision_maker(Box::new(ErrorDecisionMaker));

    system.update(&mut game, 1.0);

    let state = &game.state.player_states[0];
    assert!(state.last_error.is_some());
    match &state.decision {
        DecisionState::Pending(Decision::Kick { target, speed }) => {
            assert!((target.x.get::<meter>() - 55.0).abs() < 0.01);
            assert!((target.z.get::<meter>() - 30.0).abs() < 0.01);
            assert_eq!(*speed, 17.0);
        }
        other => panic!("expected Pending(Kick) toward nearest teammate, got {other:?}"),
    }
}

#[test]
fn test_setup_rejects_shoot_with_stop_fallback() {
    let calls = Arc::new(Mutex::new(0));
    let mut game = GameBuilder::new(create_test_config(), deterministic_rng())
        .with_stage(GameStage::Setup("throw in".to_string()))
        .build();
    let journal = attach_journal(&mut game);
    let mut system = DecisionSystem::new().with_decision_maker(Box::new(CountingDecisionMaker {
        calls: Arc::clone(&calls),
        decision: Decision::Shoot,
    }));

    game.state.player_states[0].decision = DecisionState::Requested;
    system.update(&mut game, 2.5);

    assert_eq!(*calls.lock().unwrap(), 1);
    let state = &game.state.player_states[0];
    assert!(state.last_error.is_some());
    assert_eq!(state.decision, DecisionState::Pending(Decision::Stop));
    assert_eq!(state.decision_reason, None);
    assert_eq!(state.last_decision_time, 2.5);
    assert!(journal.borrow().iter().any(|entry| matches!(
        &entry.event,
        JournalEvent::DecisionAssigned {
            player_index: 0,
            decision: Decision::Stop,
            reason: None,
            ..
        }
    )));
}

#[test]
fn test_restart_passes_through_shoot_without_orientation_flip() {
    for team in [Team::A, Team::B] {
        let mut game = make_restart_game_with_taker_team(team);
        let journal = attach_journal(&mut game);
        let mut system =
            DecisionSystem::new().with_decision_maker(Box::new(CountingDecisionMaker {
                calls: Arc::new(Mutex::new(0)),
                decision: Decision::Shoot,
            }));

        system.update(&mut game, 1.0);

        let state = &game.state.player_states[0];
        assert!(state.last_error.is_none());
        assert_eq!(state.decision, DecisionState::Pending(Decision::Shoot));
        assert_eq!(state.decision_reason.as_deref(), Some("setup-decision"));
        assert!(journal.borrow().iter().any(|entry| matches!(
            &entry.event,
            JournalEvent::DecisionAssigned {
                player_index: 0,
                decision: Decision::Shoot,
                reason: Some(reason),
                ..
            } if reason == "setup-decision"
        )));
    }
}

#[test]
fn test_play_accepts_shoot_without_orientation_flip() {
    for team in [Team::A, Team::B] {
        let mut config = create_test_config();
        config.players[0].team = team;
        let mut game = GameBuilder::new(config, deterministic_rng())
            .with_stage(GameStage::Play)
            .build();
        let mut system =
            DecisionSystem::new().with_decision_maker(Box::new(CountingDecisionMaker {
                calls: Arc::new(Mutex::new(0)),
                decision: Decision::Shoot,
            }));

        game.state.player_states[0].decision = DecisionState::Requested;
        system.update(&mut game, 1.0);

        let state = &game.state.player_states[0];
        assert!(state.last_error.is_none());
        assert_eq!(state.decision, DecisionState::Pending(Decision::Shoot));
        assert_eq!(state.decision_reason.as_deref(), Some("setup-decision"));
    }
}
