use std::path::{Path, PathBuf};

use ynwa_core::repository::{
    PlayerRecord, PlayerStatic, PlayerTactical, TeamRecord, TeamRepository,
};

use crate::dto::{read_toml, MetaTomlDto, StaticTomlDto, TacticalTomlDto};

fn load_player(dir: &Path) -> Result<PlayerRecord, String> {
    let s: StaticTomlDto = read_toml(&dir.join("static.toml"))?;
    let t: TacticalTomlDto = read_toml(&dir.join("tactical.toml"))?;

    let script_path = dir.join("script.lua");
    let script = std::fs::read_to_string(&script_path)
        .map_err(|e| format!("Cannot read '{}': {}", script_path.display(), e))?;

    Ok(PlayerRecord {
        static_data: PlayerStatic {
            name: s.name,
            reaction_rate: s.reaction_rate,
            speed_rate: s.speed_rate,
            tackle_rate: s.tackle_rate,
            shot_power: s.shot_power,
            shot_accuracy: s.shot_accuracy,
        },
        tactical: PlayerTactical {
            number: t.number,
            play_positions: t.play_positions,
            set_piece_positions: t.set_piece_positions,
        },
        script,
    })
}

/// Loads raw-Lua fixture team data from a directory tree rooted at a base path.
/// `load_team(team_id)` resolves to `<base>/<team_id>/`.
pub struct LuaFixtureTeamRepository {
    base: PathBuf,
}

impl LuaFixtureTeamRepository {
    pub fn new(base: impl Into<PathBuf>) -> Self {
        Self { base: base.into() }
    }
}

impl TeamRepository for LuaFixtureTeamRepository {
    fn load_team(&self, team_id: &str) -> Result<TeamRecord, String> {
        let team_dir = self.base.join(team_id);

        let preamble_path = team_dir.join("preamble.lua");
        let preamble = std::fs::read_to_string(&preamble_path)
            .map_err(|e| format!("Cannot read '{}': {}", preamble_path.display(), e))?;

        let meta_path = team_dir.join("meta.toml");
        let display_name = if meta_path.exists() {
            read_toml::<MetaTomlDto>(&meta_path)?.display_name
        } else {
            team_id.to_string()
        };

        let players_dir = team_dir.join("players");
        let mut entries: Vec<_> = std::fs::read_dir(&players_dir)
            .map_err(|e| format!("Cannot read '{}': {}", players_dir.display(), e))?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_dir())
            .collect();

        // Deterministic order — sort by directory name.
        entries.sort_by_key(|e| e.file_name());

        let players = entries
            .iter()
            .map(|e| load_player(&e.path()))
            .collect::<Result<Vec<_>, _>>()?;

        if players.is_empty() {
            return Err(format!("No players found in '{}'", players_dir.display()));
        }

        Ok(TeamRecord {
            display_name,
            players,
            preamble,
        })
    }
}
