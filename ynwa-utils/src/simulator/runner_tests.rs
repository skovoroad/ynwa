use std::path::{Path, PathBuf};

use tempfile::TempDir;
use ynwa_core::team::Team;
use ynwa_core::{GameStage, Record};
use ynwa_recording::{json_journal_file_reader, RecordReader};

use super::run;
use crate::simulator::cli::Cli;

const TEAM_ABSOLUTE_KEYS: [&str; 15] = [
    "possession_time",
    "play_time",
    "shots",
    "passes",
    "accurate_passes",
    "tackles",
    "successful_tackles",
    "dribbles",
    "successful_dribbles",
    "corners",
    "throw_ins",
    "goal_kicks",
    "recoveries",
    "turnovers",
    "saves",
];

const TEAM_PERCENTAGE_KEYS: [&str; 6] = [
    "possession_pct",
    "play_time_pct",
    "pass_accuracy_pct",
    "tackle_success_pct",
    "dribble_success_pct",
    "shot_conversion_pct",
];

const PLAYER_ABSOLUTE_KEYS: [&str; 15] = [
    "touches",
    "possession_time",
    "goals",
    "assists",
    "shots",
    "passes",
    "accurate_passes",
    "passes_received",
    "tackles",
    "successful_tackles",
    "dribbles",
    "successful_dribbles",
    "recoveries",
    "turnovers",
    "saves",
];

const PLAYER_PERCENTAGE_KEYS: [&str; 4] = [
    "pass_accuracy_pct",
    "tackle_success_pct",
    "dribble_success_pct",
    "shot_conversion_pct",
];

fn workspace_path(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
}

fn cli_with(out: PathBuf, timestep: f32, duration: f32) -> Cli {
    Cli {
        teams_path: workspace_path("../teams"),
        templates_path: workspace_path("../templates"),
        preambles_path: workspace_path("../ynwa-scripts/preambles"),
        team_a_id: "arsenal".to_string(),
        team_b_id: "bournemouth".to_string(),
        out: Some(out),
        seed: Some(11),
        temperature: 0.7,
        timestep,
        duration,
    }
}

fn read_record(path: &Path) -> Record {
    let mut reader = json_journal_file_reader(path).unwrap();
    reader.read().unwrap()
}

fn footer_json(path: &Path) -> serde_json::Value {
    let text = std::fs::read_to_string(path).unwrap();
    serde_json::from_str(text.lines().last().expect("footer line")).unwrap()
}

/// Keys present in the persisted footer statistics of `team`, read from the raw JSON Lines.
fn footer_stat_keys(path: &Path, team: &str) -> Vec<String> {
    footer_json(path)["team_stats"][team]["values"]
        .as_object()
        .expect("team statistics values")
        .keys()
        .cloned()
        .collect()
}

#[test]
fn run_steps_until_the_duration_elapses_and_finalizes_the_recording() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("nested/match.jsonl");

    let written = run(&cli_with(path.clone(), 0.25, 1.0)).unwrap();

    assert_eq!(written, path);
    let record = read_record(&path);
    assert_eq!(record.header.timestep, 0.25);
    assert_eq!(record.header.initial_state.elapsed_time, 0.0);
    assert_eq!(
        record.header.initial_state.stage,
        GameStage::Setup("kick off".to_string())
    );
    assert_eq!(record.footer.total_steps, 4);
    assert_eq!(record.footer.elapsed_time, 1.0);
    let player_count = record.header.config.players.len();
    assert_eq!(player_count, 22);
    assert_eq!(record.footer.player_stats.len(), player_count);
    assert!(record.footer.team_stats.contains_key(&Team::A));
    assert!(record.footer.team_stats.contains_key(&Team::B));

    let footer = footer_json(&path);
    for team in ["A", "B"] {
        let keys = footer_stat_keys(&path, team);
        for key in TEAM_ABSOLUTE_KEYS
            .iter()
            .chain(TEAM_PERCENTAGE_KEYS.iter())
            .chain(["score"].iter())
        {
            assert!(
                keys.iter().any(|present| present == key),
                "team {team} footer statistics are missing {key}: {keys:?}"
            );
        }
    }

    let player_stats = footer["player_stats"]
        .as_array()
        .expect("player statistics array");
    assert_eq!(player_stats.len(), player_count);
    for (index, stats) in player_stats.iter().enumerate() {
        let values = stats["values"]
            .as_object()
            .expect("player statistics values");
        for key in PLAYER_ABSOLUTE_KEYS
            .iter()
            .chain(["distance_covered"].iter())
            .chain(PLAYER_PERCENTAGE_KEYS.iter())
        {
            assert!(
                values.contains_key(*key),
                "player {index} footer statistics are missing {key}"
            );
        }
        let distance = values["distance_covered"]
            .as_f64()
            .expect("distance_covered must be numeric");
        assert!(distance >= 0.0, "player {index} distance: {distance}");
    }
}

#[test]
fn a_duration_shorter_than_the_timestep_runs_exactly_one_step() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("short.jsonl");

    run(&cli_with(path.clone(), 0.25, 0.1)).unwrap();

    let record = read_record(&path);
    assert_eq!(record.footer.total_steps, 1);
    assert_eq!(record.footer.elapsed_time, 0.25);
}

#[test]
fn identical_parameters_produce_identical_recordings() {
    let dir = TempDir::new().unwrap();
    let first = cli_with(dir.path().join("first.jsonl"), 0.25, 1.0);
    let second = cli_with(dir.path().join("second.jsonl"), 0.25, 1.0);

    let first_path = run(&first).unwrap();
    let second_path = run(&second).unwrap();

    assert_ne!(first_path, second_path);
    assert_eq!(read_record(&first_path), read_record(&second_path));
}

#[test]
fn a_directory_out_receives_a_descriptive_filename() {
    let dir = TempDir::new().unwrap();

    let path = run(&cli_with(dir.path().to_path_buf(), 0.25, 0.25)).unwrap();

    assert_eq!(path.parent().unwrap(), dir.path());
    let name = path.file_name().unwrap().to_str().unwrap();
    assert!(
        name.starts_with("arsenal_vs_bournemouth_") && name.ends_with(".jsonl"),
        "unexpected recording name: {name}"
    );
}

#[test]
fn an_unknown_team_fails_instead_of_falling_back_to_placeholders() {
    let dir = TempDir::new().unwrap();
    let mut cli = cli_with(dir.path().join("match.jsonl"), 0.25, 0.25);
    cli.team_a_id = "missing".to_string();

    let error = run(&cli).unwrap_err();

    assert!(error.contains("missing"), "unexpected error: {error}");
}

#[test]
fn missing_preambles_fail_the_run() {
    let dir = TempDir::new().unwrap();
    let mut cli = cli_with(dir.path().join("match.jsonl"), 0.25, 0.25);
    cli.preambles_path = dir.path().join("absent-preambles");

    let error = run(&cli).unwrap_err();

    assert!(error.contains("core.lua"), "unexpected error: {error}");
    assert!(!dir.path().join("match.jsonl").exists());
}

#[test]
fn a_missing_templates_directory_fails_for_templated_teams() {
    let dir = TempDir::new().unwrap();
    let mut cli = cli_with(dir.path().join("match.jsonl"), 0.25, 0.25);
    cli.templates_path = dir.path().join("absent-templates");

    let error = run(&cli).unwrap_err();

    assert!(
        error.contains("player") && error.contains("unknown template"),
        "unexpected error: {error}"
    );
    assert!(!dir.path().join("match.jsonl").exists());
}
