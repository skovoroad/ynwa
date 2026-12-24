mod contracts;
mod fs_team_service;
mod handlers;
mod local_simulation_service;
mod roster_validation;

pub use contracts::{
    CheckDiagnostic, CheckDiagnosticLocation, CheckPlayerSource, CheckTeamRequest, CheckTeamResult,
    DiagnosticSeverity, HandlerId, PlayerHandlers, PlayerSkillsUpdate, PlayerStaticAttributes,
    ServiceError, SimulationRequest, SimulationService, SkillBudgetRules, SkillCostEntry,
    TeamDetails, TeamPlayer, TeamService, TeamSummary, ALLOWED_SKILL_BUDGETS,
};
pub use fs_team_service::FsTeamService;
pub use local_simulation_service::{LocalSimulationConfig, LocalSimulationService};
