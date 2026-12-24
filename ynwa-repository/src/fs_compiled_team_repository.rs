use ynwa_core::repository::{PlayerRecord, TeamRecord, TeamRepository};
use ynwa_fs_compiler::registry::StdlibRegistry;
use ynwa_fs_compiler::sema::{AnalysisConfig, GridDimensions};
use ynwa_fs_compiler::team::{
    assemble_partial_team, assemble_team, TeamDiagnostic, TeamDiagnosticLocation, TeamSource,
};

use crate::fs_team_storage::{FsTeamData, FsTeamStorage, TeamLoadMode};

/// Builds an [`AnalysisConfig`] using the built-in stdlib registry and the given grid dimensions.
pub fn analysis_config(grid: ynwa_core::region::GridDimensions) -> AnalysisConfig {
    AnalysisConfig {
        registry: StdlibRegistry::builtin(),
        grid: GridDimensions {
            columns: grid.columns,
            rows: grid.rows,
        },
    }
}

/// Compiles FootballScript team directories into ready-to-run [`TeamRecord`]s.
pub struct FsCompiledTeamRepository {
    storage: FsTeamStorage,
    config: AnalysisConfig,
}

impl FsCompiledTeamRepository {
    pub fn new(storage: FsTeamStorage, config: AnalysisConfig) -> Self {
        Self { storage, config }
    }
}

impl TeamRepository for FsCompiledTeamRepository {
    fn load_team(&self, team_id: &str) -> Result<TeamRecord, String> {
        let FsTeamData {
            display_name,
            skill_budget: _,
            preamble,
            players,
        } = self.storage.load_team(team_id)?;

        let source = TeamSource {
            preamble,
            players: players
                .iter()
                .map(|player| player.handlers.clone())
                .collect(),
        };

        let (compiled, _warnings) = match self.storage.mode() {
            TeamLoadMode::Strict => assemble_team(&source, &self.config),
            TeamLoadMode::PartialFixture => assemble_partial_team(&source, &self.config),
        }
        .map_err(format_diagnostics)?;

        let mut scripts: std::collections::HashMap<u32, String> = compiled
            .player_scripts
            .into_iter()
            .map(|player| (player.number, player.script))
            .collect();

        let records = players
            .into_iter()
            .map(|player| {
                let script = scripts.remove(&player.tactical.number).ok_or_else(|| {
                    format!(
                        "missing compiled script for player {}",
                        player.tactical.number
                    )
                })?;
                Ok(PlayerRecord {
                    static_data: player.static_data,
                    tactical: player.tactical,
                    script,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;

        Ok(TeamRecord {
            display_name,
            preamble: compiled.preamble_lua,
            players: records,
        })
    }
}

fn format_diagnostics(diagnostics: Vec<TeamDiagnostic>) -> String {
    diagnostics
        .iter()
        .map(format_diagnostic)
        .collect::<Vec<_>>()
        .join("\n")
}

fn format_diagnostic(diagnostic: &TeamDiagnostic) -> String {
    match diagnostic {
        TeamDiagnostic::Source {
            location,
            diagnostic,
        } => {
            let location = match location {
                TeamDiagnosticLocation::Preamble => "preamble".to_string(),
                TeamDiagnosticLocation::Handler { player, handler } => {
                    format!("player {player} / {}", handler.as_str())
                }
            };
            let position = diagnostic.span.start;
            format!(
                "{}: {}:{}: {}: {}",
                location,
                position.line,
                position.col,
                diagnostic.kind.code(),
                diagnostic.kind,
            )
        }
        TeamDiagnostic::Roster(error) => {
            format!("team roster: {}: {error}", error.code())
        }
    }
}
