use std::path::{Component, Path, PathBuf};

use ynwa_core::repository::{PlayerStatic, PlayerTactical};
use ynwa_fs_compiler::codegen::HandlerKind;
use ynwa_fs_compiler::team::PlayerSource;

use crate::dto::{read_toml, write_toml, MetaTomlDto, StaticTomlDto, TacticalTomlDto};

/// Pure FootballScript filesystem storage over `<base>/<team_id>/`.
#[derive(Debug, Clone)]
pub struct FsTeamStorage {
    base: PathBuf,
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
    pub players: [FsPlayerData; 11],
}

impl FsTeamStorage {
    pub fn new(base: impl Into<PathBuf>) -> Self {
        Self { base: base.into() }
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

        let preamble = read_string(&team_dir.join("preamble.fs"))?;

        let meta_path = team_dir.join("meta.toml");
        let display_name = if meta_path.exists() {
            read_toml::<MetaTomlDto>(&meta_path)?.display_name
        } else {
            team_id.to_string()
        };

        let players: Vec<FsPlayerData> = (1..=11)
            .map(|number| load_player(&team_dir, number))
            .collect::<Result<Vec<_>, _>>()?;
        let players: [FsPlayerData; 11] = players
            .try_into()
            .map_err(|_| "internal error: expected exactly 11 players".to_string())?;

        Ok(FsTeamData {
            display_name,
            preamble,
            players,
        })
    }

    pub fn save_team(&self, team_id: &str, data: &FsTeamData) -> Result<(), String> {
        validate_team_id(team_id)?;
        for (index, player) in data.players.iter().enumerate() {
            let number = (index + 1) as u32;
            validate_static(&player.static_data, number)?;
            if player.tactical.number != number {
                return Err(format!(
                    "Player {number}: tactical number is {}, expected {number}",
                    player.tactical.number
                ));
            }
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

        for (index, player) in data.players.iter().enumerate() {
            let number = (index + 1) as u32;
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

fn load_player(team_dir: &Path, number: u32) -> Result<FsPlayerData, String> {
    let player_dir = team_dir.join("players").join(format!("{number:02}"));

    let static_data: StaticTomlDto = read_toml(&player_dir.join("static.toml"))?;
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
        handler_contents[kind.index()] =
            read_string(&player_dir.join(format!("{}.fs", kind.as_str())))?;
    }

    Ok(FsPlayerData {
        static_data: PlayerStatic {
            name: static_data.name,
            reaction_rate: static_data.reaction_rate,
            speed_rate: static_data.speed_rate,
            tackle_rate: static_data.tackle_rate,
            shot_power: static_data.shot_power,
            shot_accuracy: static_data.shot_accuracy,
        },
        tactical: PlayerTactical {
            number: tactical.number,
            play_positions: tactical.play_positions,
            set_piece_positions: tactical.set_piece_positions,
        },
        handlers: PlayerSource::new(|kind| handler_contents[kind.index()].clone()),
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

fn write_string(path: &Path, content: &str) -> Result<(), String> {
    std::fs::write(path, content).map_err(|e| format!("Cannot write '{}': {}", path.display(), e))
}
