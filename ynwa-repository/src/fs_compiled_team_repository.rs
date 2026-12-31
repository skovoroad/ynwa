use std::collections::{BTreeMap, HashMap};

use ynwa_core::repository::{PlayerRecord, TeamRecord, TeamRepository};
use ynwa_fs_compiler::codegen::HandlerKind;
use ynwa_fs_compiler::registry::StdlibRegistry;
use ynwa_fs_compiler::sema::{AnalysisConfig, GridDimensions};
use ynwa_tasks::{
    compile_partial_team, compile_team, Task, TaskTemplate, TeamTaskDiagnostic, TeamTasks,
};

use crate::fs_team_storage::{FsTeamData, FsTeamStorage, TeamLoadMode};
use crate::task_template_storage::TaskTemplateStorage;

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

/// Compiles task-based team directories into ready-to-run [`TeamRecord`]s.
pub struct FsCompiledTeamRepository {
    storage: FsTeamStorage,
    templates: TaskTemplateStorage,
    config: AnalysisConfig,
}

impl FsCompiledTeamRepository {
    pub fn new(
        storage: FsTeamStorage,
        templates: TaskTemplateStorage,
        config: AnalysisConfig,
    ) -> Self {
        Self {
            storage,
            templates,
            config,
        }
    }
}

impl TeamRepository for FsCompiledTeamRepository {
    fn load_team(&self, team_id: &str) -> Result<TeamRecord, String> {
        let FsTeamData {
            display_name,
            skill_budget: _,
            players,
        } = self.storage.load_team(team_id)?;

        let templates = self.load_referenced_templates(&players)?;
        let team_tasks = TeamTasks {
            players: players.iter().map(|player| player.tasks.clone()).collect(),
        };
        let (compiled, _warnings) = match self.storage.mode() {
            TeamLoadMode::Strict => compile_team(&team_tasks, &templates, &self.config),
            TeamLoadMode::PartialFixture => {
                compile_partial_team(&team_tasks, &templates, &self.config)
            }
        }
        .map_err(format_diagnostics)?;

        let mut scripts: HashMap<u32, String> = compiled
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
            players: records,
        })
    }
}

impl FsCompiledTeamRepository {
    fn load_referenced_templates(
        &self,
        players: &[crate::fs_team_storage::FsPlayerData],
    ) -> Result<HashMap<String, TaskTemplate>, String> {
        let mut referenced: BTreeMap<String, ()> = BTreeMap::new();
        for player in players {
            for kind in HandlerKind::ALL {
                if let Task::Templated { template_id, .. } = player.tasks.task(kind) {
                    referenced.insert(template_id.clone(), ());
                }
            }
        }

        let mut templates = HashMap::new();
        for template_id in referenced.into_keys() {
            if let Some(template) = self.templates.load_referenced_template(&template_id)? {
                templates.insert(template_id, template);
            }
        }
        Ok(templates)
    }
}

fn format_diagnostics(diagnostics: Vec<TeamTaskDiagnostic>) -> String {
    diagnostics
        .iter()
        .map(format_diagnostic)
        .collect::<Vec<_>>()
        .join("\n")
}

fn format_diagnostic(diagnostic: &TeamTaskDiagnostic) -> String {
    match diagnostic {
        TeamTaskDiagnostic::Source {
            location,
            diagnostic,
        } => {
            let location = format!("player {} / {}", location.player, location.handler.as_str());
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
        TeamTaskDiagnostic::UnknownTemplate {
            location,
            template_id,
        } => format!(
            "player {} / {}: unknown template `{}`: unknown_template",
            location.player,
            location.handler.as_str(),
            template_id
        ),
        TeamTaskDiagnostic::Roster(error) => {
            format!("team roster: {}: {error}", error.code())
        }
    }
}
