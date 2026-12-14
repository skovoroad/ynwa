use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};

use ynwa_core::repository::{PlayerStatic, PlayerTactical};
use ynwa_fs_compiler::codegen::HandlerKind;
use ynwa_fs_compiler::team::PlayerSource;

use crate::dto::{read_toml, write_toml, MetaTomlDto, StaticTomlDto, TacticalTomlDto};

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
    pub preamble: String,
    pub players: Vec<FsPlayerData>,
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
        let team_dir = self.base.join(team_id);

        let preamble = match self.mode {
            TeamLoadMode::Strict => read_string(&team_dir.join("preamble.fs"))?,
            TeamLoadMode::PartialFixture => {
                read_optional_string(&team_dir.join("preamble.fs"))?.unwrap_or_default()
            }
        };

        let meta_path = team_dir.join("meta.toml");
        let display_name = if meta_path.exists() {
            read_toml::<MetaTomlDto>(&meta_path)?.display_name
        } else {
            team_id.to_string()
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
            preamble,
            players,
        })
    }

    pub fn save_team(&self, team_id: &str, data: &FsTeamData) -> Result<(), String> {
        validate_team_id(team_id)?;
        validate_roster_size(data.players.len(), self.mode)?;
        let mut seen_numbers = HashSet::new();
        for player in &data.players {
            let number = player.tactical.number;
            if !(1..=11).contains(&number) {
                return Err(format!(
                    "Player {number}: tactical number must be in 1..=11"
                ));
            }
            if !seen_numbers.insert(number) {
                return Err(format!("Duplicate player number {number}"));
            }
            validate_static(&player.static_data, number)?;
        }

        let team_dir = self.base.join(team_id);
        let players_dir = team_dir.join("players");
        std::fs::create_dir_all(&players_dir)
            .map_err(|e| format!("Cannot create '{}': {}", players_dir.display(), e))?;

        write_toml(
            &team_dir.join("meta.toml"),
            &MetaTomlDto {
                display_name: data.display_name.clone(),
            },
        )?;
        write_string(&team_dir.join("preamble.fs"), &data.preamble)?;

        for player in &data.players {
            let number = player.tactical.number;
            let player_dir = players_dir.join(format!("{number:02}"));
            std::fs::create_dir_all(&player_dir)
                .map_err(|e| format!("Cannot create '{}': {}", player_dir.display(), e))?;

            write_toml(
                &player_dir.join("static.toml"),
                &StaticTomlDto {
                    name: player.static_data.name.clone(),
                    reaction_rate: player.static_data.reaction_rate,
                    speed_rate: player.static_data.speed_rate,
                    tackle_rate: player.static_data.tackle_rate,
                    shot_power: player.static_data.shot_power,
                    shot_accuracy: player.static_data.shot_accuracy,
                },
            )?;
            write_toml(
                &player_dir.join("tactical.toml"),
                &TacticalTomlDto {
                    number: player.tactical.number,
                    play_positions: player.tactical.play_positions.clone(),
                    set_piece_positions: player.tactical.set_piece_positions.clone(),
                },
            )?;

            for kind in HandlerKind::ALL {
                write_string(
                    &player_dir.join(format!("{}.fs", kind.as_str())),
                    player.handlers.handler(kind),
                )?;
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
        reaction_rate: static_toml.reaction_rate,
        speed_rate: static_toml.speed_rate,
        tackle_rate: static_toml.tackle_rate,
        shot_power: static_toml.shot_power,
        shot_accuracy: static_toml.shot_accuracy,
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

fn validate_team_id(team_id: &str) -> Result<(), String> {
    if team_id.contains('/') || team_id.contains('\\') {
        return Err(format!(
            "invalid team_id '{}': must be a single path segment",
            team_id
        ));
    }
    let mut components = Path::new(team_id).components();
    match (components.next(), components.next()) {
        (Some(Component::Normal(_)), None) => Ok(()),
        _ => Err(format!(
            "invalid team_id '{}': must be a single path segment",
            team_id
        )),
    }
}

fn validate_static(data: &PlayerStatic, number: u32) -> Result<(), String> {
    if data.name.is_empty() {
        return Err(format!("Player {number}: name must not be empty"));
    }
    for (label, rate) in [
        ("reaction_rate", data.reaction_rate),
        ("speed_rate", data.speed_rate),
        ("tackle_rate", data.tackle_rate),
        ("shot_power", data.shot_power),
        ("shot_accuracy", data.shot_accuracy),
    ] {
        if !(10..=100).contains(&rate) {
            return Err(format!(
                "Player {number}: {label} must be in 10..=100, found {rate}"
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
