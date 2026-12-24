use std::path::Path;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct MetaTomlDto {
    pub display_name: String,
    #[serde(with = "skill_budget_serde")]
    pub skill_budget: Option<u32>,
}

mod skill_budget_serde {
    use super::*;

    #[derive(Deserialize)]
    #[serde(untagged)]
    enum SkillBudgetRepr {
        Limit(u32),
        Mode(String),
    }

    pub fn serialize<S: Serializer>(value: &Option<u32>, serializer: S) -> Result<S::Ok, S::Error> {
        match value {
            Some(limit) => serializer.serialize_u32(*limit),
            None => serializer.serialize_str("unlimited"),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<u32>, D::Error> {
        match SkillBudgetRepr::deserialize(deserializer)? {
            SkillBudgetRepr::Limit(limit) => Ok(Some(limit)),
            SkillBudgetRepr::Mode(mode) if mode == "unlimited" => Ok(None),
            SkillBudgetRepr::Mode(mode) => Err(D::Error::custom(format!(
                "invalid skill_budget {mode:?}: expected a non-negative integer or \"unlimited\""
            ))),
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct StaticTomlDto {
    pub name: String,
    pub reaction_rate: u32,
    pub speed_rate: u32,
    pub tackle_rate: u32,
    pub shot_power: u32,
    pub shot_accuracy: u32,
}

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct TacticalTomlDto {
    pub number: u32,
    #[serde(default)]
    pub play_positions: std::collections::HashMap<String, String>,
    #[serde(default)]
    pub set_piece_positions: std::collections::HashMap<String, String>,
}

pub(crate) fn read_toml<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, String> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| format!("Cannot read '{}': {}", path.display(), e))?;
    toml::from_str(&content).map_err(|e| format!("Cannot parse '{}': {}", path.display(), e))
}

pub(crate) fn write_toml<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let content = toml::to_string(value)
        .map_err(|e| format!("Cannot serialize '{}': {}", path.display(), e))?;
    std::fs::write(path, content).map_err(|e| format!("Cannot write '{}': {}", path.display(), e))
}
