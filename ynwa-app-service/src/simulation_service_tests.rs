use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use tempfile::TempDir;
use ynwa_replay_format::{MatchReplay, ReplayEvent, ReplayStage};

use crate::{
    CheckTaskCodeRequest, CheckTaskCodeResult, CodeDiagnostic, DiagnosticSeverity,
    LocalSimulationConfig, LocalSimulationService, ServiceError, SimulationRequest,
    SimulationService,
};

fn workspace_path(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
}

fn teams_dir() -> PathBuf {
    workspace_path("../teams")
}

fn templates_dir() -> PathBuf {
    workspace_path("../templates")
}

fn preambles_dir() -> PathBuf {
    workspace_path("../ynwa-scripts/preambles")
}

fn inline_tasks_toml(i_have_ball_code: &str) -> String {
    tasks_toml_with_i_have_ball(&format!("kind = \"code\"\ncode = '''{i_have_ball_code}'''"))
}

fn tasks_toml_with_i_have_ball(i_have_ball_entry: &str) -> String {
    [
        "i_have_ball",
        "ball_is_free",
        "team_has_ball",
        "opponent_has_ball",
        "team_has_set_piece",
        "opponent_has_set_piece",
        "i_have_set_piece",
    ]
    .iter()
    .map(|section| {
        let entry = if *section == "i_have_ball" {
            i_have_ball_entry.to_string()
        } else {
            "kind = \"code\"\ncode = '''decision: stop'''".to_string()
        };
        format!("[{section}]\n{entry}")
    })
    .collect::<Vec<_>>()
    .join("\n\n")
        + "\n"
}

fn config_with(
    duration_seconds: f32,
    timestep: f32,
    temperature: f32,
    seed: Option<u64>,
    sample_rate_hz: u16,
) -> LocalSimulationConfig {
    LocalSimulationConfig {
        duration_seconds,
        timestep,
        temperature,
        seed,
        sample_rate_hz,
    }
}

fn fast_config(seed: Option<u64>) -> LocalSimulationConfig {
    config_with(1.0, 1.0 / 60.0, 0.7, seed, 20)
}

fn request(team_a_id: &str, team_b_id: &str) -> SimulationRequest {
    SimulationRequest {
        team_a_id: team_a_id.to_string(),
        team_b_id: team_b_id.to_string(),
    }
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .build()
        .expect("tokio runtime")
}

fn run_match(
    service: &LocalSimulationService,
    team_a_id: &str,
    team_b_id: &str,
) -> Result<MatchReplay, ServiceError> {
    runtime().block_on(service.run_match(request(team_a_id, team_b_id)))
}

fn copy_dir(source: &Path, target: &Path) {
    fs::create_dir_all(target).unwrap();
    for entry in fs::read_dir(source).unwrap() {
        let entry = entry.unwrap();
        let target_path = target.join(entry.file_name());
        if entry.path().is_dir() {
            copy_dir(&entry.path(), &target_path);
        } else {
            fs::copy(entry.path(), target_path).unwrap();
        }
    }
}

fn assert_replay_invariants(replay: &MatchReplay, expected_players: usize) {
    assert!(replay.header.width_cm > 0);
    assert!(replay.header.length_cm > replay.header.width_cm);
    assert!(!replay.header.zones.is_empty());
    assert_eq!(replay.header.players.len(), expected_players);
    assert_eq!(replay.frames.first().unwrap().timestamp_ms, 0);
    assert_eq!(
        replay.frames.last().unwrap().timestamp_ms,
        replay.header.duration_ms
    );
    assert!(replay
        .frames
        .windows(2)
        .all(|pair| pair[0].timestamp_ms <= pair[1].timestamp_ms));
    assert!(replay
        .frames
        .iter()
        .all(|frame| frame.players.len() == expected_players));
    match replay.events.first() {
        Some(ReplayEvent::StatsSnapshot {
            timestamp_ms,
            team_stats,
        }) => {
            assert_eq!(*timestamp_ms, 0);
            assert_eq!(team_stats.len(), 2);
        }
        other => panic!("expected initial StatsSnapshot at 0, got {other:?}"),
    }
    match replay.events.get(1) {
        Some(ReplayEvent::StageChange {
            timestamp_ms,
            stage,
        }) => {
            assert_eq!(*timestamp_ms, 0);
            assert_eq!(*stage, ReplayStage::Setup);
        }
        other => panic!("expected initial StageChange at 0, got {other:?}"),
    }
}

#[test]
fn default_config_matches_production_defaults() {
    let config = LocalSimulationConfig::default();

    assert_eq!(config.duration_seconds, 240.0);
    assert_eq!(config.timestep, 1.0 / 60.0);
    assert_eq!(config.temperature, 0.7);
    assert_eq!(config.seed, None);
    assert_eq!(config.sample_rate_hz, 20);
}

#[test]
fn new_service_uses_default_config() {
    let service = LocalSimulationService::new(teams_dir(), templates_dir(), preambles_dir());

    assert_eq!(service.config, LocalSimulationConfig::default());
}

#[test]
fn runs_batch_simulation_into_match_replay() {
    let service = LocalSimulationService::with_config(
        teams_dir(),
        templates_dir(),
        preambles_dir(),
        fast_config(Some(7)),
    );

    let replay = run_match(&service, "arsenal", "bournemouth").expect("replay");

    assert_replay_invariants(&replay, 22);
    assert_eq!(replay.header.width_cm, 6800);
    assert_eq!(replay.header.length_cm, 10462);
    assert_eq!(replay.header.sample_rate_hz, 20);
    assert_eq!(
        replay
            .header
            .teams
            .iter()
            .map(|team| (team.team_id.as_str(), team.display_name.as_str()))
            .collect::<Vec<_>>(),
        vec![("arsenal", "Arsenal"), ("bournemouth", "Bournemouth")]
    );
    assert_eq!(
        replay
            .header
            .players
            .iter()
            .filter(|player| player.team_index == 0)
            .count(),
        11
    );
    assert_eq!(
        replay
            .header
            .players
            .iter()
            .filter(|player| player.team_index == 1)
            .count(),
        11
    );
    assert!(replay
        .header
        .players
        .iter()
        .all(|player| (1..=11).contains(&player.number) && !player.name.is_empty()));
    assert!(replay.header.zones.iter().any(|zone| zone.name == "field"));
    assert_eq!(
        replay
            .header
            .zones
            .iter()
            .filter(|zone| zone.name == "goal")
            .count(),
        2
    );

    assert!(replay.header.duration_ms > 0);
    assert!(
        replay.frames.len() >= 19 && replay.frames.len() <= 23,
        "expected roughly 20 Hz sampling for 1 second, got {} frames",
        replay.frames.len()
    );
}

#[test]
fn runs_mirror_match_with_identical_team_ids() {
    let service = LocalSimulationService::with_config(
        teams_dir(),
        templates_dir(),
        preambles_dir(),
        fast_config(Some(11)),
    );

    let replay = run_match(&service, "arsenal", "arsenal").expect("mirror replay");

    assert_replay_invariants(&replay, 22);
    assert_eq!(
        replay
            .header
            .teams
            .iter()
            .map(|team| (team.team_id.as_str(), team.display_name.as_str()))
            .collect::<Vec<_>>(),
        vec![("arsenal", "Arsenal"), ("arsenal", "Arsenal")]
    );
    assert_eq!(
        replay
            .header
            .players
            .iter()
            .filter(|player| player.team_index == 0)
            .count(),
        11
    );
    assert_eq!(
        replay
            .header
            .players
            .iter()
            .filter(|player| player.team_index == 1)
            .count(),
        11
    );
}

#[test]
fn respects_custom_sample_rate_and_timestep() {
    let service = LocalSimulationService::with_config(
        teams_dir(),
        templates_dir(),
        preambles_dir(),
        config_with(1.0, 0.25, 0.0, Some(1), 10),
    );

    let replay = run_match(&service, "arsenal", "bournemouth").expect("replay");

    assert_eq!(replay.header.sample_rate_hz, 10);
    assert_eq!(replay.header.duration_ms, 1000);
    assert_eq!(
        replay
            .frames
            .iter()
            .map(|frame| frame.timestamp_ms)
            .collect::<Vec<_>>(),
        vec![0, 250, 500, 750, 1000]
    );
}

#[test]
fn zero_and_sub_timestep_durations_produce_valid_frames() {
    let cases: [(f32, f32, u32, Vec<u32>); 2] =
        [(0.0, 0.25, 0, vec![0]), (0.1, 0.25, 250, vec![0, 250])];

    for (duration, timestep, expected_duration_ms, expected_timestamps) in cases {
        let service = LocalSimulationService::with_config(
            teams_dir(),
            templates_dir(),
            preambles_dir(),
            config_with(duration, timestep, 0.0, Some(1), 20),
        );

        let replay = run_match(&service, "arsenal", "bournemouth").expect("replay");

        assert_eq!(replay.header.duration_ms, expected_duration_ms);
        assert_eq!(
            replay
                .frames
                .iter()
                .map(|frame| frame.timestamp_ms)
                .collect::<Vec<_>>(),
            expected_timestamps
        );
        assert_replay_invariants(&replay, 22);
    }
}

#[test]
fn same_seed_produces_identical_replay() {
    let first = run_match(
        &LocalSimulationService::with_config(
            teams_dir(),
            templates_dir(),
            preambles_dir(),
            fast_config(Some(42)),
        ),
        "arsenal",
        "bournemouth",
    )
    .expect("first replay");
    let second = run_match(
        &LocalSimulationService::with_config(
            teams_dir(),
            templates_dir(),
            preambles_dir(),
            fast_config(Some(42)),
        ),
        "arsenal",
        "bournemouth",
    )
    .expect("second replay");

    assert_eq!(first, second);
}

#[test]
fn temperature_controls_seed_influence() {
    let deterministic_a = run_match(
        &LocalSimulationService::with_config(
            teams_dir(),
            templates_dir(),
            preambles_dir(),
            config_with(1.0, 1.0 / 60.0, 0.0, Some(1), 20),
        ),
        "arsenal",
        "bournemouth",
    )
    .expect("temperature 0 replay a");
    let deterministic_b = run_match(
        &LocalSimulationService::with_config(
            teams_dir(),
            templates_dir(),
            preambles_dir(),
            config_with(1.0, 1.0 / 60.0, 0.0, Some(2), 20),
        ),
        "arsenal",
        "bournemouth",
    )
    .expect("temperature 0 replay b");
    assert_eq!(deterministic_a, deterministic_b);

    let random_a = run_match(
        &LocalSimulationService::with_config(
            teams_dir(),
            templates_dir(),
            preambles_dir(),
            config_with(20.0, 1.0 / 60.0, 0.7, Some(1), 20),
        ),
        "arsenal",
        "bournemouth",
    )
    .expect("temperature 0.7 replay a");
    let random_b = run_match(
        &LocalSimulationService::with_config(
            teams_dir(),
            templates_dir(),
            preambles_dir(),
            config_with(20.0, 1.0 / 60.0, 0.7, Some(2), 20),
        ),
        "arsenal",
        "bournemouth",
    )
    .expect("temperature 0.7 replay b");
    assert_ne!(random_a, random_b);
}

#[test]
fn missing_seed_still_produces_a_valid_replay() {
    let service = LocalSimulationService::with_config(
        teams_dir(),
        templates_dir(),
        preambles_dir(),
        config_with(1.0, 1.0 / 60.0, 0.7, None, 20),
    );

    let replay = run_match(&service, "arsenal", "bournemouth").expect("replay");

    assert_replay_invariants(&replay, 22);
    assert!(replay.header.duration_ms > 0);
}

#[test]
fn same_service_instance_is_reusable_and_supports_concurrent_calls() {
    let service = Arc::new(LocalSimulationService::with_config(
        teams_dir(),
        templates_dir(),
        preambles_dir(),
        fast_config(Some(42)),
    ));

    let first = run_match(&service, "arsenal", "bournemouth").expect("first replay");
    let second = run_match(&service, "arsenal", "bournemouth").expect("second replay");
    assert_eq!(first, second);

    let (concurrent_a, concurrent_b) = runtime().block_on(async {
        futures::future::join(
            service.run_match(request("arsenal", "bournemouth")),
            service.run_match(request("arsenal", "bournemouth")),
        )
        .await
    });
    assert_eq!(concurrent_a.expect("concurrent replay a"), first);
    assert_eq!(concurrent_b.expect("concurrent replay b"), first);
}

#[test]
fn simulation_runs_off_the_async_runtime_thread() {
    let ran_during_match = AtomicBool::new(false);
    let stop = AtomicBool::new(false);
    let ran_during_match = Arc::new(ran_during_match);
    let stop = Arc::new(stop);
    let service = LocalSimulationService::with_config(
        teams_dir(),
        templates_dir(),
        preambles_dir(),
        fast_config(Some(3)),
    );

    let (result, heartbeat_ran) = runtime().block_on(async {
        let ran = Arc::clone(&ran_during_match);
        let stop_flag = Arc::clone(&stop);
        let heartbeat = tokio::spawn(async move {
            loop {
                if stop_flag.load(Ordering::SeqCst) {
                    break;
                }
                ran.store(true, Ordering::SeqCst);
                tokio::task::yield_now().await;
            }
        });

        let result = service.run_match(request("arsenal", "bournemouth")).await;
        let heartbeat_ran = ran_during_match.load(Ordering::SeqCst);
        stop.store(true, Ordering::SeqCst);
        heartbeat.abort();
        (result, heartbeat_ran)
    });

    assert!(result.is_ok());
    assert!(
        heartbeat_ran,
        "simulation must not block the async runtime thread"
    );
}

#[test]
fn rejects_invalid_config_with_descriptive_error() {
    let cases: Vec<(LocalSimulationConfig, &str)> = vec![
        (
            config_with(1.0, 1.0 / 60.0, 0.7, Some(1), 0),
            "sample_rate_hz",
        ),
        (
            config_with(1.0, 1.0 / 60.0, -0.1, Some(1), 20),
            "temperature",
        ),
        (
            config_with(1.0, 1.0 / 60.0, 1.1, Some(1), 20),
            "temperature",
        ),
        (
            config_with(1.0, 1.0 / 60.0, f32::NAN, Some(1), 20),
            "temperature",
        ),
        (config_with(1.0, 0.0, 0.0, Some(1), 20), "timestep"),
        (config_with(1.0, -0.1, 0.0, Some(1), 20), "timestep"),
        (config_with(1.0, f32::NAN, 0.0, Some(1), 20), "timestep"),
        (
            config_with(1.0, f32::INFINITY, 0.0, Some(1), 20),
            "timestep",
        ),
        (
            config_with(-0.1, 1.0 / 60.0, 0.0, Some(1), 20),
            "duration_seconds",
        ),
        (
            config_with(f32::NAN, 1.0 / 60.0, 0.0, Some(1), 20),
            "duration_seconds",
        ),
        (
            config_with(f32::INFINITY, 1.0 / 60.0, 0.0, Some(1), 20),
            "duration_seconds",
        ),
    ];

    for (config, expected_fragment) in cases {
        let service = LocalSimulationService::with_config(
            teams_dir(),
            templates_dir(),
            preambles_dir(),
            config,
        );

        match run_match(&service, "arsenal", "bournemouth") {
            Err(ServiceError::Simulation(message)) => {
                assert!(
                    message.contains(expected_fragment),
                    "expected error mentioning {expected_fragment}, got: {message}"
                );
            }
            other => {
                panic!("expected Simulation error mentioning {expected_fragment}, got {other:?}")
            }
        }
    }
}

fn assert_simulation_error(
    service: &LocalSimulationService,
    team_a: &str,
    team_b: &str,
    expected_fragment: &str,
) {
    match run_match(service, team_a, team_b) {
        Err(ServiceError::Simulation(message)) => {
            assert!(!message.is_empty(), "error message must be descriptive");
            assert!(
                message.contains(expected_fragment),
                "expected error mentioning {expected_fragment}, got: {message}"
            );
        }
        other => panic!("expected Simulation error mentioning {expected_fragment}, got {other:?}"),
    }
}

#[test]
fn reports_missing_teams_and_invalid_inputs_as_simulation_errors() {
    assert_simulation_error(
        &LocalSimulationService::with_config(
            teams_dir(),
            templates_dir(),
            preambles_dir(),
            fast_config(Some(1)),
        ),
        "missing_a",
        "bournemouth",
        "missing_a",
    );
    assert_simulation_error(
        &LocalSimulationService::with_config(
            teams_dir(),
            templates_dir(),
            preambles_dir(),
            fast_config(Some(1)),
        ),
        "arsenal",
        "missing_b",
        "missing_b",
    );

    let invalid_toml_dir = TempDir::new().unwrap();
    let broken = invalid_toml_dir.path().join("broken");
    copy_dir(&teams_dir().join("arsenal"), &broken);
    fs::write(broken.join("meta.toml"), "display_name = [[").unwrap();
    assert_simulation_error(
        &LocalSimulationService::with_config(
            invalid_toml_dir.path(),
            templates_dir(),
            preambles_dir(),
            fast_config(Some(1)),
        ),
        "broken",
        "bournemouth",
        "meta.toml",
    );

    let invalid_script_dir = TempDir::new().unwrap();
    let broken = invalid_script_dir.path().join("broken");
    copy_dir(&teams_dir().join("arsenal"), &broken);
    fs::write(
        broken.join("players/01/tasks.toml"),
        inline_tasks_toml("decision: bogus_action"),
    )
    .unwrap();
    assert_simulation_error(
        &LocalSimulationService::with_config(
            invalid_script_dir.path(),
            templates_dir(),
            preambles_dir(),
            fast_config(Some(1)),
        ),
        "broken",
        "bournemouth",
        "unknown action `bogus_action`",
    );

    let invalid_player_toml_dir = TempDir::new().unwrap();
    let broken = invalid_player_toml_dir.path().join("broken");
    copy_dir(&teams_dir().join("arsenal"), &broken);
    fs::write(broken.join("players/01/static.toml"), "name = [[").unwrap();
    assert_simulation_error(
        &LocalSimulationService::with_config(
            invalid_player_toml_dir.path(),
            templates_dir(),
            preambles_dir(),
            fast_config(Some(1)),
        ),
        "broken",
        "bournemouth",
        "static.toml",
    );

    let missing_preambles_dir = TempDir::new().unwrap();
    assert_simulation_error(
        &LocalSimulationService::with_config(
            teams_dir(),
            templates_dir(),
            missing_preambles_dir.path().join("no-preambles"),
            fast_config(Some(1)),
        ),
        "arsenal",
        "bournemouth",
        "core.lua",
    );

    let missing_teams_dir = TempDir::new().unwrap();
    assert_simulation_error(
        &LocalSimulationService::with_config(
            missing_teams_dir.path().join("no-teams"),
            templates_dir(),
            preambles_dir(),
            fast_config(Some(1)),
        ),
        "arsenal",
        "bournemouth",
        "arsenal",
    );

    assert_simulation_error(
        &LocalSimulationService::with_config(
            teams_dir(),
            templates_dir(),
            preambles_dir(),
            fast_config(Some(1)),
        ),
        "",
        "bournemouth",
        "team_id",
    );
}

fn checking_service() -> LocalSimulationService {
    LocalSimulationService::new(
        "/nonexistent/ynwa/teams",
        "/nonexistent/ynwa/templates",
        "/nonexistent/ynwa/preambles",
    )
}

fn check_task_code(
    service: &LocalSimulationService,
    code: &str,
    player_number: Option<u32>,
) -> Result<CheckTaskCodeResult, ServiceError> {
    runtime().block_on(service.check_task_code(CheckTaskCodeRequest {
        code: code.to_string(),
        player_number,
    }))
}

fn assert_rendered_message(
    diagnostic: &CodeDiagnostic,
    expected_severity: &str,
    expected_kind_fragment: &str,
) {
    let prefix = format!(
        "{expected_severity} at {}:{}: ",
        diagnostic.line, diagnostic.col
    );
    let rendered_kind = diagnostic.message.strip_prefix(&prefix).unwrap_or_else(|| {
        panic!(
            "message {:?} must start with {prefix:?}",
            diagnostic.message
        )
    });
    assert!(
        !rendered_kind.is_empty(),
        "rendered diagnostic kind must not be empty"
    );
    assert!(
        rendered_kind.contains(expected_kind_fragment),
        "message {:?} must contain {expected_kind_fragment:?}",
        diagnostic.message
    );
}

#[test]
fn check_task_code_accepts_valid_and_empty_code() {
    let service = checking_service();
    let cases: &[(&str, Option<u32>)] = &[
        ("decision: stop", None),
        ("decision: run_to attack_position because \"hold\"", Some(1)),
        ("", None),
        (
            "let phrase = \"hold\"\ndecision: stop because phrase",
            Some(11),
        ),
    ];

    for (code, player_number) in cases {
        let result = check_task_code(&service, code, *player_number).unwrap();
        assert_eq!(
            result,
            CheckTaskCodeResult {
                errors: vec![],
                warnings: vec![],
            },
            "code {code:?} player {player_number:?}"
        );
    }
}

#[test]
fn check_task_code_reports_self_in_teammates_warning_only_when_player_matches() {
    let service = checking_service();
    let code =
        "let squad = teammates[2]\nfor p in squad where p == teammate 1 do decision: stop end for";

    let matching = check_task_code(&service, code, Some(2)).unwrap();
    assert!(matching.errors.is_empty(), "errors: {:?}", matching.errors);
    assert_eq!(
        matching.warnings.len(),
        1,
        "warnings: {:?}",
        matching.warnings
    );
    let self_warning = &matching.warnings[0];
    assert_eq!(self_warning.severity, DiagnosticSeverity::Warning);
    assert_eq!(self_warning.line, 1);
    assert_eq!(self_warning.col, 13);
    assert_rendered_message(
        self_warning,
        "warning",
        "is listed in its own `teammates[...]`",
    );

    for player_number in [Some(1), None] {
        let result = check_task_code(&service, code, player_number).unwrap();
        assert!(result.errors.is_empty());
        assert!(
            result.warnings.is_empty(),
            "player {player_number:?}: unexpected warnings: {:?}",
            result.warnings
        );
    }
}

#[test]
fn check_task_code_preserves_unused_variable_warning() {
    let result =
        check_task_code(&checking_service(), "let unused = 5\ndecision: stop", None).unwrap();

    assert!(result.errors.is_empty(), "errors: {:?}", result.errors);
    assert_eq!(result.warnings.len(), 1);
    let warning = &result.warnings[0];
    assert_eq!(warning.severity, DiagnosticSeverity::Warning);
    assert_eq!(warning.line, 1);
    assert_eq!(warning.col, 5);
    assert_rendered_message(warning, "warning", "unused variable `unused`");
}

#[test]
fn check_task_code_reports_errors_with_line_column_and_message_without_location() {
    let service = checking_service();
    let cases: &[(&str, u32, u32, &str)] = &[
        ("if true then\ndecision: stop\n", 3, 1, "expected `end`"),
        (
            "decision: bogus_action",
            1,
            11,
            "unknown action `bogus_action`",
        ),
        ("let n = 1 + true", 1, 9, "operator `+` requires"),
    ];

    for (code, expected_line, expected_col, expected_fragment) in cases {
        let result = check_task_code(&service, code, Some(2)).unwrap();

        assert!(result.warnings.is_empty());
        assert_eq!(result.errors.len(), 1, "code {code:?}: {:?}", result.errors);
        let error = &result.errors[0];
        assert_eq!(error.severity, DiagnosticSeverity::Error);
        assert_eq!(error.line, *expected_line, "code {code:?}");
        assert_eq!(error.col, *expected_col, "code {code:?}");
        assert_rendered_message(error, "error", expected_fragment);
    }
}

#[test]
fn check_task_code_rejects_player_number_outside_1_to_11() {
    let service = checking_service();
    for player_number in [0, 12] {
        match check_task_code(&service, "decision: stop", Some(player_number)) {
            Err(ServiceError::InvalidInput(message)) => {
                assert!(
                    message.contains(&player_number.to_string()),
                    "message must name player number: {message}"
                );
            }
            other => panic!("player_number {player_number}: expected InvalidInput, got {other:?}"),
        }
    }

    for player_number in [Some(1), Some(11), None] {
        assert!(check_task_code(&service, "decision: stop", player_number).is_ok());
    }
}

#[test]
fn check_task_code_runs_off_the_async_runtime_thread() {
    let ran_during_check = Arc::new(AtomicBool::new(false));
    let stop = Arc::new(AtomicBool::new(false));
    let service = checking_service();
    let ran = Arc::clone(&ran_during_check);
    let stop_flag = Arc::clone(&stop);

    let (result, heartbeat_ran) = runtime().block_on(async {
        let heartbeat = tokio::spawn(async move {
            loop {
                if stop_flag.load(Ordering::SeqCst) {
                    break;
                }
                ran.store(true, Ordering::SeqCst);
                tokio::task::yield_now().await;
            }
        });

        let result = service
            .check_task_code(CheckTaskCodeRequest {
                code: "decision: stop".to_string(),
                player_number: Some(1),
            })
            .await;
        let heartbeat_ran = ran_during_check.load(Ordering::SeqCst);
        stop.store(true, Ordering::SeqCst);
        heartbeat.abort();
        (result, heartbeat_ran)
    });

    assert!(result.is_ok());
    assert!(
        heartbeat_ran,
        "check_task_code must not block the async runtime thread"
    );
}

#[test]
fn run_match_populates_target_cues_only_outside_setup() {
    let service = LocalSimulationService::with_config(
        teams_dir(),
        templates_dir(),
        preambles_dir(),
        config_with(30.0, 1.0 / 60.0, 0.7, Some(7), 20),
    );

    let replay = run_match(&service, "arsenal", "bournemouth").expect("replay");

    let mut stage = ReplayStage::Setup;
    let mut setup_cues = 0usize;
    let mut play_cues = 0usize;
    for event in &replay.events {
        match event {
            ReplayEvent::StageChange {
                stage: changed_stage,
                ..
            } => stage = *changed_stage,
            ReplayEvent::TargetCue { .. } => match stage {
                ReplayStage::Setup => setup_cues += 1,
                ReplayStage::Play => play_cues += 1,
            },
            ReplayEvent::StatsSnapshot { .. } | ReplayEvent::PossessionContest { .. } => {}
        }
    }

    assert_eq!(setup_cues, 0, "no target cues during setup");
    assert!(
        play_cues > 0,
        "expected non-setup target cues in simulated match"
    );
}

#[test]
fn run_match_fails_cleanly_when_a_referenced_template_is_missing() {
    let teams = TempDir::new().unwrap();
    let broken = teams.path().join("broken");
    copy_dir(&teams_dir().join("arsenal"), &broken);
    fs::write(
        broken.join("players/01/tasks.toml"),
        tasks_toml_with_i_have_ball("kind = \"template\"\ntemplate = \"missing_template\""),
    )
    .unwrap();

    let service = LocalSimulationService::with_config(
        teams.path(),
        templates_dir(),
        preambles_dir(),
        fast_config(Some(1)),
    );

    match run_match(&service, "broken", "broken") {
        Err(ServiceError::Simulation(message)) => {
            assert!(
                message.contains("missing_template"),
                "unexpected error: {message}"
            );
        }
        other => panic!("expected Simulation error, got {other:?}"),
    }
}
