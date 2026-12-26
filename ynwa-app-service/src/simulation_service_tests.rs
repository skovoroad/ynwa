use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use tempfile::TempDir;
use ynwa_fs_compiler::team::{RosterError, TeamDiagnostic};
use ynwa_replay_format::{MatchReplay, ReplayEvent, ReplayStage};

use crate::{
    CheckDiagnostic, CheckDiagnosticLocation, CheckPlayerSource, CheckTeamRequest, CheckTeamResult,
    DiagnosticSeverity, HandlerId, LocalSimulationConfig, LocalSimulationService, PlayerHandlers,
    ServiceError, SimulationRequest, SimulationService,
};

fn workspace_path(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
}

fn teams_dir() -> PathBuf {
    workspace_path("../teams")
}

fn preambles_dir() -> PathBuf {
    workspace_path("../ynwa-scripts/preambles")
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
    let service = LocalSimulationService::new(teams_dir(), preambles_dir());

    assert_eq!(service.config, LocalSimulationConfig::default());
}

#[test]
fn runs_batch_simulation_into_match_replay() {
    let service =
        LocalSimulationService::with_config(teams_dir(), preambles_dir(), fast_config(Some(7)));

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
    let service =
        LocalSimulationService::with_config(teams_dir(), preambles_dir(), fast_config(Some(11)));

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
        &LocalSimulationService::with_config(teams_dir(), preambles_dir(), fast_config(Some(42))),
        "arsenal",
        "bournemouth",
    )
    .expect("first replay");
    let second = run_match(
        &LocalSimulationService::with_config(teams_dir(), preambles_dir(), fast_config(Some(42))),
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
    let service =
        LocalSimulationService::with_config(teams_dir(), preambles_dir(), fast_config(Some(3)));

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
        let service = LocalSimulationService::with_config(teams_dir(), preambles_dir(), config);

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
        &LocalSimulationService::with_config(teams_dir(), preambles_dir(), fast_config(Some(1))),
        "missing_a",
        "bournemouth",
        "missing_a",
    );
    assert_simulation_error(
        &LocalSimulationService::with_config(teams_dir(), preambles_dir(), fast_config(Some(1))),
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
    fs::write(broken.join("preamble.fs"), "this is not valid lua !!!").unwrap();
    assert_simulation_error(
        &LocalSimulationService::with_config(
            invalid_script_dir.path(),
            preambles_dir(),
            fast_config(Some(1)),
        ),
        "broken",
        "bournemouth",
        "preamble",
    );

    let invalid_player_toml_dir = TempDir::new().unwrap();
    let broken = invalid_player_toml_dir.path().join("broken");
    copy_dir(&teams_dir().join("arsenal"), &broken);
    fs::write(broken.join("players/01/static.toml"), "name = [[").unwrap();
    assert_simulation_error(
        &LocalSimulationService::with_config(
            invalid_player_toml_dir.path(),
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
            preambles_dir(),
            fast_config(Some(1)),
        ),
        "arsenal",
        "bournemouth",
        "arsenal",
    );

    assert_simulation_error(
        &LocalSimulationService::with_config(teams_dir(), preambles_dir(), fast_config(Some(1))),
        "",
        "bournemouth",
        "team_id",
    );
}

fn stop_handlers() -> PlayerHandlers {
    PlayerHandlers {
        i_have_ball: "decision: stop".to_string(),
        ball_is_free: "decision: stop".to_string(),
        team_has_ball: "decision: stop".to_string(),
        opponent_has_ball: "decision: stop".to_string(),
        i_have_set_piece: "decision: stop".to_string(),
        team_has_set_piece: "decision: stop".to_string(),
        opponent_has_set_piece: "decision: stop".to_string(),
    }
}

fn check_player(number: u32) -> CheckPlayerSource {
    CheckPlayerSource {
        number,
        handlers: stop_handlers(),
    }
}

fn set_handler(handlers: &mut PlayerHandlers, kind: HandlerId, body: &str) {
    let slot = match kind {
        HandlerId::IHaveBall => &mut handlers.i_have_ball,
        HandlerId::BallIsFree => &mut handlers.ball_is_free,
        HandlerId::TeamHasBall => &mut handlers.team_has_ball,
        HandlerId::OpponentHasBall => &mut handlers.opponent_has_ball,
        HandlerId::IHaveSetPiece => &mut handlers.i_have_set_piece,
        HandlerId::TeamHasSetPiece => &mut handlers.team_has_set_piece,
        HandlerId::OpponentHasSetPiece => &mut handlers.opponent_has_set_piece,
    };
    *slot = body.to_string();
}

fn valid_check_request() -> CheckTeamRequest {
    CheckTeamRequest {
        preamble: String::new(),
        players: (1..=11).map(check_player).collect(),
    }
}

fn checking_service() -> LocalSimulationService {
    LocalSimulationService::new("/nonexistent/ynwa/teams", "/nonexistent/ynwa/preambles")
}

fn check_team(
    service: &LocalSimulationService,
    request: CheckTeamRequest,
) -> Result<CheckTeamResult, ServiceError> {
    runtime().block_on(service.check_team(request))
}

fn assert_rendered_message(
    diagnostic: &CheckDiagnostic,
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
fn check_team_compiles_valid_team_in_memory_without_storage() {
    let tmp = tempfile::tempdir().unwrap();
    let service = LocalSimulationService::new(
        tmp.path().join("missing-teams"),
        tmp.path().join("missing-preambles"),
    );
    let request = CheckTeamRequest {
        preamble: "block entry\nuse inner\ndecision: stop\nend block\nblock inner\ndecision: stop\nend block\n".to_string(),
        players: (1..=11)
            .map(|number| {
                let mut handlers = stop_handlers();
                handlers.team_has_ball = "use entry".to_string();
                CheckPlayerSource { number, handlers }
            })
            .collect(),
    };

    let result = check_team(&service, request).unwrap();

    assert_eq!(
        result,
        CheckTeamResult {
            errors: vec![],
            warnings: vec![],
        }
    );
}

#[test]
fn check_team_preserves_preamble_and_handler_warnings() {
    let mut request = valid_check_request();
    request.preamble = "block unused_block\ndecision: stop\nend block\n".to_string();
    set_handler(
        &mut request.players[0].handlers,
        HandlerId::IHaveBall,
        "let unused = 5\ndecision: stop",
    );

    let result = check_team(&checking_service(), request).unwrap();

    assert!(result.errors.is_empty(), "errors: {:?}", result.errors);
    assert_eq!(result.warnings.len(), 2, "warnings: {:?}", result.warnings);
    let preamble_warning = result
        .warnings
        .iter()
        .find(|warning| warning.location == CheckDiagnosticLocation::Preamble)
        .expect("preamble warning must be preserved");
    assert_eq!(preamble_warning.severity, DiagnosticSeverity::Warning);
    assert_eq!(preamble_warning.line, 1);
    assert_eq!(preamble_warning.col, 1);
    assert_rendered_message(
        preamble_warning,
        "warning",
        "unused preamble block `unused_block`",
    );
    let handler_warning = result
        .warnings
        .iter()
        .find(|warning| {
            warning.location
                == CheckDiagnosticLocation::Handler {
                    player: 1,
                    handler: HandlerId::IHaveBall,
                }
        })
        .expect("handler warning must be preserved");
    assert_eq!(handler_warning.severity, DiagnosticSeverity::Warning);
    assert_eq!(handler_warning.line, 1);
    assert_eq!(handler_warning.col, 5);
    assert_rendered_message(handler_warning, "warning", "unused variable `unused`");
}

#[test]
fn check_team_reports_preamble_syntax_and_semantic_errors() {
    let cases = [
        (
            "let s = \"unterminated",
            1,
            9,
            "unterminated string literal",
        ),
        (
            "block a\nuse missing\nend block\n",
            2,
            5,
            "unknown block `missing` in `use`",
        ),
    ];

    for (preamble, expected_line, expected_col, expected_fragment) in cases {
        let mut request = valid_check_request();
        request.preamble = preamble.to_string();
        request.players[0].handlers.i_have_ball = "decision: bogus_action".to_string();

        let result = check_team(&checking_service(), request).unwrap();

        assert!(
            result.warnings.is_empty(),
            "warnings: {:?}",
            result.warnings
        );
        assert_eq!(
            result.errors.len(),
            1,
            "preamble {preamble:?}: {:?}",
            result.errors
        );
        let error: &CheckDiagnostic = &result.errors[0];
        assert_eq!(error.location, CheckDiagnosticLocation::Preamble);
        assert_eq!(error.severity, DiagnosticSeverity::Error);
        assert_eq!(error.line, expected_line, "preamble {preamble:?}");
        assert_eq!(error.col, expected_col, "preamble {preamble:?}");
        assert_rendered_message(error, "error", expected_fragment);
    }
}

#[test]
fn check_team_reports_handler_errors_for_all_seven_handlers() {
    let handler_ids = [
        HandlerId::IHaveBall,
        HandlerId::BallIsFree,
        HandlerId::TeamHasBall,
        HandlerId::OpponentHasBall,
        HandlerId::IHaveSetPiece,
        HandlerId::TeamHasSetPiece,
        HandlerId::OpponentHasSetPiece,
    ];
    let error_bodies = [
        ("if true then\ndecision: stop\n", 3, 1, "expected `end`"),
        (
            "decision: bogus_action",
            1,
            11,
            "unknown action `bogus_action`",
        ),
    ];

    for handler in handler_ids {
        for (body, expected_line, expected_col, expected_fragment) in error_bodies {
            let mut request = valid_check_request();
            set_handler(&mut request.players[1].handlers, handler, body);

            let result = check_team(&checking_service(), request).unwrap();

            assert_eq!(
                result.errors.len(),
                1,
                "handler {handler:?} body {body:?}: {:?}",
                result.errors
            );
            let error = &result.errors[0];
            assert_eq!(
                error.location,
                CheckDiagnosticLocation::Handler { player: 2, handler }
            );
            assert_eq!(error.severity, DiagnosticSeverity::Error);
            assert_eq!(error.line, expected_line, "body {body:?}");
            assert_eq!(error.col, expected_col, "body {body:?}");
            assert_rendered_message(error, "error", expected_fragment);
        }
    }
}

#[test]
fn check_team_aggregates_errors_across_players_and_handlers() {
    let mut request = valid_check_request();
    set_handler(
        &mut request.players[1].handlers,
        HandlerId::IHaveBall,
        "if true then\ndecision: stop\n",
    );
    set_handler(
        &mut request.players[8].handlers,
        HandlerId::BallIsFree,
        "decision: bogus_action",
    );
    set_handler(
        &mut request.players[10].handlers,
        HandlerId::IHaveSetPiece,
        "let n = 1 + true",
    );

    let result = check_team(&checking_service(), request).unwrap();

    assert!(result.warnings.is_empty());
    let locations: Vec<CheckDiagnosticLocation> =
        result.errors.iter().map(|error| error.location).collect();
    assert_eq!(
        locations,
        vec![
            CheckDiagnosticLocation::Handler {
                player: 2,
                handler: HandlerId::IHaveBall,
            },
            CheckDiagnosticLocation::Handler {
                player: 9,
                handler: HandlerId::BallIsFree,
            },
            CheckDiagnosticLocation::Handler {
                player: 11,
                handler: HandlerId::IHaveSetPiece,
            },
        ]
    );
    assert!(result
        .errors
        .iter()
        .all(|error| error.severity == DiagnosticSeverity::Error));
    let expected_fragments = [
        "expected `end`",
        "unknown action `bogus_action`",
        "operator `+` requires",
    ];
    for (error, expected_fragment) in result.errors.iter().zip(expected_fragments) {
        assert_rendered_message(error, "error", expected_fragment);
    }
}

#[test]
fn check_team_rejects_malformed_requests_upfront() {
    let mut cases: Vec<(CheckTeamRequest, String)> = Vec::new();

    for numbers in [
        Vec::<u32>::new(),
        (1..=10).collect(),
        (1..=12).collect(),
        vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 10],
        vec![0, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12],
    ] {
        let request = CheckTeamRequest {
            preamble: String::new(),
            players: numbers.iter().copied().map(check_player).collect(),
        };
        cases.push((request, format!("roster {numbers:?}")));
    }

    let mut invalid_with_broken_preamble = valid_check_request();
    invalid_with_broken_preamble.preamble = "let s = \"unterminated".to_string();
    invalid_with_broken_preamble.players.pop();
    cases.push((
        invalid_with_broken_preamble,
        "invalid roster with broken preamble".to_string(),
    ));

    let service = checking_service();
    for (request, label) in cases {
        match check_team(&service, request) {
            Err(ServiceError::InvalidInput(message)) => {
                assert!(!message.is_empty(), "{label}: message must be non-empty");
            }
            other => panic!("{label}: expected InvalidInput, got {other:?}"),
        }
    }
}

#[test]
fn check_team_runs_off_the_async_runtime_thread() {
    let ran_during_check = Arc::new(AtomicBool::new(false));
    let stop = Arc::new(AtomicBool::new(false));
    let service = checking_service();
    let request = valid_check_request();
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

        let result = service.check_team(request).await;
        let heartbeat_ran = ran_during_check.load(Ordering::SeqCst);
        stop.store(true, Ordering::SeqCst);
        heartbeat.abort();
        (result, heartbeat_ran)
    });

    assert!(result.is_ok());
    assert!(
        heartbeat_ran,
        "check_team must not block the async runtime thread"
    );
}

#[test]
fn map_team_diagnostics_turns_roster_diagnostic_into_invalid_input() {
    let result = super::map_team_diagnostics(vec![TeamDiagnostic::Roster(RosterError::Empty)]);

    match result {
        Err(ServiceError::InvalidInput(message)) => {
            assert!(!message.is_empty(), "message must be non-empty");
        }
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}

#[test]
fn run_match_populates_target_cues_only_outside_setup() {
    let service = LocalSimulationService::with_config(
        teams_dir(),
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
