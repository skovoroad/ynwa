//! Team-level compilation: eleven players with seven handlers each.

use crate::codegen::{emit_handler, HandlerKind};
use crate::diagnostics::Diagnostic;
use crate::ir::CheckedHandler;
use crate::parser::parse;
use crate::sema::{check_handler, AnalysisConfig};
use std::collections::HashMap;
use std::fmt;

/// The complete FootballScript source for a team.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamSource {
    pub players: Vec<PlayerSource>,
}

/// The seven reaction handlers for one player, indexed by [`HandlerKind::index`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerSource {
    number: u32,
    handlers: [String; 7],
}

impl PlayerSource {
    pub fn new(number: u32, build: impl FnMut(HandlerKind) -> String) -> Self {
        Self {
            number,
            handlers: HandlerKind::ALL.map(build),
        }
    }

    pub fn number(&self) -> u32 {
        self.number
    }

    pub fn handler(&self, kind: HandlerKind) -> &str {
        &self.handlers[kind.index()]
    }
}

/// One compiled player script tagged with its squad number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledPlayerScript {
    pub number: u32,
    pub script: String,
}

/// A fully compiled team: one script per player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledTeam {
    pub player_scripts: Vec<CompiledPlayerScript>,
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

/// Which player handler a source diagnostic originates from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamDiagnosticLocation {
    pub player: u32,
    pub handler: HandlerKind,
}

/// Either a FootballScript diagnostic tagged with its team location or a roster error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TeamDiagnostic {
    Source {
        location: TeamDiagnosticLocation,
        diagnostic: Diagnostic,
    },
    Roster(RosterError),
}

impl TeamDiagnostic {
    fn handler(player: u32, handler: HandlerKind, diagnostic: Diagnostic) -> Self {
        Self::Source {
            location: TeamDiagnosticLocation { player, handler },
            diagnostic,
        }
    }

    fn roster(error: RosterError) -> Self {
        Self::Roster(error)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RosterMode {
    Strict,
    PartialFixture,
}

/// Compiles an entire production team (all eleven players).
pub fn assemble_team(
    source: &TeamSource,
    config: &AnalysisConfig,
) -> Result<(CompiledTeam, Vec<TeamDiagnostic>), Vec<TeamDiagnostic>> {
    assemble(source, config, RosterMode::Strict)
}

/// Compiles a partial test roster (1..=11 players).
pub fn assemble_partial_team(
    source: &TeamSource,
    config: &AnalysisConfig,
) -> Result<(CompiledTeam, Vec<TeamDiagnostic>), Vec<TeamDiagnostic>> {
    assemble(source, config, RosterMode::PartialFixture)
}

fn assemble(
    source: &TeamSource,
    config: &AnalysisConfig,
    roster_mode: RosterMode,
) -> Result<(CompiledTeam, Vec<TeamDiagnostic>), Vec<TeamDiagnostic>> {
    let mut warnings: Vec<TeamDiagnostic> = Vec::new();
    let (players, mut roster_errors) = validate_roster(&source.players, roster_mode);
    let mut handler_errors = Vec::new();
    let mut checked_handlers: Vec<[Option<CheckedHandler>; 7]> = players
        .iter()
        .map(|_| std::array::from_fn(|_| None))
        .collect();

    for (idx, player_source) in players.iter().enumerate() {
        let player_number = player_source.number();
        for kind in HandlerKind::ALL {
            let program = match parse(player_source.handler(kind)) {
                Ok(program) => program,
                Err(diagnostic) => {
                    handler_errors.push(TeamDiagnostic::handler(player_number, kind, diagnostic));
                    continue;
                }
            };
            match check_handler(&program, config, Some(player_number)) {
                Ok((handler, handler_warnings)) => {
                    warnings.extend(handler_warnings.into_iter().map(|diagnostic| {
                        TeamDiagnostic::handler(player_number, kind, diagnostic)
                    }));
                    checked_handlers[idx][kind.index()] = Some(handler);
                }
                Err(errors) => {
                    handler_errors.extend(errors.into_iter().map(|diagnostic| {
                        TeamDiagnostic::handler(player_number, kind, diagnostic)
                    }));
                }
            }
        }
    }

    if !roster_errors.is_empty() || !handler_errors.is_empty() {
        roster_errors.extend(handler_errors);
        return Err(roster_errors);
    }

    let player_scripts = checked_handlers
        .iter()
        .enumerate()
        .map(|(idx, slots)| CompiledPlayerScript {
            number: players[idx].number(),
            script: HandlerKind::ALL
                .iter()
                .map(|&kind| {
                    emit_handler(
                        kind,
                        slots[kind.index()]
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

fn validate_roster(
    players: &[PlayerSource],
    mode: RosterMode,
) -> (Vec<&PlayerSource>, Vec<TeamDiagnostic>) {
    let mut errors = Vec::new();
    if players.is_empty() {
        errors.push(TeamDiagnostic::roster(RosterError::Empty));
    } else {
        let mut counts: HashMap<u32, usize> = HashMap::new();
        for player in players {
            *counts.entry(player.number()).or_insert(0) += 1;
            if !(1..=11).contains(&player.number()) {
                errors.push(TeamDiagnostic::roster(RosterError::NumberOutOfRange {
                    number: player.number(),
                }));
            }
        }

        let mut numbers: Vec<u32> = counts.keys().copied().collect();
        numbers.sort_unstable();
        for number in &numbers {
            if counts[number] > 1 {
                errors.push(TeamDiagnostic::roster(RosterError::DuplicateNumber {
                    number: *number,
                }));
            }
        }

        if mode == RosterMode::Strict {
            for number in 1..=11 {
                if !counts.contains_key(&number) {
                    errors.push(TeamDiagnostic::roster(RosterError::MissingPlayer {
                        number,
                    }));
                }
            }
        }
    }

    let mut ordered: Vec<&PlayerSource> = players.iter().collect();
    ordered.sort_by_key(|player| player.number());
    (ordered, errors)
}
