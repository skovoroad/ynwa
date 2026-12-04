//! Tests for the journal, the record model and the `Game` journal API.

use crate::field::zones::{Point3D, Velocity3D};
use crate::field::Field;
use crate::game::{
    BallDef, Decision, DecisionTarget, Game, GameBuilder, GameConfig, GameStage, GameState,
    PlayerDef, RefereeDef, REGION_START_POSITION,
};
use crate::journal::{
    CollectJournalRecorder, JournalEntry, JournalEvent, JournalPlayerRef, JournalSink,
    NullJournalSink, TeeJournalSink,
};
use crate::region::GridCell;
use crate::team::Team;
use crate::test_utils::{attach_journal, deterministic_rng};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

fn test_config() -> GameConfig {
    let field = Field::from_meters(100.0, 60.0, 26, 44);
    let grid_dims = field.grid_dimensions();
    let start_region = grid_dims
        .create_region(GridCell::new(1, 1).unwrap(), GridCell::new(2, 2).unwrap())
        .unwrap();

    GameConfig {
        field,
        players: vec![PlayerDef::new(
            Team::A,
            1,
            "Test Player".to_string(),
            String::new(),
            HashMap::from([(REGION_START_POSITION.to_string(), start_region)]),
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

fn test_game() -> Game {
    GameBuilder::new(test_config(), deterministic_rng()).build()
}

fn shared_collection() -> (Rc<RefCell<Vec<JournalEntry>>>, CollectJournalRecorder) {
    let entries = Rc::new(RefCell::new(Vec::new()));
    let recorder = CollectJournalRecorder::new(Rc::clone(&entries));
    (entries, recorder)
}

fn decision_event(player_index: usize) -> JournalEvent {
    JournalEvent::DecisionAssigned {
        player_index,
        team: Team::A,
        number: 1,
        decision: Decision::Run(DecisionTarget::GridCell(GridCell::new(1, 1).unwrap())),
        reason: Some("test".to_string()),
    }
}

struct FinishTrackingSink {
    entries: Rc<RefCell<Vec<JournalEntry>>>,
    finished: Rc<RefCell<bool>>,
}

type SharedEntries = Rc<RefCell<Vec<JournalEntry>>>;
type SharedFlag = Rc<RefCell<bool>>;

impl FinishTrackingSink {
    fn new() -> (Self, SharedEntries, SharedFlag) {
        let entries = Rc::new(RefCell::new(Vec::new()));
        let finished = Rc::new(RefCell::new(false));
        (
            Self {
                entries: Rc::clone(&entries),
                finished: Rc::clone(&finished),
            },
            entries,
            finished,
        )
    }
}

impl JournalSink for FinishTrackingSink {
    fn push(&mut self, timestamp: f32, event: JournalEvent) {
        self.entries
            .borrow_mut()
            .push(JournalEntry { timestamp, event });
    }

    fn finish(self: Box<Self>, _final_state: &GameState) -> Result<(), String> {
        *self.finished.borrow_mut() = true;
        Ok(())
    }
}

#[test]
fn null_sink_ignores_events_and_finishes_ok() {
    let mut sink: Box<dyn JournalSink> = Box::new(NullJournalSink);

    sink.push(0.0, decision_event(0));

    assert!(sink.finish(test_game().state()).is_ok());
}

#[test]
fn collect_recorder_forwards_events_to_collection() {
    let (collection, mut recorder) = shared_collection();

    recorder.push(0.016, decision_event(0));
    recorder.push(0.032, JournalEvent::DecisionsReset);

    let entries = collection.borrow();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].timestamp, 0.016);
    assert_eq!(entries[0].event, decision_event(0));
    assert_eq!(entries[1].event, JournalEvent::DecisionsReset);
}

#[test]
fn tee_sink_forwards_events_to_both_sinks() {
    let (first, first_entries, _) = FinishTrackingSink::new();
    let (second, second_entries, _) = FinishTrackingSink::new();
    let mut sink: Box<dyn JournalSink> =
        Box::new(TeeJournalSink::new(Box::new(first), Box::new(second)));

    sink.push(0.016, decision_event(0));
    sink.push(0.032, JournalEvent::DecisionsReset);

    let expected = vec![
        JournalEntry {
            timestamp: 0.016,
            event: decision_event(0),
        },
        JournalEntry {
            timestamp: 0.032,
            event: JournalEvent::DecisionsReset,
        },
    ];
    assert_eq!(*first_entries.borrow(), expected);
    assert_eq!(*second_entries.borrow(), expected);
}

#[test]
fn tee_sink_finishes_both_sinks() {
    let (first, _, first_finished) = FinishTrackingSink::new();
    let (second, _, second_finished) = FinishTrackingSink::new();
    let sink: Box<dyn JournalSink> =
        Box::new(TeeJournalSink::new(Box::new(first), Box::new(second)));

    assert!(sink.finish(test_game().state()).is_ok());
    assert!(*first_finished.borrow());
    assert!(*second_finished.borrow());
}

#[test]
fn tee_sink_reports_first_error_but_still_finishes_second_sink() {
    let (second, _, second_finished) = FinishTrackingSink::new();
    let sink: Box<dyn JournalSink> =
        Box::new(TeeJournalSink::new(Box::new(FailingSink), Box::new(second)));

    assert_eq!(
        sink.finish(test_game().state()).unwrap_err(),
        "write failed"
    );
    assert!(*second_finished.borrow());
}

#[test]
fn game_records_into_attached_sink() {
    let mut game = test_game();
    let collection = attach_journal(&mut game);

    game.record(
        0.5,
        JournalEvent::StageChange {
            stage: GameStage::Play,
        },
    );
    game.step(0.5);
    game.finish_journal().unwrap();

    let entries = collection.borrow();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].timestamp, 0.5);
    assert_eq!(
        entries[0].event,
        JournalEvent::StageChange {
            stage: GameStage::Play
        }
    );
}

#[test]
fn finish_journal_detaches_sink() {
    let mut game = test_game();
    let collection = attach_journal(&mut game);

    game.finish_journal().unwrap();
    game.record(0.9, JournalEvent::DecisionsReset);
    game.step(0.9);

    assert!(collection.borrow().is_empty());
}

#[test]
fn default_game_recording_is_a_no_op() {
    let mut game = test_game();

    game.record(0.0, JournalEvent::DecisionsReset);
    game.step(0.0);

    assert!(game.finish_journal().is_ok());
}

#[test]
fn journal_entries_round_trip_through_json() {
    let events = [
        decision_event(2),
        JournalEvent::PossessionChange {
            possessed_by: Some(4),
            possessed_by_team: Some(Team::B),
            possessed_by_number: Some(4),
            last_possessing_team: Some(Team::B),
        },
        JournalEvent::PossessionChange {
            possessed_by: None,
            possessed_by_team: None,
            possessed_by_number: None,
            last_possessing_team: Some(Team::A),
        },
        JournalEvent::PossessionContest {
            previous_owner: Some(JournalPlayerRef {
                player_index: 4,
                team: Team::B,
                number: 4,
            }),
            candidates: vec![
                JournalPlayerRef {
                    player_index: 2,
                    team: Team::A,
                    number: 2,
                },
                JournalPlayerRef {
                    player_index: 4,
                    team: Team::B,
                    number: 4,
                },
            ],
            winner: JournalPlayerRef {
                player_index: 4,
                team: Team::B,
                number: 4,
            },
        },
        JournalEvent::PossessionContest {
            previous_owner: None,
            candidates: vec![
                JournalPlayerRef {
                    player_index: 2,
                    team: Team::A,
                    number: 2,
                },
                JournalPlayerRef {
                    player_index: 4,
                    team: Team::B,
                    number: 4,
                },
            ],
            winner: JournalPlayerRef {
                player_index: 2,
                team: Team::A,
                number: 2,
            },
        },
        JournalEvent::KickOutcome {
            player_index: 7,
            team: Team::B,
            number: 9,
            ball_velocity: Velocity3D::from_meters_per_second(1.5, 0.0, -2.5),
        },
        JournalEvent::StageChange {
            stage: GameStage::Setup("throw in".to_string()),
        },
        JournalEvent::RestartSet {
            restart_position: Some(Point3D::from_meters(1.0, 0.0, 2.0)),
            restart_team: Some(Team::A),
        },
        JournalEvent::DecisionsReset,
        JournalEvent::StatUpdate {
            team: Team::A,
            key: "score".to_string(),
            delta: 1.0,
        },
        JournalEvent::External {
            kind: "football_event".to_string(),
            data: serde_json::json!({"Goal": "A"}),
        },
    ];

    for event in events {
        let entry = JournalEntry {
            timestamp: 1.25,
            event,
        };
        let json = serde_json::to_string(&entry).unwrap();
        let restored: JournalEntry = serde_json::from_str(&json).unwrap();
        assert_eq!(restored, entry);
    }
}

struct FailingSink;

impl JournalSink for FailingSink {
    fn push(&mut self, _timestamp: f32, _event: JournalEvent) {}

    fn finish(self: Box<Self>, _final_state: &GameState) -> Result<(), String> {
        Err("write failed".to_string())
    }
}

#[test]
fn finish_journal_propagates_sink_error() {
    let mut game = test_game();
    game.set_journal_sink(Box::new(FailingSink));

    assert_eq!(game.finish_journal().unwrap_err(), "write failed");
}
