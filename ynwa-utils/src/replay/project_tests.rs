use std::collections::HashMap;
use tempfile::TempDir;
use ynwa_core::field::zones::Point3D;
use ynwa_core::field::Field;
use ynwa_core::game::{
    BallDef, Decision, DecisionTarget, GameBuilder, GameConfig, GameStage, PlayerDef, RefereeDef,
    ScriptingConfig, TACTICAL_POSITION_BASIC,
};
use ynwa_core::journal::{JournalEntry, JournalEvent, JournalPlayerRef};
use ynwa_core::record::{Record, RecordFooter, RecordHeader};
use ynwa_core::region::GridCell;
use ynwa_core::rng::{DefaultRngManager, RngConfig};
use ynwa_core::team::Team;
use ynwa_recording::write_json_record;
use ynwa_replay_format::{MatchReplay, ReplayEvent, ReplayStage, TargetCueKind};

use super::{project_record, run};
use crate::replay::cli::Cli;

const TIMESTEP: f32 = 1.0 / 60.0;

fn timestamp_ms(timestamp: f32) -> u32 {
    (timestamp * 1000.0).round() as u32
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

fn base_config() -> GameConfig {
    GameConfig {
        field: Field::from_meters(60.0, 100.0, 26, 44),
        players: vec![
            player_def(Team::A, 9, "Striker"),
            player_def(Team::B, 1, "Keeper"),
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

fn header() -> RecordHeader {
    let game = GameBuilder::new(
        base_config(),
        Box::new(DefaultRngManager::new(RngConfig::new(0.0, Some(42)))),
    )
    .with_stage(GameStage::Setup("kick off".to_string()))
    .build();
    RecordHeader::from_game(&game, TIMESTEP)
}

fn player_ref(player_index: usize, team: Team, number: u32) -> JournalPlayerRef {
    JournalPlayerRef {
        player_index,
        team,
        number,
    }
}

fn recorded_journal() -> Vec<JournalEntry> {
    let stage_change = TIMESTEP;
    let decision = TIMESTEP * 2.0;
    let contest = TIMESTEP * 3.0;
    let stat = TIMESTEP * 4.0;
    let winner = player_ref(0, Team::A, 9);

    vec![
        JournalEntry {
            timestamp: stage_change,
            event: JournalEvent::StageChange {
                stage: GameStage::Play,
            },
        },
        JournalEntry {
            timestamp: decision,
            event: JournalEvent::DecisionAssigned {
                player_index: 0,
                team: Team::A,
                number: 9,
                decision: Decision::Run(DecisionTarget::Point(Point3D::from_meters(
                    12.0, 0.0, 30.0,
                ))),
                reason: None,
            },
        },
        JournalEntry {
            timestamp: contest,
            event: JournalEvent::PossessionContest {
                previous_owner: None,
                candidates: vec![winner.clone()],
                winner,
            },
        },
        JournalEntry {
            timestamp: stat,
            event: JournalEvent::StatUpdate {
                team: Team::A,
                key: "score".to_string(),
                delta: 1.0,
            },
        },
    ]
}

fn recorded_run(total_steps: u64) -> Record {
    Record {
        header: header(),
        footer: RecordFooter {
            total_steps,
            ..RecordFooter::default()
        },
        journal: recorded_journal(),
    }
}

fn target_cues(replay: &MatchReplay) -> Vec<(u32, u16, TargetCueKind, i16, i16)> {
    replay
        .events
        .iter()
        .filter_map(|event| match event {
            ReplayEvent::TargetCue {
                timestamp_ms,
                player_index,
                cue_kind,
                target_x_cm,
                target_z_cm,
            } => Some((
                *timestamp_ms,
                *player_index,
                *cue_kind,
                *target_x_cm,
                *target_z_cm,
            )),
            _ => None,
        })
        .collect()
}

fn contest_events(replay: &MatchReplay) -> Vec<(u32, u16)> {
    replay
        .events
        .iter()
        .filter_map(|event| match event {
            ReplayEvent::PossessionContest {
                timestamp_ms,
                winner,
            } => Some((*timestamp_ms, *winner)),
            _ => None,
        })
        .collect()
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
            _ => None,
        })
        .collect()
}

fn stats_score(replay: &MatchReplay, team_index: usize) -> Option<f64> {
    replay
        .events
        .iter()
        .filter_map(|event| match event {
            ReplayEvent::StatsSnapshot { team_stats, .. } => {
                team_stats.get(team_index)?.get("score").copied()
            }
            _ => None,
        })
        .next_back()
}

#[test]
fn projects_recorded_run_at_60_hz_with_cues_and_stage_events() {
    let record = recorded_run(4);
    let expected_duration_ms = timestamp_ms(TIMESTEP * 4.0);

    let replay = project_record(record, 60).unwrap();

    assert_eq!(replay.header.sample_rate_hz, 60);
    assert_eq!(replay.header.players.len(), 2);
    assert_eq!(replay.frames[0].timestamp_ms, 0);
    assert_eq!(replay.header.duration_ms, expected_duration_ms);
    assert_eq!(
        replay.frames.last().unwrap().timestamp_ms,
        expected_duration_ms
    );
    assert_eq!(
        target_cues(&replay),
        vec![(
            timestamp_ms(TIMESTEP * 2.0),
            0,
            TargetCueKind::Move,
            1200,
            3000,
        )]
    );
    assert_eq!(
        contest_events(&replay),
        vec![(timestamp_ms(TIMESTEP * 3.0), 0)]
    );
    assert_eq!(
        stage_changes(&replay),
        vec![
            (0, ReplayStage::Setup),
            (timestamp_ms(TIMESTEP), ReplayStage::Play),
        ]
    );
    assert_eq!(stats_score(&replay, 0), Some(1.0));
}

#[test]
fn truncation_without_footer_recovers_steps_from_last_journal_timestamp() {
    let record = recorded_run(0);
    let expected_duration_ms = timestamp_ms(TIMESTEP * 4.0);

    let replay = project_record(record, 60).unwrap();

    assert_eq!(replay.header.duration_ms, expected_duration_ms);
    assert_eq!(
        replay.frames.last().unwrap().timestamp_ms,
        expected_duration_ms
    );
    assert_eq!(
        target_cues(&replay),
        vec![(
            timestamp_ms(TIMESTEP * 2.0),
            0,
            TargetCueKind::Move,
            1200,
            3000,
        )]
    );
    assert_eq!(
        contest_events(&replay),
        vec![(timestamp_ms(TIMESTEP * 3.0), 0)]
    );
    assert_eq!(stats_score(&replay, 0), Some(1.0));
}

#[test]
fn empty_journal_without_footer_projects_zero_steps() {
    let mut record = recorded_run(0);
    record.journal.clear();

    let replay = project_record(record, 60).unwrap();

    assert_eq!(replay.header.duration_ms, 0);
    assert_eq!(replay.frames.len(), 1);
    assert_eq!(replay.frames[0].timestamp_ms, 0);
}

#[test]
fn rejects_zero_sample_rate_and_non_positive_timesteps() {
    let error = project_record(recorded_run(4), 0).unwrap_err();
    assert!(error.contains("sample rate"), "unexpected error: {error}");

    for timestep in [0.0, -0.1, f32::NAN, f32::INFINITY] {
        let mut record = recorded_run(4);
        record.header.timestep = timestep;
        let error = project_record(record, 60).unwrap_err();
        assert!(
            error.contains("timestep"),
            "{timestep}: unexpected error: {error}"
        );
    }
}

#[test]
fn run_creates_missing_parent_directories_and_writes_valid_json() {
    let dir = TempDir::new().unwrap();
    let input = dir.path().join("recording.jsonl");
    let out = dir.path().join("nested/deep/replay.json");
    write_json_record(&input, &recorded_run(4)).unwrap();

    let cli = Cli {
        input,
        out: Some(out.clone()),
        sample_rate_hz: 60,
    };
    run(&cli).unwrap();

    assert!(out.parent().unwrap().is_dir());
    let written: MatchReplay =
        serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap();
    assert_eq!(written.header.sample_rate_hz, 60);
    assert_eq!(written.header.duration_ms, timestamp_ms(TIMESTEP * 4.0));
    assert_eq!(
        target_cues(&written).len(),
        1,
        "written JSON must preserve projected cues"
    );
}

#[test]
fn run_reports_missing_input_files() {
    let dir = TempDir::new().unwrap();
    let cli = Cli {
        input: dir.path().join("missing.jsonl"),
        out: None,
        sample_rate_hz: 60,
    };

    let error = run(&cli).unwrap_err();

    assert!(
        error.contains("missing.jsonl") || error.contains("No such file"),
        "unexpected error: {error}"
    );
}
