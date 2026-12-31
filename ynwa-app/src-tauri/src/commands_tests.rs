use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use tauri::Manager;
use ynwa_app_service::{
    CheckTaskCodeRequest, CheckTaskCodeResult, CheckTemplateRequest, CheckTemplateResult,
    CodeDiagnostic, DiagnosticSeverity, PlayerStaticAttributes, PlayerTasks, SaveTemplateRequest,
    ServiceError, SimulationRequest, SimulationService, SkillBudgetRules, Task, TaskGroup,
    TaskTemplate, TaskTemplateService, TeamDetails, TeamPlayer, TeamService, TeamSummary,
    ALLOWED_SKILL_BUDGETS,
};
use ynwa_replay_format::{MatchReplay, ReplayHeader};

use crate::commands::{
    check_task_code, check_task_code_for_state, check_template, check_template_for_state,
    get_skill_budget_rules, get_skill_budget_rules_for_state, get_team, get_team_for_state,
    list_templates, list_templates_for_state, run_match, run_match_for_state, save_team,
    save_team_for_state, save_template, save_template_for_state,
};
use crate::config::AppState;
use crate::dto::{
    CheckTaskCodeRequestDto, CheckTaskCodeResultDto, CheckTemplateRequestDto,
    CheckTemplateResultDto, CodeDiagnosticDto, DiagnosticSeverityDto, PlayerStaticAttributesDto,
    PlayerTasksDto, RunMatchRequestDto, SaveTeamRequestDto, SaveTemplateRequestDto,
    SkillBudgetRulesDto, TaskDto, TaskGroupDto, TaskTemplateDto, TeamDetailsDto, TeamPlayerDto,
};

type RecordedRequests = Arc<Mutex<Vec<(String, String)>>>;
type RecordedTeamIds = Arc<Mutex<Vec<String>>>;
type RecordedSavedTeams = Arc<Mutex<Vec<(String, TeamDetails)>>>;
type RecordedCheckRequests = Arc<Mutex<Vec<CheckTaskCodeRequest>>>;
type RecordedTemplateChecks = Arc<Mutex<Vec<CheckTemplateRequest>>>;
type RecordedTemplateSaves = Arc<Mutex<Vec<SaveTemplateRequest>>>;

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
}

struct NoTemplates;

#[async_trait]
impl TaskTemplateService for NoTemplates {
    async fn list_templates(&self) -> Result<Vec<TaskTemplate>, ServiceError> {
        Ok(Vec::new())
    }

    async fn check_template(
        &self,
        _request: CheckTemplateRequest,
    ) -> Result<CheckTemplateResult, ServiceError> {
        Err(ServiceError::NotImplemented("check_template".to_string()))
    }

    async fn save_template(
        &self,
        _request: SaveTemplateRequest,
    ) -> Result<TaskTemplate, ServiceError> {
        Err(ServiceError::NotImplemented("save_template".to_string()))
    }
}

struct NoSimulation;

#[async_trait]
impl SimulationService for NoSimulation {
    async fn run_match(&self, _request: SimulationRequest) -> Result<MatchReplay, ServiceError> {
        Err(ServiceError::NotImplemented("run_match".to_string()))
    }

    async fn check_task_code(
        &self,
        _request: CheckTaskCodeRequest,
    ) -> Result<CheckTaskCodeResult, ServiceError> {
        Err(ServiceError::NotImplemented("check_task_code".to_string()))
    }
}

struct StubTeamService {
    team: Option<TeamDetails>,
    error: Option<StubError>,
    rules: SkillBudgetRules,
    loaded_ids: RecordedTeamIds,
    saved: RecordedSavedTeams,
}

fn team_stub(
    team: Option<TeamDetails>,
    error: Option<StubError>,
) -> (StubTeamService, RecordedTeamIds, RecordedSavedTeams) {
    let loaded_ids = Arc::new(Mutex::new(Vec::new()));
    let saved = Arc::new(Mutex::new(Vec::new()));
    let service = StubTeamService {
        team,
        error,
        rules: sample_rules(),
        loaded_ids: Arc::clone(&loaded_ids),
        saved: Arc::clone(&saved),
    };
    (service, loaded_ids, saved)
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
}

struct StubTemplateService {
    templates: Vec<TaskTemplate>,
    error: Option<StubError>,
    check_result: Option<CheckTemplateResult>,
    save_result: Option<TaskTemplate>,
    check_requests: RecordedTemplateChecks,
    save_requests: RecordedTemplateSaves,
}

fn template_stub(templates: Vec<TaskTemplate>, error: Option<StubError>) -> StubTemplateService {
    template_stub_with(templates, error, None, None).0
}

fn template_stub_with(
    templates: Vec<TaskTemplate>,
    error: Option<StubError>,
    check_result: Option<CheckTemplateResult>,
    save_result: Option<TaskTemplate>,
) -> (
    StubTemplateService,
    RecordedTemplateChecks,
    RecordedTemplateSaves,
) {
    let check_requests = Arc::new(Mutex::new(Vec::new()));
    let save_requests = Arc::new(Mutex::new(Vec::new()));
    let service = StubTemplateService {
        templates,
        error,
        check_result,
        save_result,
        check_requests: Arc::clone(&check_requests),
        save_requests: Arc::clone(&save_requests),
    };
    (service, check_requests, save_requests)
}

#[async_trait]
impl TaskTemplateService for StubTemplateService {
    async fn list_templates(&self) -> Result<Vec<TaskTemplate>, ServiceError> {
        if let Some(error) = &self.error {
            return Err(error.to_service_error());
        }
        Ok(self.templates.clone())
    }

    async fn check_template(
        &self,
        request: CheckTemplateRequest,
    ) -> Result<CheckTemplateResult, ServiceError> {
        self.check_requests.lock().unwrap().push(request);
        if let Some(error) = &self.error {
            return Err(error.to_service_error());
        }
        Ok(self
            .check_result
            .clone()
            .expect("stub configured without error must have a check result"))
    }

    async fn save_template(
        &self,
        request: SaveTemplateRequest,
    ) -> Result<TaskTemplate, ServiceError> {
        self.save_requests.lock().unwrap().push(request);
        if let Some(error) = &self.error {
            return Err(error.to_service_error());
        }
        Ok(self
            .save_result
            .clone()
            .expect("stub configured without error must have a save result"))
    }
}

struct StubSimulationService {
    replay: Option<MatchReplay>,
    error: Option<StubError>,
    requests: RecordedRequests,
    check_result: Option<CheckTaskCodeResult>,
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
    check_result: Option<CheckTaskCodeResult>,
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

    async fn check_task_code(
        &self,
        request: CheckTaskCodeRequest,
    ) -> Result<CheckTaskCodeResult, ServiceError> {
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

fn sample_tasks() -> PlayerTasks {
    PlayerTasks {
        i_have_ball: Task::Templated {
            template_id: "press_or_attack".to_string(),
            params: BTreeMap::from([("press_count".to_string(), "5".to_string())]),
        },
        ball_is_free: Task::InlineCode {
            code: "decision: stop".to_string(),
        },
        team_has_ball: Task::Templated {
            template_id: "run_to_attack".to_string(),
            params: BTreeMap::new(),
        },
        opponent_has_ball: Task::Templated {
            template_id: "press_or_defend".to_string(),
            params: BTreeMap::new(),
        },
        i_have_set_piece: Task::Templated {
            template_id: "set_piece_default_kick".to_string(),
            params: BTreeMap::new(),
        },
        team_has_set_piece: Task::InlineCode {
            code: "decision: stop".to_string(),
        },
        opponent_has_set_piece: Task::InlineCode {
            code: "decision: stop".to_string(),
        },
    }
}

fn sample_tasks_dto() -> PlayerTasksDto {
    PlayerTasksDto {
        i_have_ball: TaskDto::Template {
            template_id: "press_or_attack".to_string(),
            params: BTreeMap::from([("press_count".to_string(), "5".to_string())]),
        },
        ball_is_free: TaskDto::Code {
            code: "decision: stop".to_string(),
        },
        team_has_ball: TaskDto::Template {
            template_id: "run_to_attack".to_string(),
            params: BTreeMap::new(),
        },
        opponent_has_ball: TaskDto::Template {
            template_id: "press_or_defend".to_string(),
            params: BTreeMap::new(),
        },
        i_have_set_piece: TaskDto::Template {
            template_id: "set_piece_default_kick".to_string(),
            params: BTreeMap::new(),
        },
        team_has_set_piece: TaskDto::Code {
            code: "decision: stop".to_string(),
        },
        opponent_has_set_piece: TaskDto::Code {
            code: "decision: stop".to_string(),
        },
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
        players: vec![TeamPlayer {
            number: 1,
            name: "Keeper".to_string(),
            static_attributes: sample_static_attributes(),
            play_positions: sample_positions(),
            set_piece_positions: sample_set_piece_positions(),
            tasks: sample_tasks(),
        }],
    }
}

fn sample_team_dto() -> TeamDetailsDto {
    TeamDetailsDto {
        team_id: "arsenal".to_string(),
        display_name: "Arsenal".to_string(),
        skill_budget: Some(500),
        players: vec![TeamPlayerDto {
            number: 1,
            name: "Keeper".to_string(),
            static_attributes: sample_static_attributes_dto(),
            play_positions: sample_positions(),
            set_piece_positions: sample_set_piece_positions(),
            tasks: sample_tasks_dto(),
        }],
    }
}

fn sample_templates() -> Vec<TaskTemplate> {
    vec![
        TaskTemplate {
            id: "press_or_attack".to_string(),
            name: "Press or attack".to_string(),
            group: TaskGroup::Play,
            description: "Description".to_string(),
            code: "decision: chase_ball".to_string(),
        },
        TaskTemplate {
            id: "set_piece_default_kick".to_string(),
            name: "Set piece default kick".to_string(),
            group: TaskGroup::SetPiece,
            description: "Set piece".to_string(),
            code: "decision: default_set_piece_kick".to_string(),
        },
    ]
}

fn sample_templates_dto() -> Vec<TaskTemplateDto> {
    vec![
        TaskTemplateDto {
            id: "press_or_attack".to_string(),
            name: "Press or attack".to_string(),
            group: TaskGroupDto::Play,
            description: "Description".to_string(),
            code: "decision: chase_ball".to_string(),
        },
        TaskTemplateDto {
            id: "set_piece_default_kick".to_string(),
            name: "Set piece default kick".to_string(),
            group: TaskGroupDto::SetPiece,
            description: "Set piece".to_string(),
            code: "decision: default_set_piece_kick".to_string(),
        },
    ]
}

fn sample_check_request() -> CheckTaskCodeRequest {
    CheckTaskCodeRequest {
        code: "decision: stop".to_string(),
        player_number: Some(3),
    }
}

fn sample_check_request_dto() -> CheckTaskCodeRequestDto {
    CheckTaskCodeRequestDto {
        code: "decision: stop".to_string(),
        player_number: Some(3),
    }
}

fn sample_check_result() -> CheckTaskCodeResult {
    CheckTaskCodeResult {
        errors: vec![CodeDiagnostic {
            severity: DiagnosticSeverity::Error,
            line: 2,
            col: 5,
            message: "error at 2:5: boom".to_string(),
        }],
        warnings: vec![CodeDiagnostic {
            severity: DiagnosticSeverity::Warning,
            line: 1,
            col: 1,
            message: "warning at 1:1: unused".to_string(),
        }],
    }
}

fn expected_check_result_dto() -> CheckTaskCodeResultDto {
    CheckTaskCodeResultDto {
        errors: vec![CodeDiagnosticDto {
            severity: DiagnosticSeverityDto::Error,
            line: 2,
            col: 5,
            message: "error at 2:5: boom".to_string(),
        }],
        warnings: vec![CodeDiagnosticDto {
            severity: DiagnosticSeverityDto::Warning,
            line: 1,
            col: 1,
            message: "warning at 1:1: unused".to_string(),
        }],
    }
}

fn sample_template_check_request() -> CheckTemplateRequest {
    CheckTemplateRequest {
        description: "Press within {let press_count = 3}.".to_string(),
        code: "decision: chase_ball".to_string(),
    }
}

fn sample_template_check_request_dto() -> CheckTemplateRequestDto {
    CheckTemplateRequestDto {
        description: "Press within {let press_count = 3}.".to_string(),
        code: "decision: chase_ball".to_string(),
    }
}

fn sample_template_check_result() -> CheckTemplateResult {
    CheckTemplateResult {
        errors: vec![CodeDiagnostic {
            severity: DiagnosticSeverity::Error,
            line: 0,
            col: 0,
            message: "error at 0:0: boom".to_string(),
        }],
        warnings: vec![CodeDiagnostic {
            severity: DiagnosticSeverity::Warning,
            line: 1,
            col: 5,
            message: "warning at 1:5: unused".to_string(),
        }],
    }
}

fn expected_template_check_result_dto() -> CheckTemplateResultDto {
    CheckTemplateResultDto {
        errors: vec![CodeDiagnosticDto {
            severity: DiagnosticSeverityDto::Error,
            line: 0,
            col: 0,
            message: "error at 0:0: boom".to_string(),
        }],
        warnings: vec![CodeDiagnosticDto {
            severity: DiagnosticSeverityDto::Warning,
            line: 1,
            col: 5,
            message: "warning at 1:5: unused".to_string(),
        }],
    }
}

fn sample_template_save_request() -> SaveTemplateRequest {
    SaveTemplateRequest {
        id: Some("press_or_attack".to_string()),
        name: "Press or attack".to_string(),
        group: TaskGroup::SetPiece,
        description: "Description".to_string(),
        code: "decision: chase_ball".to_string(),
    }
}

fn sample_template_save_request_dto() -> SaveTemplateRequestDto {
    SaveTemplateRequestDto {
        id: Some("press_or_attack".to_string()),
        name: "Press or attack".to_string(),
        group: TaskGroupDto::SetPiece,
        description: "Description".to_string(),
        code: "decision: chase_ball".to_string(),
    }
}

fn state_with(
    team_service: Arc<dyn TeamService>,
    template_service: Arc<dyn TaskTemplateService>,
    simulation_service: Arc<dyn SimulationService>,
) -> AppState {
    AppState {
        team_service,
        template_service,
        simulation_service,
    }
}

fn default_state(
    team_service: Arc<dyn TeamService>,
    simulation_service: Arc<dyn SimulationService>,
) -> AppState {
    state_with(team_service, Arc::new(NoTemplates), simulation_service)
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
    let (service, requests) = simulation_stub(Some(replay.clone()), None);
    let state = default_state(Arc::new(NoTeams), Arc::new(service));

    let result = tauri::async_runtime::block_on(run_match_for_state(&state, request()));

    assert_eq!(result.unwrap(), replay);
    assert_eq!(
        *requests.lock().unwrap(),
        vec![("arsenal".to_string(), "chelsea".to_string())]
    );
}

#[test]
fn run_match_maps_errors_to_api_error() {
    let cases = [
        (
            StubError::Simulation("team compilation failed".to_string()),
            "SIMULATION_ERROR",
            "team compilation failed",
        ),
        (
            StubError::Storage("disk full".to_string()),
            "STORAGE_ERROR",
            "disk full",
        ),
    ];

    for (error, expected_code, expected_message) in cases {
        let (service, _) = simulation_stub(None, Some(error));
        let state = default_state(Arc::new(NoTeams), Arc::new(service));
        let api_error = tauri::async_runtime::block_on(run_match_for_state(&state, request()))
            .expect_err("simulation failure must map to ApiErrorDto");
        assert_api_error(api_error, expected_code, expected_message);
    }
}

#[test]
fn run_match_command_delegates_through_tauri_state() {
    let replay = sample_replay();
    let (service, requests) = simulation_stub(Some(replay.clone()), None);
    let app = tauri::test::mock_app();
    app.manage(default_state(Arc::new(NoTeams), Arc::new(service)));

    let result = tauri::async_runtime::block_on(run_match(request(), app.state::<AppState>()));

    assert_eq!(result.unwrap(), replay);
    assert_eq!(
        *requests.lock().unwrap(),
        vec![("arsenal".to_string(), "chelsea".to_string())]
    );
}

#[test]
fn get_team_delegates_team_id_and_returns_dto() {
    let (team_service, loaded_ids, _saved) = team_stub(Some(sample_team_details()), None);
    let state = default_state(Arc::new(team_service), Arc::new(NoSimulation));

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
    let (team_service, _loaded_ids, saved) = team_stub(None, None);
    let state = default_state(Arc::new(team_service), Arc::new(NoSimulation));

    tauri::async_runtime::block_on(save_team_for_state(&state, save_request())).unwrap();

    let saved = saved.lock().unwrap();
    assert_eq!(saved.len(), 1);
    assert_eq!(saved[0].0, "arsenal");
    assert_eq!(saved[0].1, sample_team_details());
}

#[test]
fn list_templates_delegates_and_returns_serialized_dtos() {
    let state = state_with(
        Arc::new(NoTeams),
        Arc::new(template_stub(sample_templates(), None)),
        Arc::new(NoSimulation),
    );

    let result = tauri::async_runtime::block_on(list_templates_for_state(&state)).unwrap();

    assert_eq!(
        serde_json::to_value(&result).unwrap(),
        serde_json::to_value(sample_templates_dto()).unwrap()
    );
}

#[test]
fn list_templates_maps_storage_failure_to_api_error() {
    let state = state_with(
        Arc::new(NoTeams),
        Arc::new(template_stub(
            Vec::new(),
            Some(StubError::Storage("templates missing".to_string())),
        )),
        Arc::new(NoSimulation),
    );

    let error = tauri::async_runtime::block_on(list_templates_for_state(&state))
        .expect_err("template failure must map to ApiErrorDto");
    assert_api_error(error, "STORAGE_ERROR", "templates missing");
}

#[test]
fn check_task_code_delegates_request_and_returns_dto() {
    let (simulation_service, check_requests) =
        check_simulation_stub(Some(sample_check_result()), None);
    let state = default_state(Arc::new(NoTeams), Arc::new(simulation_service));

    let result = tauri::async_runtime::block_on(check_task_code_for_state(
        &state,
        sample_check_request_dto(),
    ))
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

        let (team_service, _, _) = team_stub(None, Some(error.clone()));
        let team_state = default_state(Arc::new(team_service), Arc::new(NoSimulation));
        let get_error =
            tauri::async_runtime::block_on(get_team_for_state(&team_state, "arsenal".to_string()))
                .expect_err("get_team must fail");
        assert_api_error(get_error, expected_code, &expected_message);

        let (team_service, _, _) = team_stub(None, Some(error.clone()));
        let save_state = default_state(Arc::new(team_service), Arc::new(NoSimulation));
        let save_error =
            tauri::async_runtime::block_on(save_team_for_state(&save_state, save_request()))
                .expect_err("save_team must fail");
        assert_api_error(save_error, expected_code, &expected_message);

        let (team_service, _, _) = team_stub(None, Some(error.clone()));
        let rules_state = default_state(Arc::new(team_service), Arc::new(NoSimulation));
        let rules_error =
            tauri::async_runtime::block_on(get_skill_budget_rules_for_state(&rules_state))
                .expect_err("get_skill_budget_rules must fail");
        assert_api_error(rules_error, expected_code, &expected_message);

        let templates_state = state_with(
            Arc::new(NoTeams),
            Arc::new(template_stub(Vec::new(), Some(error.clone()))),
            Arc::new(NoSimulation),
        );
        let templates_error =
            tauri::async_runtime::block_on(list_templates_for_state(&templates_state))
                .expect_err("list_templates must fail");
        assert_api_error(templates_error, expected_code, &expected_message);

        let (simulation_service, _) = check_simulation_stub(None, Some(error.clone()));
        let check_state = default_state(Arc::new(NoTeams), Arc::new(simulation_service));
        let check_error = tauri::async_runtime::block_on(check_task_code_for_state(
            &check_state,
            sample_check_request_dto(),
        ))
        .expect_err("check_task_code must fail");
        assert_api_error(check_error, expected_code, &expected_message);

        let (template_service, _, _) =
            template_stub_with(Vec::new(), Some(error.clone()), None, None);
        let check_template_state = state_with(
            Arc::new(NoTeams),
            Arc::new(template_service),
            Arc::new(NoSimulation),
        );
        let check_template_error = tauri::async_runtime::block_on(check_template_for_state(
            &check_template_state,
            sample_template_check_request_dto(),
        ))
        .expect_err("check_template must fail");
        assert_api_error(check_template_error, expected_code, &expected_message);

        let (template_service, _, _) =
            template_stub_with(Vec::new(), Some(error.clone()), None, None);
        let save_template_state = state_with(
            Arc::new(NoTeams),
            Arc::new(template_service),
            Arc::new(NoSimulation),
        );
        let save_template_error = tauri::async_runtime::block_on(save_template_for_state(
            &save_template_state,
            sample_template_save_request_dto(),
        ))
        .expect_err("save_template must fail");
        assert_api_error(save_template_error, expected_code, &expected_message);
    }
}

#[test]
fn check_template_delegates_request_and_returns_dto() {
    let (template_service, check_requests, _save_requests) =
        template_stub_with(Vec::new(), None, Some(sample_template_check_result()), None);
    let state = state_with(
        Arc::new(NoTeams),
        Arc::new(template_service),
        Arc::new(NoSimulation),
    );

    let result = tauri::async_runtime::block_on(check_template_for_state(
        &state,
        sample_template_check_request_dto(),
    ))
    .unwrap();

    assert_eq!(
        serde_json::to_value(&result).unwrap(),
        serde_json::to_value(expected_template_check_result_dto()).unwrap()
    );
    assert_eq!(
        *check_requests.lock().unwrap(),
        vec![sample_template_check_request()]
    );
}

#[test]
fn save_template_delegates_request_and_returns_dto() {
    let saved = TaskTemplate {
        id: "press_or_attack".to_string(),
        name: "Press or attack".to_string(),
        group: TaskGroup::SetPiece,
        description: "Description".to_string(),
        code: "decision: chase_ball".to_string(),
    };
    let (template_service, _check_requests, save_requests) =
        template_stub_with(Vec::new(), None, None, Some(saved.clone()));
    let state = state_with(
        Arc::new(NoTeams),
        Arc::new(template_service),
        Arc::new(NoSimulation),
    );

    let result = tauri::async_runtime::block_on(save_template_for_state(
        &state,
        sample_template_save_request_dto(),
    ))
    .unwrap();

    assert_eq!(
        serde_json::to_value(&result).unwrap(),
        serde_json::to_value(TaskTemplateDto::from(saved)).unwrap()
    );
    assert_eq!(
        *save_requests.lock().unwrap(),
        vec![sample_template_save_request()]
    );
}

#[test]
fn editor_commands_delegate_through_tauri_state() {
    let (team_service, loaded_ids, saved) = team_stub(Some(sample_team_details()), None);
    let (simulation_service, check_requests) =
        check_simulation_stub(Some(sample_check_result()), None);
    let saved_template = sample_templates()[0].clone();
    let (template_service, template_check_requests, template_save_requests) = template_stub_with(
        sample_templates(),
        None,
        Some(sample_template_check_result()),
        Some(saved_template.clone()),
    );
    let app = tauri::test::mock_app();
    app.manage(state_with(
        Arc::new(team_service),
        Arc::new(template_service),
        Arc::new(simulation_service),
    ));

    let team_result =
        tauri::async_runtime::block_on(get_team("arsenal".to_string(), app.state::<AppState>()))
            .unwrap();
    assert_eq!(
        serde_json::to_value(team_result).unwrap(),
        serde_json::to_value(sample_team_dto()).unwrap()
    );

    tauri::async_runtime::block_on(save_team(save_request(), app.state::<AppState>())).unwrap();

    let check_result = tauri::async_runtime::block_on(check_task_code(
        sample_check_request_dto(),
        app.state::<AppState>(),
    ))
    .unwrap();
    assert_eq!(
        serde_json::to_value(check_result).unwrap(),
        serde_json::to_value(expected_check_result_dto()).unwrap()
    );

    let templates_result =
        tauri::async_runtime::block_on(list_templates(app.state::<AppState>())).unwrap();
    assert_eq!(
        serde_json::to_value(templates_result).unwrap(),
        serde_json::to_value(sample_templates_dto()).unwrap()
    );

    let rules_result =
        tauri::async_runtime::block_on(get_skill_budget_rules(app.state::<AppState>())).unwrap();
    assert_eq!(
        serde_json::to_value(rules_result).unwrap(),
        serde_json::to_value(SkillBudgetRulesDto::from(sample_rules())).unwrap()
    );

    let check_template_result = tauri::async_runtime::block_on(check_template(
        sample_template_check_request_dto(),
        app.state::<AppState>(),
    ))
    .unwrap();
    assert_eq!(
        serde_json::to_value(check_template_result).unwrap(),
        serde_json::to_value(expected_template_check_result_dto()).unwrap()
    );

    let save_template_result = tauri::async_runtime::block_on(save_template(
        sample_template_save_request_dto(),
        app.state::<AppState>(),
    ))
    .unwrap();
    assert_eq!(
        serde_json::to_value(save_template_result).unwrap(),
        serde_json::to_value(TaskTemplateDto::from(saved_template)).unwrap()
    );

    assert_eq!(*loaded_ids.lock().unwrap(), vec!["arsenal".to_string()]);
    assert_eq!(saved.lock().unwrap().len(), 1);
    assert_eq!(
        *check_requests.lock().unwrap(),
        vec![sample_check_request()]
    );
    assert_eq!(
        *template_check_requests.lock().unwrap(),
        vec![sample_template_check_request()]
    );
    assert_eq!(
        *template_save_requests.lock().unwrap(),
        vec![sample_template_save_request()]
    );
}

#[test]
fn get_skill_budget_rules_delegates_and_returns_serialized_dto() {
    let (team_service, _loaded_ids, _saved) = team_stub(None, None);
    let state = default_state(Arc::new(team_service), Arc::new(NoSimulation));

    let result = tauri::async_runtime::block_on(get_skill_budget_rules_for_state(&state)).unwrap();

    assert_eq!(
        serde_json::to_value(&result).unwrap(),
        serde_json::to_value(SkillBudgetRulesDto::from(sample_rules())).unwrap()
    );
    assert_eq!(result.cost_table.len(), 10);
}
