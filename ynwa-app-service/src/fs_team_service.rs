use std::path::PathBuf;

use async_trait::async_trait;
use ynwa_core::repository::{PlayerSkills, PlayerStatic, PlayerTactical};
use ynwa_core::skill_budget::{skill_cost_table, validate_team_budget};
use ynwa_fs_compiler::codegen::HandlerKind;
use ynwa_fs_compiler::team::PlayerSource;
use ynwa_repository::{
    FsPlayerData, FsPlayerStaticUpdate, FsStorageError, FsTeamData, FsTeamStorage,
};

use crate::contracts::{
    PlayerHandlers, PlayerSkillsUpdate, PlayerStaticAttributes, ServiceError, SkillBudgetRules,
    SkillCostEntry, TeamDetails, TeamPlayer, TeamService, TeamSummary, ALLOWED_SKILL_BUDGETS,
};
use crate::handlers::player_source_from_handlers;
use crate::roster_validation::validate_roster_numbers;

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

    async fn save_team_skills(
        &self,
        team_id: &str,
        players: Vec<PlayerSkillsUpdate>,
    ) -> Result<(), ServiceError> {
        ynwa_repository::validate_team_id(team_id).map_err(ServiceError::InvalidInput)?;
        let numbers: Vec<u32> = players.iter().map(|player| player.number).collect();
        validate_roster_numbers(&numbers)?;
        let existing = self
            .storage
            .load_team(team_id)
            .map_err(ServiceError::Storage)?;

        let statics: Vec<PlayerSkills> = players
            .iter()
            .map(|player| skills_from_attributes(&player.static_attributes))
            .collect();
        validate_team_budget(&statics, existing.skill_budget)
            .map_err(|error| ServiceError::InvalidInput(error.to_string()))?;

        let updates: Vec<FsPlayerStaticUpdate> = players
            .into_iter()
            .map(|player| FsPlayerStaticUpdate {
                number: player.number,
                skills: skills_from_attributes(&player.static_attributes),
            })
            .collect();
        self.storage
            .save_team_skills(team_id, &updates)
            .map_err(service_error_from_storage)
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

fn player_handlers_from_source(source: &PlayerSource) -> PlayerHandlers {
    PlayerHandlers {
        i_have_ball: source.handler(HandlerKind::IHaveBall).to_string(),
        ball_is_free: source.handler(HandlerKind::BallIsFree).to_string(),
        team_has_ball: source.handler(HandlerKind::TeamHasBall).to_string(),
        opponent_has_ball: source.handler(HandlerKind::OpponentHasBall).to_string(),
        i_have_set_piece: source.handler(HandlerKind::IHaveSetPiece).to_string(),
        team_has_set_piece: source.handler(HandlerKind::TeamHasSetPiece).to_string(),
        opponent_has_set_piece: source.handler(HandlerKind::OpponentHasSetPiece).to_string(),
    }
}

fn team_details_from_fs(team_id: &str, data: FsTeamData) -> TeamDetails {
    TeamDetails {
        team_id: team_id.to_string(),
        display_name: data.display_name,
        skill_budget: data.skill_budget,
        preamble: data.preamble,
        players: data
            .players
            .into_iter()
            .map(|player| {
                let handlers = player_handlers_from_source(&player.handlers);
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
                    handlers,
                }
            })
            .collect(),
    }
}

fn fs_team_data_from_details(team: TeamDetails) -> FsTeamData {
    FsTeamData {
        display_name: team.display_name,
        skill_budget: team.skill_budget,
        preamble: team.preamble,
        players: team
            .players
            .into_iter()
            .map(|player| {
                let handlers = player_source_from_handlers(player.number, &player.handlers);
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
                    handlers,
                }
            })
            .collect(),
    }
}

#[cfg(test)]
#[path = "fs_team_service_tests.rs"]
mod fs_team_service_tests;
