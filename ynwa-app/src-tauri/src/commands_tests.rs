use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use ynwa_app_service::{
    CheckDiagnostic, CheckDiagnosticLocation, CheckPlayerSource, CheckTeamRequest, CheckTeamResult,
    DiagnosticSeverity, HandlerId, PlayerHandlers, PlayerSkillsUpdate, PlayerStaticAttributes,
    ServiceError, SimulationRequest, SimulationService, SkillBudgetRules, TeamDetails, TeamPlayer,
    TeamService, TeamSummary, ALLOWED_SKILL_BUDGETS,
};
use ynwa_replay_format::{MatchReplay, ReplayHeader};

use tauri::Manager;

use crate::commands::{
    check_team, check_team_for_state, get_skill_budget_rules, get_skill_budget_rules_for_state,
    get_team, get_team_for_state, run_match, run_match_for_state, save_team, save_team_for_state,
    save_team_skills, save_team_skills_for_state,
};
use crate::config::AppState;
use crate::dto::{
    CheckDiagnosticDto, CheckDiagnosticLocationDto, CheckPlayerSourceDto, CheckTeamRequestDto,
    CheckTeamResultDto, DiagnosticSeverityDto, HandlerIdDto, PlayerHandlersDto,
    PlayerSkillsUpdateDto, PlayerStaticAttributesDto, RunMatchRequestDto, SaveTeamRequestDto,
    SaveTeamSkillsRequestDto, SkillBudgetRulesDto, SkillCostEntryDto, TeamDetailsDto,
    TeamPlayerDto,
};

type RecordedRequests = Arc<Mutex<Vec<(String, String)>>>;
type RecordedTeamIds = Arc<Mutex<Vec<String>>>;
type RecordedSavedTeams = Arc<Mutex<Vec<(String, TeamDetails)>>>;
type RecordedSavedSkills = Arc<Mutex<Vec<(String, Vec<PlayerSkillsUpdate>)>>>;
type RecordedCheckRequests = Arc<Mutex<Vec<CheckTeamRequest>>>;

#[derive(Clone)]
enum StubError {
    InvalidInput(String),
    Storage(String),
    Simulation(String),
    NotImplemented(String),
}

impl StubError {
    fn to_service_error(&self) -> ServiceError {
        match self {
            StubError::InvalidInput(message) => ServiceError::InvalidInput(message.clone()),
            StubError::Storage(message) => ServiceError::Storage(message.clone()),
            StubError::Simulation(message) => ServiceError::Simulation(message.clone()),
            StubError::NotImplemented(message) => ServiceError::NotImplemented(message.clone()),
        }
    }

    fn expected_code(&self) -> &'static str {
        match self {
            StubError::InvalidInput(_) => "INVALID_INPUT",
            StubError::Storage(_) => "STORAGE_ERROR",
            StubError::Simulation(_) => "SIMULATION_ERROR",
            StubError::NotImplemented(_) => "NOT_IMPLEMENTED",
        }
    }

    fn message(&self) -> &str {
        match self {
            StubError::InvalidInput(message)
            | StubError::Storage(message)
            | StubError::Simulation(message)
            | StubError::NotImplemented(message) => message,
        }
    }
}

struct NoTeams;

#[async_trait]
impl TeamService for NoTeams {
    async fn list_teams(&self) -> Result<Vec<TeamSummary>, ServiceError> {
        Ok(Vec::new())
    }

    async fn get_team(&self, _team_id: &str) -> Result<TeamDetails, ServiceError> {
        Err(ServiceError::NotImplemented("get_team".to_string()))
    }

    async fn save_team(&self, _team_id: &str, _team: TeamDetails) -> Result<(), ServiceError> {
        Err(ServiceError::NotImplemented("save_team".to_string()))
    }

    async fn get_skill_budget_rules(&self) -> Result<SkillBudgetRules, ServiceError> {
        Err(ServiceError::NotImplemented(
            "get_skill_budget_rules".to_string(),
        ))
    }

    async fn save_team_skills(
        &self,
        _team_id: &str,
        _players: Vec<PlayerSkillsUpdate>,
    ) -> Result<(), ServiceError> {
        Err(ServiceError::NotImplemented("save_team_skills".to_string()))
    }
}

struct NoSimulation;

#[async_trait]
impl SimulationService for NoSimulation {
    async fn run_match(&self, _request: SimulationRequest) -> Result<MatchReplay, ServiceError> {
        Err(ServiceError::NotImplemented("run_match".to_string()))
    }

    async fn check_team(
        &self,
        _request: CheckTeamRequest,
    ) -> Result<CheckTeamResult, ServiceError> {
        Err(ServiceError::NotImplemented("check_team".to_string()))
    }
}

struct StubTeamService {
    team: Option<TeamDetails>,
    error: Option<StubError>,
    rules: SkillBudgetRules,
    loaded_ids: RecordedTeamIds,
    saved: RecordedSavedTeams,
    saved_skills: RecordedSavedSkills,
}

fn team_stub(
    team: Option<TeamDetails>,
    error: Option<StubError>,
) -> (
    StubTeamService,
    RecordedTeamIds,
    RecordedSavedTeams,
    RecordedSavedSkills,
) {
    team_stub_with_rules(sample_rules(), team, error)
}

fn team_stub_with_rules(
    rules: SkillBudgetRules,
    team: Option<TeamDetails>,
    error: Option<StubError>,
) -> (
    StubTeamService,
    RecordedTeamIds,
    RecordedSavedTeams,
    RecordedSavedSkills,
) {
    let loaded_ids = Arc::new(Mutex::new(Vec::new()));
    let saved = Arc::new(Mutex::new(Vec::new()));
    let saved_skills = Arc::new(Mutex::new(Vec::new()));
    let service = StubTeamService {
        team,
        error,
        rules,
        loaded_ids: Arc::clone(&loaded_ids),
        saved: Arc::clone(&saved),
        saved_skills: Arc::clone(&saved_skills),
    };
    (service, loaded_ids, saved, saved_skills)
}

#[async_trait]
impl TeamService for StubTeamService {
    async fn list_teams(&self) -> Result<Vec<TeamSummary>, ServiceError> {
        Ok(Vec::new())
    }

    async fn get_team(&self, team_id: &str) -> Result<TeamDetails, ServiceError> {
        self.loaded_ids.lock().unwrap().push(team_id.to_string());
        if let Some(error) = &self.error {
            return Err(error.to_service_error());
        }
        Ok(self
            .team
            .clone()
            .expect("stub configured without error must have a team"))
    }

    async fn save_team(&self, team_id: &str, team: TeamDetails) -> Result<(), ServiceError> {
        self.saved.lock().unwrap().push((team_id.to_string(), team));
        if let Some(error) = &self.error {
            return Err(error.to_service_error());
        }
        Ok(())
    }

    async fn get_skill_budget_rules(&self) -> Result<SkillBudgetRules, ServiceError> {
        if let Some(error) = &self.error {
            return Err(error.to_service_error());
        }
        Ok(self.rules.clone())
    }

    async fn save_team_skills(
        &self,
        team_id: &str,
        players: Vec<PlayerSkillsUpdate>,
    ) -> Result<(), ServiceError> {
        self.saved_skills
            .lock()
            .unwrap()
            .push((team_id.to_string(), players));
        if let Some(error) = &self.error {
            return Err(error.to_service_error());
        }
        Ok(())
    }
}

struct StubSimulationService {
    replay: Option<MatchReplay>,
    error: Option<StubError>,
    requests: RecordedRequests,
    check_result: Option<CheckTeamResult>,
    check_requests: RecordedCheckRequests,
}

fn simulation_stub(
    replay: Option<MatchReplay>,
    error: Option<StubError>,
) -> (StubSimulationService, RecordedRequests) {
    let requests = Arc::new(Mutex::new(Vec::new()));
    let service = StubSimulationService {
        replay,
        error,
        requests: Arc::clone(&requests),
        check_result: None,
        check_requests: Arc::new(Mutex::new(Vec::new())),
    };
    (service, requests)
}

fn check_simulation_stub(
    check_result: Option<CheckTeamResult>,
    error: Option<StubError>,
) -> (StubSimulationService, RecordedCheckRequests) {
    let check_requests = Arc::new(Mutex::new(Vec::new()));
    let service = StubSimulationService {
        replay: None,
        error,
        requests: Arc::new(Mutex::new(Vec::new())),
        check_result,
        check_requests: Arc::clone(&check_requests),
    };
    (service, check_requests)
}

#[async_trait]
impl SimulationService for StubSimulationService {
    async fn run_match(&self, request: SimulationRequest) -> Result<MatchReplay, ServiceError> {
        self.requests
            .lock()
            .unwrap()
            .push((request.team_a_id, request.team_b_id));
        if let Some(error) = &self.error {
            return Err(error.to_service_error());
        }
        Ok(self
            .replay
            .clone()
            .expect("stub configured without error must have a replay"))
    }

    async fn check_team(&self, request: CheckTeamRequest) -> Result<CheckTeamResult, ServiceError> {
        self.check_requests.lock().unwrap().push(request);
        if let Some(error) = &self.error {
            return Err(error.to_service_error());
        }
        Ok(self
            .check_result
            .clone()
            .expect("stub configured without error must have a check result"))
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

fn sample_handlers() -> PlayerHandlers {
    PlayerHandlers {
        i_have_ball: "decision: shoot_to_goal".to_string(),
        ball_is_free: "decision: chase_ball".to_string(),
        team_has_ball: "decision: run_to attack_position".to_string(),
        opponent_has_ball: "decision: defend".to_string(),
        i_have_set_piece: "decision: pass_to teammate 9".to_string(),
        team_has_set_piece: "decision: run_to attack_position".to_string(),
        opponent_has_set_piece: "decision: defend".to_string(),
    }
}

fn sample_handlers_dto() -> PlayerHandlersDto {
    PlayerHandlersDto {
        i_have_ball: "decision: shoot_to_goal".to_string(),
        ball_is_free: "decision: chase_ball".to_string(),
        team_has_ball: "decision: run_to attack_position".to_string(),
        opponent_has_ball: "decision: defend".to_string(),
        i_have_set_piece: "decision: pass_to teammate 9".to_string(),
        team_has_set_piece: "decision: run_to attack_position".to_string(),
        opponent_has_set_piece: "decision: defend".to_string(),
    }
}

fn sample_static_attributes() -> PlayerStaticAttributes {
    PlayerStaticAttributes {
        reaction_rate: 80,
        speed_rate: 50,
        tackle_rate: 40,
        shot_power: 30,
        shot_accuracy: 20,
    }
}

fn sample_static_attributes_dto() -> PlayerStaticAttributesDto {
    PlayerStaticAttributesDto {
        reaction_rate: 80,
        speed_rate: 50,
        tackle_rate: 40,
        shot_power: 30,
        shot_accuracy: 20,
    }
}

fn sample_positions() -> HashMap<String, String> {
    HashMap::from([("basic".to_string(), "K1".to_string())])
}

fn sample_set_piece_positions() -> HashMap<String, String> {
    HashMap::from([("kick off own".to_string(), "on_ball".to_string())])
}

fn sample_rules() -> SkillBudgetRules {
    SkillBudgetRules {
        preset_budgets: ALLOWED_SKILL_BUDGETS.to_vec(),
        cost_table: (1..=10)
            .map(|step| ynwa_app_service::SkillCostEntry {
                value: step * 10,
                step_cost: step - 1,
                cumulative_cost: (step - 1) * step / 2,
            })
            .collect(),
    }
}

fn sample_team_details() -> TeamDetails {
    TeamDetails {
        team_id: "arsenal".to_string(),
        display_name: "Arsenal".to_string(),
        skill_budget: Some(500),
        preamble: "let x = 1".to_string(),
        players: vec![TeamPlayer {
            number: 1,
            name: "Keeper".to_string(),
            static_attributes: sample_static_attributes(),
            play_positions: sample_positions(),
            set_piece_positions: sample_set_piece_positions(),
            handlers: sample_handlers(),
        }],
    }
}

fn sample_team_dto() -> TeamDetailsDto {
    TeamDetailsDto {
        team_id: "arsenal".to_string(),
        display_name: "Arsenal".to_string(),
        skill_budget: Some(500),
        preamble: "let x = 1".to_string(),
        players: vec![TeamPlayerDto {
            number: 1,
            name: "Keeper".to_string(),
            static_attributes: sample_static_attributes_dto(),
            play_positions: sample_positions(),
            set_piece_positions: sample_set_piece_positions(),
            handlers: sample_handlers_dto(),
        }],
    }
}

fn sample_check_request() -> CheckTeamRequest {
    CheckTeamRequest {
        preamble: "let x = 1".to_string(),
        players: vec![CheckPlayerSource {
            number: 1,
            handlers: sample_handlers(),
        }],
    }
}

fn sample_check_request_dto() -> CheckTeamRequestDto {
    CheckTeamRequestDto {
        preamble: "let x = 1".to_string(),
        players: vec![CheckPlayerSourceDto {
            number: 1,
            handlers: sample_handlers_dto(),
        }],
    }
}

fn sample_check_result() -> CheckTeamResult {
    CheckTeamResult {
        errors: vec![CheckDiagnostic {
            location: CheckDiagnosticLocation::Preamble,
            severity: DiagnosticSeverity::Error,
            line: 2,
            col: 5,
            message: "error at 2:5: boom".to_string(),
        }],
        warnings: vec![CheckDiagnostic {
            location: CheckDiagnosticLocation::Handler {
                player: 1,
                handler: HandlerId::BallIsFree,
            },
            severity: DiagnosticSeverity::Warning,
            line: 1,
            col: 1,
            message: "warning at 1:1: unused".to_string(),
        }],
    }
}

fn expected_check_result_dto() -> CheckTeamResultDto {
    CheckTeamResultDto {
        errors: vec![CheckDiagnosticDto {
            location: CheckDiagnosticLocationDto::Preamble,
            severity: DiagnosticSeverityDto::Error,
            line: 2,
            col: 5,
            message: "error at 2:5: boom".to_string(),
        }],
        warnings: vec![CheckDiagnosticDto {
            location: CheckDiagnosticLocationDto::Handler {
                player: 1,
                handler: HandlerIdDto::BallIsFree,
            },
            severity: DiagnosticSeverityDto::Warning,
            line: 1,
            col: 1,
            message: "warning at 1:1: unused".to_string(),
        }],
    }
}

fn state_with(service: StubSimulationService) -> (AppState, RecordedRequests) {
    let requests = Arc::clone(&service.requests);
    let state = AppState {
        team_service: Arc::new(NoTeams),
        simulation_service: Arc::new(service),
    };
    (state, requests)
}

fn request() -> RunMatchRequestDto {
    RunMatchRequestDto {
        team_a_id: "arsenal".to_string(),
        team_b_id: "chelsea".to_string(),
    }
}

fn save_request() -> SaveTeamRequestDto {
    SaveTeamRequestDto {
        team_id: "arsenal".to_string(),
        team: sample_team_dto(),
    }
}

fn sample_skill_updates() -> Vec<PlayerSkillsUpdateDto> {
    vec![PlayerSkillsUpdateDto {
        number: 1,
        static_attributes: sample_static_attributes_dto(),
    }]
}

fn save_skills_request() -> SaveTeamSkillsRequestDto {
    SaveTeamSkillsRequestDto {
        team_id: "arsenal".to_string(),
        players: sample_skill_updates(),
    }
}

fn assert_api_error(error: crate::dto::ApiErrorDto, expected_code: &str, expected_message: &str) {
    assert_eq!(
        serde_json::to_value(&error).unwrap(),
        serde_json::json!({
            "code": expected_code,
            "message": expected_message,
        })
    );
}

#[test]
fn run_match_delegates_request_and_returns_replay() {
    let replay = sample_replay();
    let (state, requests) = state_with(simulation_stub(Some(replay.clone()), None).0);

    let result = tauri::async_runtime::block_on(run_match_for_state(&state, request()));

    assert_eq!(result.unwrap(), replay);
    assert_eq!(
        *requests.lock().unwrap(),
        vec![("arsenal".to_string(), "chelsea".to_string())]
    );
}

#[test]
fn run_match_maps_simulation_failure_to_api_error() {
    let (state, _) = state_with(
        simulation_stub(
            None,
            Some(StubError::Simulation("team compilation failed".to_string())),
        )
        .0,
    );

    let result = tauri::async_runtime::block_on(run_match_for_state(&state, request()));

    let error = result.expect_err("simulation failure must map to ApiErrorDto");
    assert_api_error(error, "SIMULATION_ERROR", "team compilation failed");
}

#[test]
fn run_match_maps_storage_failure_to_api_error() {
    let (state, _) =
        state_with(simulation_stub(None, Some(StubError::Storage("disk full".to_string()))).0);

    let result = tauri::async_runtime::block_on(run_match_for_state(&state, request()));

    let error = result.expect_err("storage failure must map to ApiErrorDto");
    assert_api_error(error, "STORAGE_ERROR", "disk full");
}

#[test]
fn run_match_command_delegates_through_tauri_state() {
    let replay = sample_replay();
    let (service, requests) = simulation_stub(Some(replay.clone()), None);
    let app = tauri::test::mock_app();
    app.manage(AppState {
        team_service: Arc::new(NoTeams),
        simulation_service: Arc::new(service),
    });

    let result = tauri::async_runtime::block_on(run_match(request(), app.state::<AppState>()));

    assert_eq!(result.unwrap(), replay);
    assert_eq!(
        *requests.lock().unwrap(),
        vec![("arsenal".to_string(), "chelsea".to_string())]
    );
}

#[test]
fn get_team_delegates_team_id_and_returns_dto() {
    let (team_service, loaded_ids, _saved, _saved_skills) = team_stub(Some(sample_team_details()), None);
    let state = AppState {
        team_service: Arc::new(team_service),
        simulation_service: Arc::new(NoSimulation),
    };

    let result =
        tauri::async_runtime::block_on(get_team_for_state(&state, "arsenal".to_string())).unwrap();

    assert_eq!(
        serde_json::to_value(&result).unwrap(),
        serde_json::to_value(sample_team_dto()).unwrap()
    );
    assert_eq!(*loaded_ids.lock().unwrap(), vec!["arsenal".to_string()]);
}

#[test]
fn save_team_delegates_request_and_saves_team() {
    let (team_service, _loaded_ids, saved, _saved_skills) = team_stub(None, None);
    let state = AppState {
        team_service: Arc::new(team_service),
        simulation_service: Arc::new(NoSimulation),
    };

    tauri::async_runtime::block_on(save_team_for_state(&state, save_request())).unwrap();

    let saved = saved.lock().unwrap();
    assert_eq!(saved.len(), 1);
    assert_eq!(saved[0].0, "arsenal");
    assert_eq!(saved[0].1, sample_team_details());
}

#[test]
fn check_team_delegates_request_and_returns_dto() {
    let (simulation_service, check_requests) =
        check_simulation_stub(Some(sample_check_result()), None);
    let state = AppState {
        team_service: Arc::new(NoTeams),
        simulation_service: Arc::new(simulation_service),
    };

    let result =
        tauri::async_runtime::block_on(check_team_for_state(&state, sample_check_request_dto()))
            .unwrap();

    assert_eq!(
        serde_json::to_value(&result).unwrap(),
        serde_json::to_value(expected_check_result_dto()).unwrap()
    );
    assert_eq!(
        *check_requests.lock().unwrap(),
        vec![sample_check_request()]
    );
}

#[test]
fn maps_all_service_errors_to_api_errors_through_commands() {
    let cases = [
        StubError::InvalidInput("bad payload".to_string()),
        StubError::Storage("disk full".to_string()),
        StubError::Simulation("bad team".to_string()),
        StubError::NotImplemented("later".to_string()),
    ];

    for error in cases {
        let expected_code = error.expected_code();
        let expected_message = error.message().to_string();

        let (team_service, _, _, _) = team_stub(None, Some(error.clone()));
        let team_state = AppState {
            team_service: Arc::new(team_service),
            simulation_service: Arc::new(NoSimulation),
        };
        let get_error =
            tauri::async_runtime::block_on(get_team_for_state(&team_state, "arsenal".to_string()))
                .expect_err("get_team must fail");
        assert_api_error(get_error, expected_code, &expected_message);

        let (team_service, _, _, _) = team_stub(None, Some(error.clone()));
        let save_state = AppState {
            team_service: Arc::new(team_service),
            simulation_service: Arc::new(NoSimulation),
        };
        let save_error =
            tauri::async_runtime::block_on(save_team_for_state(&save_state, save_request()))
                .expect_err("save_team must fail");
        assert_api_error(save_error, expected_code, &expected_message);

        let (team_service, _, _, _) = team_stub(None, Some(error.clone()));
        let rules_state = AppState {
            team_service: Arc::new(team_service),
            simulation_service: Arc::new(NoSimulation),
        };
        let rules_error = tauri::async_runtime::block_on(get_skill_budget_rules_for_state(
            &rules_state,
        ))
        .expect_err("get_skill_budget_rules must fail");
        assert_api_error(rules_error, expected_code, &expected_message);

        let (team_service, _, _, _) = team_stub(None, Some(error.clone()));
        let skills_state = AppState {
            team_service: Arc::new(team_service),
            simulation_service: Arc::new(NoSimulation),
        };
        let skills_error = tauri::async_runtime::block_on(save_team_skills_for_state(
            &skills_state,
            save_skills_request(),
        ))
        .expect_err("save_team_skills must fail");
        assert_api_error(skills_error, expected_code, &expected_message);

        let (simulation_service, _) = check_simulation_stub(None, Some(error.clone()));
        let check_state = AppState {
            team_service: Arc::new(NoTeams),
            simulation_service: Arc::new(simulation_service),
        };
        let check_error = tauri::async_runtime::block_on(check_team_for_state(
            &check_state,
            sample_check_request_dto(),
        ))
        .expect_err("check_team must fail");
        assert_api_error(check_error, expected_code, &expected_message);
    }
}

#[test]
fn editor_commands_delegate_through_tauri_state() {
    let (team_service, loaded_ids, saved, saved_skills) = team_stub(Some(sample_team_details()), None);
    let (simulation_service, check_requests) =
        check_simulation_stub(Some(sample_check_result()), None);
    let app = tauri::test::mock_app();
    app.manage(AppState {
        team_service: Arc::new(team_service),
        simulation_service: Arc::new(simulation_service),
    });

    let team_result =
        tauri::async_runtime::block_on(get_team("arsenal".to_string(), app.state::<AppState>()))
            .unwrap();
    assert_eq!(
        serde_json::to_value(team_result).unwrap(),
        serde_json::to_value(sample_team_dto()).unwrap()
    );

    tauri::async_runtime::block_on(save_team(save_request(), app.state::<AppState>())).unwrap();

    let check_result = tauri::async_runtime::block_on(check_team(
        sample_check_request_dto(),
        app.state::<AppState>(),
    ))
    .unwrap();
    assert_eq!(
        serde_json::to_value(check_result).unwrap(),
        serde_json::to_value(expected_check_result_dto()).unwrap()
    );

    let rules_result =
        tauri::async_runtime::block_on(get_skill_budget_rules(app.state::<AppState>())).unwrap();
    assert_eq!(
        serde_json::to_value(rules_result).unwrap(),
        serde_json::to_value(SkillBudgetRulesDto::from(sample_rules())).unwrap()
    );

    tauri::async_runtime::block_on(save_team_skills(
        save_skills_request(),
        app.state::<AppState>(),
    ))
    .unwrap();

    assert_eq!(*loaded_ids.lock().unwrap(), vec!["arsenal".to_string()]);
    assert_eq!(saved.lock().unwrap().len(), 1);
    assert_eq!(
        *saved_skills.lock().unwrap(),
        vec![(
            "arsenal".to_string(),
            vec![PlayerSkillsUpdate {
                number: 1,
                static_attributes: sample_static_attributes(),
            }],
        )]
    );
    assert_eq!(
        *check_requests.lock().unwrap(),
        vec![sample_check_request()]
    );
}

#[test]
fn get_skill_budget_rules_delegates_and_returns_serialized_dto() {
    let (team_service, _loaded_ids, _saved, _saved_skills) =
        team_stub_with_rules(sample_rules(), None, None);
    let state = AppState {
        team_service: Arc::new(team_service),
        simulation_service: Arc::new(NoSimulation),
    };

    let result =
        tauri::async_runtime::block_on(get_skill_budget_rules_for_state(&state)).unwrap();

    assert_eq!(
        serde_json::to_value(&result).unwrap(),
        serde_json::to_value(SkillBudgetRulesDto::from(sample_rules())).unwrap()
    );
    assert_eq!(result.cost_table.len(), 10);
}

#[test]
fn save_team_skills_delegates_team_id_and_updates() {
    let (team_service, _loaded_ids, _saved, saved_skills) = team_stub(None, None);
    let state = AppState {
        team_service: Arc::new(team_service),
        simulation_service: Arc::new(NoSimulation),
    };

    tauri::async_runtime::block_on(save_team_skills_for_state(&state, save_skills_request()))
        .unwrap();

    let saved_skills = saved_skills.lock().unwrap();
    assert_eq!(saved_skills.len(), 1);
    assert_eq!(saved_skills[0].0, "arsenal");
    assert_eq!(
        saved_skills[0].1,
        vec![PlayerSkillsUpdate {
            number: 1,
            static_attributes: sample_static_attributes(),
        }]
    );
}
