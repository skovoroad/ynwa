use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use ynwa_app_service::{
    ServiceError, SimulationRequest, SimulationService, TeamService, TeamSummary,
};
use ynwa_replay_format::{MatchReplay, ReplayHeader};

use tauri::Manager;

use crate::commands::{run_match, run_match_for_state};
use crate::config::AppState;
use crate::dto::RunMatchRequestDto;

type RecordedRequests = Arc<Mutex<Vec<(String, String)>>>;

struct NoTeams;

#[async_trait]
impl TeamService for NoTeams {
    async fn list_teams(&self) -> Result<Vec<TeamSummary>, ServiceError> {
        Ok(Vec::new())
    }
}

enum StubError {
    Simulation(String),
    Storage(String),
}

struct StubSimulationService {
    replay: Option<MatchReplay>,
    error: Option<StubError>,
    requests: RecordedRequests,
}

#[async_trait]
impl SimulationService for StubSimulationService {
    async fn run_match(&self, request: SimulationRequest) -> Result<MatchReplay, ServiceError> {
        self.requests
            .lock()
            .unwrap()
            .push((request.team_a_id, request.team_b_id));
        match &self.error {
            Some(StubError::Simulation(message)) => {
                return Err(ServiceError::Simulation(message.clone()));
            }
            Some(StubError::Storage(message)) => {
                return Err(ServiceError::Storage(message.clone()));
            }
            None => {}
        }
        Ok(self
            .replay
            .clone()
            .expect("stub configured without error must have a replay"))
    }
}

fn sample_replay() -> MatchReplay {
    MatchReplay {
        header: ReplayHeader {
            width_cm: 6800,
            length_cm: 10500,
            sample_rate_hz: 20,
            duration_ms: 0,
            teams: Vec::new(),
            players: Vec::new(),
            zones: Vec::new(),
        },
        frames: Vec::new(),
        events: Vec::new(),
    }
}

fn state_with(service: StubSimulationService) -> (AppState, RecordedRequests) {
    let requests = Arc::new(Mutex::new(Vec::new()));
    let state = AppState {
        team_service: Arc::new(NoTeams),
        simulation_service: Arc::new(StubSimulationService {
            requests: Arc::clone(&requests),
            ..service
        }),
    };
    (state, requests)
}

fn request() -> RunMatchRequestDto {
    RunMatchRequestDto {
        team_a_id: "arsenal".to_string(),
        team_b_id: "chelsea".to_string(),
    }
}

#[test]
fn run_match_delegates_request_and_returns_replay() {
    let replay = sample_replay();
    let (state, requests) = state_with(StubSimulationService {
        replay: Some(replay.clone()),
        error: None,
        requests: Arc::new(Mutex::new(Vec::new())),
    });

    let result = tauri::async_runtime::block_on(run_match_for_state(&state, request()));

    assert_eq!(result.unwrap(), replay);
    assert_eq!(
        *requests.lock().unwrap(),
        vec![("arsenal".to_string(), "chelsea".to_string())]
    );
}

#[test]
fn run_match_maps_simulation_failure_to_api_error() {
    let (state, _) = state_with(StubSimulationService {
        replay: None,
        error: Some(StubError::Simulation("team compilation failed".to_string())),
        requests: Arc::new(Mutex::new(Vec::new())),
    });

    let result = tauri::async_runtime::block_on(run_match_for_state(&state, request()));

    let error = result.expect_err("simulation failure must map to ApiErrorDto");
    assert_eq!(
        serde_json::to_value(&error).unwrap(),
        serde_json::json!({
            "code": "SIMULATION_ERROR",
            "message": "team compilation failed"
        })
    );
}

#[test]
fn run_match_maps_storage_failure_to_api_error() {
    let (state, _) = state_with(StubSimulationService {
        replay: None,
        error: Some(StubError::Storage("disk full".to_string())),
        requests: Arc::new(Mutex::new(Vec::new())),
    });

    let result = tauri::async_runtime::block_on(run_match_for_state(&state, request()));

    let error = result.expect_err("storage failure must map to ApiErrorDto");
    assert_eq!(
        serde_json::to_value(&error).unwrap(),
        serde_json::json!({
            "code": "STORAGE_ERROR",
            "message": "disk full"
        })
    );
}

#[test]
fn run_match_command_delegates_through_tauri_state() {
    let replay = sample_replay();
    let requests: RecordedRequests = Arc::new(Mutex::new(Vec::new()));
    let app = tauri::test::mock_app();
    app.manage(AppState {
        team_service: Arc::new(NoTeams),
        simulation_service: Arc::new(StubSimulationService {
            replay: Some(replay.clone()),
            error: None,
            requests: Arc::clone(&requests),
        }),
    });

    let result = tauri::async_runtime::block_on(run_match(request(), app.state::<AppState>()));

    assert_eq!(result.unwrap(), replay);
    assert_eq!(
        *requests.lock().unwrap(),
        vec![("arsenal".to_string(), "chelsea".to_string())]
    );
}
