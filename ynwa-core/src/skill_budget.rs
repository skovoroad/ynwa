//! Progressive skill pricing and standalone team budget validation.

use crate::repository::PlayerStatic;
use std::fmt;

/// Progressive skill cost table indexed by discrete skill values (`10..=100` step `10`).
pub const SKILL_COST_TABLE: [SkillCostEntry; 10] = [
    SkillCostEntry {
        value: 10,
        step_cost: 0,
        cumulative_cost: 0,
    },
    SkillCostEntry {
        value: 20,
        step_cost: 1,
        cumulative_cost: 1,
    },
    SkillCostEntry {
        value: 30,
        step_cost: 1,
        cumulative_cost: 2,
    },
    SkillCostEntry {
        value: 40,
        step_cost: 1,
        cumulative_cost: 3,
    },
    SkillCostEntry {
        value: 50,
        step_cost: 2,
        cumulative_cost: 5,
    },
    SkillCostEntry {
        value: 60,
        step_cost: 2,
        cumulative_cost: 7,
    },
    SkillCostEntry {
        value: 70,
        step_cost: 4,
        cumulative_cost: 11,
    },
    SkillCostEntry {
        value: 80,
        step_cost: 4,
        cumulative_cost: 15,
    },
    SkillCostEntry {
        value: 90,
        step_cost: 8,
        cumulative_cost: 23,
    },
    SkillCostEntry {
        value: 100,
        step_cost: 8,
        cumulative_cost: 31,
    },
];

/// One row of the progressive skill cost table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkillCostEntry {
    pub value: u32,
    pub step_cost: u32,
    pub cumulative_cost: u32,
}

/// Errors reported by skill cost and budget validation functions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SkillBudgetError {
    InvalidSkillValue { value: u32 },
    BudgetExceeded { spent: u32, limit: u32 },
}

impl fmt::Display for SkillBudgetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SkillBudgetError::InvalidSkillValue { value } => write!(
                f,
                "invalid skill value {value}: expected a multiple of 10 in 10..=100"
            ),
            SkillBudgetError::BudgetExceeded { spent, limit } => {
                write!(f, "team cost {spent} exceeds budget limit {limit}")
            }
        }
    }
}

impl std::error::Error for SkillBudgetError {}

/// Returns the progressive skill cost table.
pub fn skill_cost_table() -> &'static [SkillCostEntry] {
    &SKILL_COST_TABLE
}

/// Computes the cumulative point cost of a single discrete skill value.
pub fn skill_cost(value: u32) -> Result<u32, SkillBudgetError> {
    if !(10..=100).contains(&value) || !value.is_multiple_of(10) {
        return Err(SkillBudgetError::InvalidSkillValue { value });
    }
    Ok(SKILL_COST_TABLE[(value / 10 - 1) as usize].cumulative_cost)
}

/// Computes the total cost of a player's five static skills.
pub fn player_cost(player: &PlayerStatic) -> Result<u32, SkillBudgetError> {
    let skills = [
        player.reaction_rate,
        player.speed_rate,
        player.tackle_rate,
        player.shot_power,
        player.shot_accuracy,
    ];
    skills
        .into_iter()
        .try_fold(0u32, |sum, value| skill_cost(value).map(|cost| sum + cost))
}

/// Computes the total cost of every player in the roster.
pub fn team_cost(players: &[PlayerStatic]) -> Result<u32, SkillBudgetError> {
    players.iter().try_fold(0u32, |sum, player| {
        player_cost(player).map(|cost| sum + cost)
    })
}

/// Validates a roster against an optional numeric budget limit.
pub fn validate_team_budget(
    players: &[PlayerStatic],
    limit: Option<u32>,
) -> Result<u32, SkillBudgetError> {
    let spent = team_cost(players)?;
    if let Some(limit) = limit {
        if spent > limit {
            return Err(SkillBudgetError::BudgetExceeded { spent, limit });
        }
    }
    Ok(spent)
}

#[cfg(test)]
#[path = "skill_budget_tests.rs"]
mod tests;
