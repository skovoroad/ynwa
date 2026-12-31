use std::collections::HashMap;
use std::path::PathBuf;
use std::process::{Command, Output};

use tempfile::TempDir;
use ynwa_core::field::Field;
use ynwa_core::game::{
    BallDef, GameBuilder, GameConfig, GameStage, PlayerDef, RefereeDef, ScriptingConfig,
    TACTICAL_POSITION_BASIC,
};
use ynwa_core::record::{Record, RecordFooter, RecordHeader};
use ynwa_core::region::GridCell;
use ynwa_core::rng::{DefaultRngManager, RngConfig};
use ynwa_core::team::Team;
use ynwa_recording::write_json_record;
use ynwa_replay_format::MatchReplay;

const TIMESTEP: f32 = 1.0 / 60.0;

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

fn fixture_record() -> Record {
    let config = GameConfig {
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
    };
    let game = GameBuilder::new(
        config,
        Box::new(DefaultRngManager::new(RngConfig::new(0.0, Some(42)))),
    )
    .with_stage(GameStage::Setup("kick off".to_string()))
    .build();
    Record {
        header: RecordHeader::from_game(&game, TIMESTEP),
        footer: RecordFooter {
            total_steps: 1,
            ..RecordFooter::default()
        },
        journal: vec![],
    }
}

fn fixture_file(dir: &TempDir) -> PathBuf {
    let path = dir.path().join("recording.jsonl");
    write_json_record(&path, &fixture_record()).unwrap();
    path
}

fn run_binary(args: &[String]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ynwa-replay"))
        .args(args)
        .output()
        .expect("ynwa-replay binary must run")
}

fn string_arg(path: &std::path::Path) -> String {
    path.to_str().unwrap().to_string()
}

#[test]
fn writes_valid_match_replay_json_to_stdout_by_default() {
    let dir = TempDir::new().unwrap();
    let input = fixture_file(&dir);

    let output = run_binary(&[string_arg(&input)]);

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let replay: MatchReplay =
        serde_json::from_slice(&output.stdout).expect("stdout must be MatchReplay JSON");
    assert_eq!(replay.header.sample_rate_hz, 60);
    assert_eq!(replay.frames[0].timestamp_ms, 0);
    assert!(replay.header.duration_ms > 0);
}

#[test]
fn writes_to_out_path_with_custom_sample_rate_and_creates_parents() {
    let dir = TempDir::new().unwrap();
    let input = fixture_file(&dir);
    let out = dir.path().join("nested/deep/replay.json");

    let output = run_binary(&[
        string_arg(&input),
        "--out".to_string(),
        string_arg(&out),
        "--sample-rate".to_string(),
        "20".to_string(),
    ]);

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stdout.is_empty());
    assert!(out.parent().unwrap().is_dir());
    let written: MatchReplay =
        serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap();
    assert_eq!(written.header.sample_rate_hz, 20);
}

#[test]
fn invalid_invocations_fail_with_exit_code_one_and_no_output_file() {
    let dir = TempDir::new().unwrap();
    let input = fixture_file(&dir);
    let missing = dir.path().join("missing.jsonl");
    let out = dir.path().join("replay.json");
    let second_out = dir.path().join("second.jsonl");
    let input_arg = string_arg(&input);
    let missing_arg = string_arg(&missing);
    let out_arg = string_arg(&out);
    let second_out_arg = string_arg(&second_out);

    let cases = vec![
        vec![],
        vec![input_arg.clone(), "second.jsonl".to_string()],
        vec![input_arg.clone(), "--unknown".to_string()],
        vec![
            input_arg.clone(),
            "--out".to_string(),
            out_arg.clone(),
            "--out".to_string(),
            second_out_arg,
        ],
        vec![
            input_arg.clone(),
            "--sample-rate".to_string(),
            "0".to_string(),
        ],
        vec![
            input_arg.clone(),
            "--sample-rate".to_string(),
            "abc".to_string(),
        ],
        vec![input_arg.clone(), "--sample-rate".to_string()],
        vec![missing_arg, "--out".to_string(), out_arg.clone()],
    ];

    for args in cases {
        let output = run_binary(&args);
        assert_eq!(output.status.code(), Some(1), "{args:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.starts_with("Error:"),
            "{args:?}: unexpected stderr: {stderr}"
        );
        assert!(!out.exists(), "{args:?} must not create an output file");
        assert!(
            !second_out.exists(),
            "{args:?} must not create an output file"
        );
    }
}
