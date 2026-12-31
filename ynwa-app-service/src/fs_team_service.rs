use std::path::PathBuf;

use async_trait::async_trait;
use ynwa_core::repository::{PlayerSkills, PlayerStatic, PlayerTactical};
use ynwa_core::skill_budget::{skill_cost_table, validate_team_budget};
use ynwa_fs_compiler::codegen::HandlerKind;
use ynwa_repository::{FsPlayerData, FsStorageError, FsTeamData, FsTeamStorage};
use ynwa_tasks::{PlayerTasks as StoragePlayerTasks, Task as StorageTask};

use crate::contracts::{
    PlayerStaticAttributes, PlayerTasks, ServiceError, SkillBudgetRules, SkillCostEntry, Task,
    TeamDetails, TeamPlayer, TeamService, TeamSummary, ALLOWED_SKILL_BUDGETS,
};

pub struct FsTeamService {
    storage: FsTeamStorage,
}

impl FsTeamService {
    pub fn new(teams_dir: impl Into<PathBuf>) -> Self {
        Self {
            storage: FsTeamStorage::new(teams_dir),
        }
    }
}

#[async_trait]
impl TeamService for FsTeamService {
    async fn list_teams(&self) -> Result<Vec<TeamSummary>, ServiceError> {
        let entries = self.storage.list_teams().map_err(ServiceError::Storage)?;
        Ok(entries
            .into_iter()
            .map(|entry| TeamSummary {
                team_id: entry.id,
                display_name: entry.display_name,
            })
            .collect())
    }

    async fn get_team(&self, team_id: &str) -> Result<TeamDetails, ServiceError> {
        ynwa_repository::validate_team_id(team_id).map_err(ServiceError::InvalidInput)?;
        let data = self
            .storage
            .load_team(team_id)
            .map_err(ServiceError::Storage)?;
        Ok(team_details_from_fs(team_id, data))
    }

    async fn save_team(&self, team_id: &str, team: TeamDetails) -> Result<(), ServiceError> {
        validate_team_skills(&team.players, team.skill_budget)?;
        self.storage
            .save_team(team_id, &fs_team_data_from_details(team))
            .map_err(service_error_from_storage)
    }

    async fn get_skill_budget_rules(&self) -> Result<SkillBudgetRules, ServiceError> {
        Ok(SkillBudgetRules {
            preset_budgets: ALLOWED_SKILL_BUDGETS.to_vec(),
            cost_table: skill_cost_table()
                .iter()
                .map(|entry| SkillCostEntry {
                    value: entry.value,
                    step_cost: entry.step_cost,
                    cumulative_cost: entry.cumulative_cost,
                })
                .collect(),
        })
    }
}

fn service_error_from_storage(error: FsStorageError) -> ServiceError {
    match error {
        FsStorageError::InvalidInput(message) => ServiceError::InvalidInput(message),
        FsStorageError::Storage(message) => ServiceError::Storage(message),
    }
}

fn skills_from_attributes(attributes: &PlayerStaticAttributes) -> PlayerSkills {
    PlayerSkills {
        reaction_rate: attributes.reaction_rate,
        speed_rate: attributes.speed_rate,
        tackle_rate: attributes.tackle_rate,
        shot_power: attributes.shot_power,
        shot_accuracy: attributes.shot_accuracy,
    }
}

fn validate_team_skills(
    players: &[TeamPlayer],
    skill_budget: Option<u32>,
) -> Result<(), ServiceError> {
    let statics: Vec<PlayerSkills> = players
        .iter()
        .map(|player| skills_from_attributes(&player.static_attributes))
        .collect();
    validate_team_budget(&statics, skill_budget)
        .map(|_| ())
        .map_err(|error| ServiceError::InvalidInput(error.to_string()))
}

fn task_to_contract(task: &StorageTask) -> Task {
    match task {
        StorageTask::Templated {
            template_id,
            params,
        } => Task::Templated {
            template_id: template_id.clone(),
            params: params.clone(),
        },
        StorageTask::InlineCode { code } => Task::InlineCode { code: code.clone() },
    }
}

fn task_from_contract(task: &Task) -> StorageTask {
    match task {
        Task::Templated {
            template_id,
            params,
        } => StorageTask::Templated {
            template_id: template_id.clone(),
            params: params.clone(),
        },
        Task::InlineCode { code } => StorageTask::InlineCode { code: code.clone() },
    }
}

fn tasks_to_contract(tasks: &StoragePlayerTasks) -> PlayerTasks {
    let contract = |kind: HandlerKind| task_to_contract(tasks.task(kind));
    PlayerTasks {
        i_have_ball: contract(HandlerKind::IHaveBall),
        ball_is_free: contract(HandlerKind::BallIsFree),
        team_has_ball: contract(HandlerKind::TeamHasBall),
        opponent_has_ball: contract(HandlerKind::OpponentHasBall),
        i_have_set_piece: contract(HandlerKind::IHaveSetPiece),
        team_has_set_piece: contract(HandlerKind::TeamHasSetPiece),
        opponent_has_set_piece: contract(HandlerKind::OpponentHasSetPiece),
    }
}

fn tasks_from_contract(number: u32, tasks: &PlayerTasks) -> StoragePlayerTasks {
    StoragePlayerTasks::new(number, |kind| {
        let task = match kind {
            HandlerKind::IHaveBall => &tasks.i_have_ball,
            HandlerKind::BallIsFree => &tasks.ball_is_free,
            HandlerKind::TeamHasBall => &tasks.team_has_ball,
            HandlerKind::OpponentHasBall => &tasks.opponent_has_ball,
            HandlerKind::IHaveSetPiece => &tasks.i_have_set_piece,
            HandlerKind::TeamHasSetPiece => &tasks.team_has_set_piece,
            HandlerKind::OpponentHasSetPiece => &tasks.opponent_has_set_piece,
        };
        task_from_contract(task)
    })
}

fn team_details_from_fs(team_id: &str, data: FsTeamData) -> TeamDetails {
    TeamDetails {
        team_id: team_id.to_string(),
        display_name: data.display_name,
        skill_budget: data.skill_budget,
        players: data
            .players
            .into_iter()
            .map(|player| {
                let tasks = tasks_to_contract(&player.tasks);
                TeamPlayer {
                    number: player.tactical.number,
                    name: player.static_data.name,
                    static_attributes: PlayerStaticAttributes {
                        reaction_rate: player.static_data.skills.reaction_rate,
                        speed_rate: player.static_data.skills.speed_rate,
                        tackle_rate: player.static_data.skills.tackle_rate,
                        shot_power: player.static_data.skills.shot_power,
                        shot_accuracy: player.static_data.skills.shot_accuracy,
                    },
                    play_positions: player.tactical.play_positions,
                    set_piece_positions: player.tactical.set_piece_positions,
                    tasks,
                }
            })
            .collect(),
    }
}

fn fs_team_data_from_details(team: TeamDetails) -> FsTeamData {
    FsTeamData {
        display_name: team.display_name,
        skill_budget: team.skill_budget,
        players: team
            .players
            .into_iter()
            .map(|player| {
                let tasks = tasks_from_contract(player.number, &player.tasks);
                FsPlayerData {
                    static_data: PlayerStatic {
                        name: player.name,
                        skills: skills_from_attributes(&player.static_attributes),
                    },
                    tactical: PlayerTactical {
                        number: player.number,
                        play_positions: player.play_positions,
                        set_piece_positions: player.set_piece_positions,
                    },
                    tasks,
                }
            })
            .collect(),
    }
}

#[cfg(test)]
#[path = "fs_team_service_tests.rs"]
mod fs_team_service_tests;
