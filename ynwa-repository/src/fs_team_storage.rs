use std::collections::HashSet;
use std::path::{Path, PathBuf};

use ynwa_core::repository::{PlayerSkills, PlayerStatic, PlayerTactical};
use ynwa_fs_compiler::codegen::HandlerKind;
use ynwa_fs_compiler::team::PlayerSource;

use crate::dto::{read_toml, write_toml, MetaTomlDto, StaticTomlDto, TacticalTomlDto};

use crate::team_id::validate_team_id;

/// Whether a storage instance enforces production 11x7 teams or allows partial test fixtures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeamLoadMode {
    Strict,
    PartialFixture,
}

/// Pure FootballScript filesystem storage over `<base>/<team_id>/`.
#[derive(Debug, Clone)]
pub struct FsTeamStorage {
    base: PathBuf,
    mode: TeamLoadMode,
}

/// A team directory discovered by [`FsTeamStorage::list_teams`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FsTeamEntry {
    pub id: String,
    pub display_name: String,
}

/// The static attributes, tactics, and seven FootballScript handlers of one player.
pub struct FsPlayerData {
    pub static_data: PlayerStatic,
    pub tactical: PlayerTactical,
    pub handlers: PlayerSource,
}

/// A complete FootballScript team directory, independent of compilation.
pub struct FsTeamData {
    pub display_name: String,
    pub skill_budget: Option<u32>,
    pub preamble: String,
    pub players: Vec<FsPlayerData>,
}

/// Typed errors reported by filesystem team storage mutations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FsStorageError {
    InvalidInput(String),
    Storage(String),
}

impl std::fmt::Display for FsStorageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FsStorageError::InvalidInput(message) | FsStorageError::Storage(message) => {
                write!(f, "{message}")
            }
        }
    }
}

impl std::error::Error for FsStorageError {}

/// Updated static attributes for one player, preserving the player's stored name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FsPlayerStaticUpdate {
    pub number: u32,
    pub skills: PlayerSkills,
}

impl FsTeamStorage {
    pub fn new(base: impl Into<PathBuf>) -> Self {
        Self {
            base: base.into(),
            mode: TeamLoadMode::Strict,
        }
    }

    pub fn new_partial(base: impl Into<PathBuf>) -> Self {
        Self {
            base: base.into(),
            mode: TeamLoadMode::PartialFixture,
        }
    }

    pub(crate) fn mode(&self) -> TeamLoadMode {
        self.mode
    }

    pub fn list_teams(&self) -> Result<Vec<FsTeamEntry>, String> {
        let mut entries = Vec::new();
        let directory = std::fs::read_dir(&self.base)
            .map_err(|e| format!("Cannot read '{}': {}", self.base.display(), e))?;

        for entry in directory {
            let entry =
                entry.map_err(|e| format!("Cannot read '{}': {}", self.base.display(), e))?;
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }

            let id = entry.file_name().to_string_lossy().into_owned();
            let meta_path = path.join("meta.toml");
            let display_name = if meta_path.exists() {
                read_toml::<MetaTomlDto>(&meta_path)?.display_name
            } else {
                id.clone()
            };

            entries.push(FsTeamEntry { id, display_name });
        }

        entries.sort_by(|left, right| left.id.cmp(&right.id));
        Ok(entries)
    }

    pub fn load_team(&self, team_id: &str) -> Result<FsTeamData, String> {
        validate_team_id(team_id)?;
        let team_dir = self.base.join(team_id);

        let preamble = match self.mode {
            TeamLoadMode::Strict => read_string(&team_dir.join("preamble.fs"))?,
            TeamLoadMode::PartialFixture => {
                read_optional_string(&team_dir.join("preamble.fs"))?.unwrap_or_default()
            }
        };

        let meta_path = team_dir.join("meta.toml");
        let (display_name, skill_budget) = if meta_path.exists() {
            let meta = read_toml::<MetaTomlDto>(&meta_path)?;
            (meta.display_name, meta.skill_budget)
        } else {
            (team_id.to_string(), None)
        };

        let numbers = match self.mode {
            TeamLoadMode::Strict => (1..=11).collect(),
            TeamLoadMode::PartialFixture => list_player_numbers(&team_dir)?,
        };
        let players = numbers
            .into_iter()
            .map(|number| load_player(&team_dir, number, self.mode))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(FsTeamData {
            display_name,
            skill_budget,
            preamble,
            players,
        })
    }

    pub fn save_team_skills(
        &self,
        team_id: &str,
        players: &[FsPlayerStaticUpdate],
    ) -> Result<(), FsStorageError> {
        validate_team_id(team_id).map_err(FsStorageError::InvalidInput)?;
        let mut seen_numbers = HashSet::new();
        for update in players {
            if !(1..=11).contains(&update.number) {
                return Err(FsStorageError::InvalidInput(format!(
                    "Player {}: tactical number must be in 1..=11",
                    update.number
                )));
            }
            if !seen_numbers.insert(update.number) {
                return Err(FsStorageError::InvalidInput(format!(
                    "Duplicate player number {}",
                    update.number
                )));
            }
            validate_discrete_rates(update.number, &update.skills)
                .map_err(FsStorageError::InvalidInput)?;
        }

        let players_dir = self.base.join(team_id).join("players");
        let mut prepared = Vec::with_capacity(players.len());
        for update in players {
            let static_path = players_dir
                .join(format!("{:02}", update.number))
                .join("static.toml");
            let existing: StaticTomlDto =
                read_toml(&static_path).map_err(FsStorageError::Storage)?;
            prepared.push((
                static_path,
                StaticTomlDto {
                    name: existing.name,
                    reaction_rate: update.skills.reaction_rate,
                    speed_rate: update.skills.speed_rate,
                    tackle_rate: update.skills.tackle_rate,
                    shot_power: update.skills.shot_power,
                    shot_accuracy: update.skills.shot_accuracy,
                },
            ));
        }
        for (path, dto) in prepared {
            write_toml(&path, &dto).map_err(FsStorageError::Storage)?;
        }
        Ok(())
    }

    pub fn save_team(&self, team_id: &str, data: &FsTeamData) -> Result<(), FsStorageError> {
        validate_team_id(team_id).map_err(FsStorageError::InvalidInput)?;
        validate_roster_size(data.players.len(), self.mode)
            .map_err(FsStorageError::InvalidInput)?;
        let mut seen_numbers = HashSet::new();
        for player in &data.players {
            let number = player.tactical.number;
            if !(1..=11).contains(&number) {
                return Err(FsStorageError::InvalidInput(format!(
                    "Player {number}: tactical number must be in 1..=11"
                )));
            }
            if !seen_numbers.insert(number) {
                return Err(FsStorageError::InvalidInput(format!(
                    "Duplicate player number {number}"
                )));
            }
            validate_static(&player.static_data, number).map_err(FsStorageError::InvalidInput)?;
        }

        let team_dir = self.base.join(team_id);
        let meta_path = team_dir.join("meta.toml");
        if meta_path.exists() {
            let existing: MetaTomlDto = read_toml(&meta_path).map_err(FsStorageError::Storage)?;
            if existing.skill_budget != data.skill_budget {
                return Err(FsStorageError::InvalidInput(format!(
                    "skill_budget is immutable: stored {:?}, attempted {:?}",
                    existing.skill_budget, data.skill_budget
                )));
            }
        }

        let players_dir = team_dir.join("players");
        std::fs::create_dir_all(&players_dir).map_err(|e| {
            FsStorageError::Storage(format!("Cannot create '{}': {}", players_dir.display(), e))
        })?;

        write_toml(
            &meta_path,
            &MetaTomlDto {
                display_name: data.display_name.clone(),
                skill_budget: data.skill_budget,
            },
        )
        .map_err(FsStorageError::Storage)?;
        write_string(&team_dir.join("preamble.fs"), &data.preamble)
            .map_err(FsStorageError::Storage)?;

        for player in &data.players {
            let number = player.tactical.number;
            let player_dir = players_dir.join(format!("{number:02}"));
            std::fs::create_dir_all(&player_dir).map_err(|e| {
                FsStorageError::Storage(format!("Cannot create '{}': {}", player_dir.display(), e))
            })?;

            write_toml(
                &player_dir.join("static.toml"),
                &StaticTomlDto {
                    name: player.static_data.name.clone(),
                    reaction_rate: player.static_data.skills.reaction_rate,
                    speed_rate: player.static_data.skills.speed_rate,
                    tackle_rate: player.static_data.skills.tackle_rate,
                    shot_power: player.static_data.skills.shot_power,
                    shot_accuracy: player.static_data.skills.shot_accuracy,
                },
            )
            .map_err(FsStorageError::Storage)?;
            write_toml(
                &player_dir.join("tactical.toml"),
                &TacticalTomlDto {
                    number: player.tactical.number,
                    play_positions: player.tactical.play_positions.clone(),
                    set_piece_positions: player.tactical.set_piece_positions.clone(),
                },
            )
            .map_err(FsStorageError::Storage)?;

            for kind in HandlerKind::ALL {
                write_string(
                    &player_dir.join(format!("{}.fs", kind.as_str())),
                    player.handlers.handler(kind),
                )
                .map_err(FsStorageError::Storage)?;
            }
        }

        Ok(())
    }
}

fn validate_roster_size(count: usize, mode: TeamLoadMode) -> Result<(), String> {
    match mode {
        TeamLoadMode::Strict if count != 11 => {
            Err(format!("Team must have exactly 11 players, found {count}"))
        }
        TeamLoadMode::PartialFixture if !(1..=11).contains(&count) => Err(format!(
            "Team must have between 1 and 11 players, found {count}"
        )),
        _ => Ok(()),
    }
}

fn list_player_numbers(team_dir: &Path) -> Result<Vec<u32>, String> {
    let players_dir = team_dir.join("players");
    let directory = std::fs::read_dir(&players_dir)
        .map_err(|e| format!("Cannot read '{}': {}", players_dir.display(), e))?;
    let mut numbers = Vec::new();
    for entry in directory {
        let entry = entry.map_err(|e| format!("Cannot read '{}': {}", players_dir.display(), e))?;
        if !entry.path().is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let number = name
            .parse::<u32>()
            .map_err(|_| format!("Invalid player directory '{name}': expected a squad number"))?;
        if !(1..=11).contains(&number) {
            return Err(format!(
                "Player {number}: tactical number must be in 1..=11"
            ));
        }
        if numbers.contains(&number) {
            return Err(format!("Duplicate player number {number}"));
        }
        numbers.push(number);
    }
    if numbers.is_empty() {
        return Err(format!("No players found in '{}'", players_dir.display()));
    }
    numbers.sort_unstable();
    Ok(numbers)
}

fn load_player(team_dir: &Path, number: u32, mode: TeamLoadMode) -> Result<FsPlayerData, String> {
    let player_dir = team_dir.join("players").join(format!("{number:02}"));

    let static_toml: StaticTomlDto = read_toml(&player_dir.join("static.toml"))?;
    let static_data = PlayerStatic {
        name: static_toml.name,
        skills: PlayerSkills {
            reaction_rate: static_toml.reaction_rate,
            speed_rate: static_toml.speed_rate,
            tackle_rate: static_toml.tackle_rate,
            shot_power: static_toml.shot_power,
            shot_accuracy: static_toml.shot_accuracy,
        },
    };
    validate_static(&static_data, number)?;

    let tactical: TacticalTomlDto = read_toml(&player_dir.join("tactical.toml"))?;
    if tactical.number != number {
        return Err(format!(
            "Player {number}: tactical number is {}, expected {number}",
            tactical.number
        ));
    }

    let mut handler_contents: [String; HandlerKind::ALL.len()] =
        std::array::from_fn(|_| String::new());
    for kind in HandlerKind::ALL {
        let path = player_dir.join(format!("{}.fs", kind.as_str()));
        let content = match mode {
            TeamLoadMode::Strict => read_string(&path)?,
            TeamLoadMode::PartialFixture => {
                read_optional_string(&path)?.unwrap_or_else(|| "decision: stop\n".to_string())
            }
        };
        handler_contents[kind.index()] = content;
    }

    Ok(FsPlayerData {
        static_data,
        tactical: PlayerTactical {
            number: tactical.number,
            play_positions: tactical.play_positions,
            set_piece_positions: tactical.set_piece_positions,
        },
        handlers: PlayerSource::new(number, |kind| handler_contents[kind.index()].clone()),
    })
}

fn validate_static(data: &PlayerStatic, number: u32) -> Result<(), String> {
    validate_rates(number, &data.skills)
}

fn validate_rates(number: u32, skills: &PlayerSkills) -> Result<(), String> {
    for (label, rate) in [
        ("reaction_rate", skills.reaction_rate),
        ("speed_rate", skills.speed_rate),
        ("tackle_rate", skills.tackle_rate),
        ("shot_power", skills.shot_power),
        ("shot_accuracy", skills.shot_accuracy),
    ] {
        if !(10..=100).contains(&rate) {
            return Err(format!(
                "Player {number}: {label} must be in 10..=100, found {rate}"
            ));
        }
    }
    Ok(())
}

fn validate_discrete_rates(number: u32, skills: &PlayerSkills) -> Result<(), String> {
    validate_rates(number, skills)?;
    for (label, rate) in [
        ("reaction_rate", skills.reaction_rate),
        ("speed_rate", skills.speed_rate),
        ("tackle_rate", skills.tackle_rate),
        ("shot_power", skills.shot_power),
        ("shot_accuracy", skills.shot_accuracy),
    ] {
        if !rate.is_multiple_of(10) {
            return Err(format!(
                "Player {number}: {label} must be a multiple of 10, found {rate}"
            ));
        }
    }
    Ok(())
}

fn read_string(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("Cannot read '{}': {}", path.display(), e))
}

fn read_optional_string(path: &Path) -> Result<Option<String>, String> {
    match std::fs::read_to_string(path) {
        Ok(content) => Ok(Some(content)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("Cannot read '{}': {}", path.display(), error)),
    }
}

fn write_string(path: &Path, content: &str) -> Result<(), String> {
    std::fs::write(path, content).map_err(|e| format!("Cannot write '{}': {}", path.display(), e))
}
