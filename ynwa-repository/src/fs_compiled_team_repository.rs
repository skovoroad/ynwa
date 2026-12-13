use ynwa_core::repository::{PlayerRecord, TeamRecord, TeamRepository};
use ynwa_fs_compiler::registry::StdlibRegistry;
use ynwa_fs_compiler::sema::{AnalysisConfig, GridDimensions};
use ynwa_fs_compiler::team::{assemble_team, TeamDiagnostic, TeamDiagnosticLocation, TeamSource};

use crate::fs_team_storage::{FsTeamData, FsTeamStorage};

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
            preamble,
            players,
        } = self.storage.load_team(team_id)?;

        let source = TeamSource {
            preamble,
            players: std::array::from_fn(|index| players[index].handlers.clone()),
        };

        let (compiled, _warnings) =
            assemble_team(&source, &self.config).map_err(format_diagnostics)?;

        let records = players
            .into_iter()
            .enumerate()
            .map(|(index, player)| PlayerRecord {
                static_data: player.static_data,
                tactical: player.tactical,
                script: compiled.player_scripts[index].clone(),
            })
            .collect();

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
    let location = match &diagnostic.location {
        TeamDiagnosticLocation::Preamble => "preamble".to_string(),
        TeamDiagnosticLocation::Handler { player, handler } => {
            format!("player {player} / {}", handler.as_str())
        }
    };
    let position = diagnostic.diagnostic.span.start;
    format!(
        "{}: {}:{}: {}: {}",
        location,
        position.line,
        position.col,
        diagnostic.diagnostic.kind.code(),
        diagnostic.diagnostic.kind,
    )
}
