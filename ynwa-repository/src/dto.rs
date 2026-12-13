use std::path::Path;

use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct MetaTomlDto {
    pub display_name: String,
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
