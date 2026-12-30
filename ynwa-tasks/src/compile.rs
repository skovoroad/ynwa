use std::collections::{BTreeMap, HashMap};
use std::fmt;

use ynwa_fs_compiler::codegen::{emit_handler, HandlerKind};
use ynwa_fs_compiler::diagnostics::Diagnostic;
use ynwa_fs_compiler::ir::CheckedHandler;
use ynwa_fs_compiler::parser::parse;
use ynwa_fs_compiler::sema::{check_handler, AnalysisConfig};

use crate::expand::{compensate_diagnostic, expand_template_source};
use crate::model::{
    CompiledPlayerScript, CompiledTeam, PlayerTasks, Task, TaskTemplate, TeamTasks,
};

/// Why a task template failed validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TemplateValidationError {
    BlankName,
    Compiler(Diagnostic),
}

impl fmt::Display for TemplateValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TemplateValidationError::BlankName => f.write_str("template name must not be blank"),
            TemplateValidationError::Compiler(diagnostic) => write!(f, "{diagnostic}"),
        }
    }
}

impl std::error::Error for TemplateValidationError {}

pub fn validate_template(
    template: &TaskTemplate,
    config: &AnalysisConfig,
) -> Result<Vec<Diagnostic>, Vec<TemplateValidationError>> {
    let mut errors = Vec::new();
    if template.name.trim().is_empty() {
        errors.push(TemplateValidationError::BlankName);
    }

    let expanded = expand_template_source(&template.description, &template.code, &BTreeMap::new());
    let result = match parse(&expanded.source) {
        Ok(program) => check1_handler(&program, config, None).map(|(_handler, warnings)| warnings),
        Err(diagnostic) => Err(vec![diagnostic]),
    };

    match result {
        Ok(warnings) => {
            if errors.is_empty() {
                Ok(warnings
                    .into_iter()
                    .map(|diagnostic| {
                        compensate_diagnostic(
                            diagnostic,
                            expanded.prefix_lines,
                            expanded.prefix_bytes,
                        )
                    })
                    .collect())
            } else {
                Err(errors)
            }
        }
        Err(diagnostics) => {
            errors.extend(diagnostics.into_iter().map(|diagnostic| {
                TemplateValidationError::Compiler(compensate_diagnostic(
                    diagnostic,
                    expanded.prefix_lines,
                    expanded.prefix_bytes,
                ))
            }));
            Err(errors)
        }
    }
}

pub fn validate_inline_code(
    code: &str,
    config: &AnalysisConfig,
    current_player: Option<u32>,
) -> Result<Vec<Diagnostic>, Vec<Diagnostic>> {
    let program = parse(code).map_err(|diagnostic| vec![diagnostic])?;
    check_handler(&program, config, current_player).map(|(_handler, warnings)| warnings)
}

/// A team roster validation error, independent of any FootballScript source location.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RosterError {
    Empty,
    NumberOutOfRange { number: u32 },
    DuplicateNumber { number: u32 },
    MissingPlayer { number: u32 },
}

impl RosterError {
    pub fn code(&self) -> &'static str {
        match self {
            RosterError::Empty => "empty_team_roster",
            RosterError::NumberOutOfRange { .. } => "player_number_out_of_range",
            RosterError::DuplicateNumber { .. } => "duplicate_player_number",
            RosterError::MissingPlayer { .. } => "missing_player",
        }
    }
}

impl fmt::Display for RosterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RosterError::Empty => f.write_str("team roster must contain at least one player"),
            RosterError::NumberOutOfRange { number } => {
                write!(f, "player number {number} is outside the range 1..11")
            }
            RosterError::DuplicateNumber { number } => {
                write!(f, "duplicate player number {number} in team roster")
            }
            RosterError::MissingPlayer { number } => {
                write!(f, "team roster is missing player number {number}")
            }
        }
    }
}

impl std::error::Error for RosterError {}

/// Which player handler a diagnostic originates from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskDiagnosticLocation {
    pub player: u32,
    pub handler: HandlerKind,
}

/// Either a FootballScript diagnostic tagged with its team location, an unknown template, or a roster error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TeamTaskDiagnostic {
    Source {
        location: TaskDiagnosticLocation,
        diagnostic: Diagnostic,
    },
    UnknownTemplate {
        location: TaskDiagnosticLocation,
        template_id: String,
    },
    Roster(RosterError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RosterMode {
    Strict,
    PartialFixture,
}

pub fn compile_team(
    team: &TeamTasks,
    templates: &HashMap<String, TaskTemplate>,
    config: &AnalysisConfig,
) -> Result<(CompiledTeam, Vec<TeamTaskDiagnostic>), Vec<TeamTaskDiagnostic>> {
    assemble(team, templates, config, RosterMode::Strict)
}

pub fn compile_partial_team(
    team: &TeamTasks,
    templates: &HashMap<String, TaskTemplate>,
    config: &AnalysisConfig,
) -> Result<(CompiledTeam, Vec<TeamTaskDiagnostic>), Vec<TeamTaskDiagnostic>> {
    assemble(team, templates, config, RosterMode::PartialFixture)
}

fn assemble(
    team: &TeamTasks,
    templates: &HashMap<String, TaskTemplate>,
    config: &AnalysisConfig,
    roster_mode: RosterMode,
) -> Result<(CompiledTeam, Vec<TeamTaskDiagnostic>), Vec<TeamTaskDiagnostic>> {
    let mut players: Vec<&PlayerTasks> = team.players.iter().collect();
    players.sort_by_key(|player| player.number());

    let mut errors: Vec<TeamTaskDiagnostic> = validate_roster(&players, roster_mode)
        .into_iter()
        .map(TeamTaskDiagnostic::Roster)
        .collect();
    let mut warnings = Vec::new();
    let mut checked_handlers: Vec<[Option<CheckedHandler>; 7]> = players
        .iter()
        .map(|_| std::array::from_fn(|_| None))
        .collect();

    for (index, player) in players.iter().enumerate() {
        let player_number = player.number();
        for kind in HandlerKind::ALL {
            let location = TaskDiagnosticLocation {
                player: player_number,
                handler: kind,
            };
            let (source, prefix_lines, prefix_bytes) = match player.task(kind) {
                Task::Templated {
                    template_id,
                    params,
                } => {
                    let Some(template) = templates.get(template_id) else {
                        errors.push(TeamTaskDiagnostic::UnknownTemplate {
                            location,
                            template_id: template_id.clone(),
                        });
                        continue;
                    };
                    let expanded =
                        expand_template_source(&template.description, &template.code, params);
                    (
                        expanded.source,
                        expanded.prefix_lines,
                        expanded.prefix_bytes,
                    )
                }
                Task::InlineCode { code } => (code.clone(), 0, 0),
            };

            let program = match parse(&source) {
                Ok(program) => program,
                Err(diagnostic) => {
                    errors.push(TeamTaskDiagnostic::Source {
                        location,
                        diagnostic: compensate_diagnostic(diagnostic, prefix_lines, prefix_bytes),
                    });
                    continue;
                }
            };

            match check_handler(&program, config, Some(player_number)) {
                Ok((handler, handler_warnings)) => {
                    warnings.extend(handler_warnings.into_iter().map(|diagnostic| {
                        TeamTaskDiagnostic::Source {
                            location: location.clone(),
                            diagnostic: compensate_diagnostic(
                                diagnostic,
                                prefix_lines,
                                prefix_bytes,
                            ),
                        }
                    }));
                    checked_handlers[index][kind.index()] = Some(handler);
                }
                Err(diagnostics) => {
                    errors.extend(diagnostics.into_iter().map(|diagnostic| {
                        TeamTaskDiagnostic::Source {
                            location: location.clone(),
                            diagnostic: compensate_diagnostic(
                                diagnostic,
                                prefix_lines,
                                prefix_bytes,
                            ),
                        }
                    }));
                }
            }
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    let player_scripts = players
        .iter()
        .enumerate()
        .map(|(index, player)| CompiledPlayerScript {
            number: player.number(),
            script: HandlerKind::ALL
                .iter()
                .map(|&kind| {
                    emit_handler(
                        kind,
                        checked_handlers[index][kind.index()]
                            .as_ref()
                            .expect("checked handler must be present after error-free checks"),
                    )
                })
                .collect::<Vec<_>>()
                .join("\n\n"),
        })
        .collect();

    Ok((CompiledTeam { player_scripts }, warnings))
}

fn validate_roster(players: &[&PlayerTasks], mode: RosterMode) -> Vec<RosterError> {
    let mut errors = Vec::new();
    if players.is_empty() {
        errors.push(RosterError::Empty);
        return errors;
    }

    let mut counts: HashMap<u32, usize> = HashMap::new();
    for player in players {
        let number = player.number();
        *counts.entry(number).or_insert(0) += 1;
        if !(1..=11).contains(&number) {
            errors.push(RosterError::NumberOutOfRange { number });
        }
    }

    let mut numbers: Vec<u32> = counts.keys().copied().collect();
    numbers.sort_unstable();
    for number in &numbers {
        if counts[number] > 1 {
            errors.push(RosterError::DuplicateNumber { number: *number });
        }
    }

    if mode == RosterMode::Strict {
        for number in 1..=11 {
            if !counts.contains_key(&number) {
                errors.push(RosterError::MissingPlayer { number });
            }
        }
    }

    errors
}
