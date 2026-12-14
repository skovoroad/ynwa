//! Team-level compilation: one preamble plus eleven players with seven handlers each.

use crate::ast::{Stmt, TopLevelItem};
use crate::codegen::{emit_handler, emit_preamble, HandlerKind};
use crate::diagnostics::{Diagnostic, DiagnosticKind};
use crate::ir::{CheckedExpr, CheckedExprKind, CheckedHandler, CheckedStmt};
use crate::parser::parse;
use crate::sema::{check_handler, check_preamble, AnalysisConfig};
use std::collections::{HashMap, HashSet};
use std::fmt;

/// The complete FootballScript source for a team.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamSource {
    pub preamble: String,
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

/// A fully compiled team: one preamble chunk and one script per player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledTeam {
    pub preamble_lua: String,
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

/// Which part of a team a source diagnostic originates from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TeamDiagnosticLocation {
    Preamble,
    Handler { player: u32, handler: HandlerKind },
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
    fn preamble(diagnostic: Diagnostic) -> Self {
        Self::Source {
            location: TeamDiagnosticLocation::Preamble,
            diagnostic,
        }
    }

    fn handler(player: u32, handler: HandlerKind, diagnostic: Diagnostic) -> Self {
        Self::Source {
            location: TeamDiagnosticLocation::Handler { player, handler },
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

/// Compiles an entire production team (all eleven players), failing fast on preamble errors.
pub fn assemble_team(
    source: &TeamSource,
    config: &AnalysisConfig,
) -> Result<(CompiledTeam, Vec<TeamDiagnostic>), Vec<TeamDiagnostic>> {
    assemble(source, config, RosterMode::Strict)
}

/// Compiles a partial test roster (1..=11 players), failing fast on preamble errors.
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
    let preamble_program = match parse(&source.preamble) {
        Ok(program) => program,
        Err(diagnostic) => return Err(vec![TeamDiagnostic::preamble(diagnostic)]),
    };

    let (checked_preamble, preamble_warnings) = match check_preamble(&preamble_program, config) {
        Ok(checked) => checked,
        Err(errors) => {
            return Err(errors.into_iter().map(TeamDiagnostic::preamble).collect());
        }
    };

    let mut warnings: Vec<TeamDiagnostic> = preamble_warnings
        .into_iter()
        .map(TeamDiagnostic::preamble)
        .collect();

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
            match check_handler(&program, &checked_preamble, config, Some(player_number)) {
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

    // References directly made by the 77 handlers.
    let mut used_blocks = HashSet::new();
    let mut used_constants = HashSet::new();
    for handler_slots in &checked_handlers {
        for handler in handler_slots.iter().flatten() {
            collect_stmt_references(&handler.body, &mut used_blocks, &mut used_constants);
        }
    }

    // Block -> used-block / used-constant edges within preamble bodies.
    let mut block_uses: HashMap<String, Vec<String>> = HashMap::new();
    let mut block_constants: HashMap<String, Vec<String>> = HashMap::new();
    for block in &checked_preamble.blocks {
        let mut blocks = HashSet::new();
        let mut constants = HashSet::new();
        collect_stmt_references(&block.body, &mut blocks, &mut constants);
        block_uses.insert(block.name.clone(), blocks.into_iter().collect());
        block_constants.insert(block.name.clone(), constants.into_iter().collect());
    }

    // Reachability rooted at the handlers: a block used only by another unused
    // block stays unused.
    let mut reachable_blocks = used_blocks.clone();
    let mut queue: Vec<String> = used_blocks.iter().cloned().collect();
    while let Some(name) = queue.pop() {
        if let Some(next_blocks) = block_uses.get(&name) {
            for next in next_blocks {
                if reachable_blocks.insert(next.clone()) {
                    queue.push(next.clone());
                }
            }
        }
    }

    let mut reachable_constants = used_constants;
    for block in &checked_preamble.blocks {
        if reachable_blocks.contains(&block.name) {
            if let Some(constants) = block_constants.get(&block.name) {
                reachable_constants.extend(constants.iter().cloned());
            }
        }
    }

    for item in &preamble_program.items {
        match item {
            TopLevelItem::Block(block) => {
                if !reachable_blocks.contains(&block.name.node) {
                    warnings.push(TeamDiagnostic::preamble(Diagnostic::warning(
                        block.span,
                        DiagnosticKind::UnusedPreambleBlock {
                            name: block.name.node.clone(),
                        },
                    )));
                }
            }
            TopLevelItem::Stmt(stmt) => {
                if let Stmt::Let { name, span, .. } = stmt.as_ref() {
                    if !reachable_constants.contains(&name.node) {
                        warnings.push(TeamDiagnostic::preamble(Diagnostic::warning(
                            *span,
                            DiagnosticKind::UnusedPreambleConstant {
                                name: name.node.clone(),
                            },
                        )));
                    }
                }
            }
        }
    }

    let preamble_lua = emit_preamble(&checked_preamble);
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

    Ok((
        CompiledTeam {
            preamble_lua,
            player_scripts,
        },
        warnings,
    ))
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

fn collect_stmt_references(
    statements: &[CheckedStmt],
    blocks: &mut HashSet<String>,
    constants: &mut HashSet<String>,
) {
    for statement in statements {
        collect_stmt_reference(statement, blocks, constants);
    }
}

fn collect_stmt_reference(
    statement: &CheckedStmt,
    blocks: &mut HashSet<String>,
    constants: &mut HashSet<String>,
) {
    match statement {
        CheckedStmt::Let { value, .. } => collect_expr_references(value, constants),
        CheckedStmt::Set { value, .. } => collect_expr_references(value, constants),
        CheckedStmt::If(if_stmt) => {
            collect_expr_references(&if_stmt.if_branch.condition, constants);
            collect_stmt_references(&if_stmt.if_branch.body, blocks, constants);
            for branch in &if_stmt.else_if_branches {
                collect_expr_references(&branch.condition, constants);
                collect_stmt_references(&branch.body, blocks, constants);
            }
            collect_stmt_references(&if_stmt.else_body, blocks, constants);
        }
        CheckedStmt::For(for_stmt) => {
            collect_expr_references(&for_stmt.source, constants);
            if let Some(where_clause) = &for_stmt.where_clause {
                collect_expr_references(where_clause, constants);
            }
            collect_stmt_references(&for_stmt.body, blocks, constants);
        }
        CheckedStmt::Use { name, .. } => {
            blocks.insert(name.clone());
        }
        CheckedStmt::Decision(decision) => {
            if let Some(arg) = &decision.arg {
                collect_expr_references(arg, constants);
            }
            if let Some(reason) = &decision.reason {
                collect_expr_references(reason, constants);
            }
        }
    }
}

fn collect_expr_references(expression: &CheckedExpr, constants: &mut HashSet<String>) {
    match &expression.kind {
        CheckedExprKind::Number(_)
        | CheckedExprKind::String(_)
        | CheckedExprKind::Bool(_)
        | CheckedExprKind::Domain(_)
        | CheckedExprKind::LocalVar(_)
        | CheckedExprKind::StdlibGlobal { .. } => {}
        CheckedExprKind::Unary { operand, .. } => collect_expr_references(operand, constants),
        CheckedExprKind::Binary { left, right, .. } => {
            collect_expr_references(left, constants);
            collect_expr_references(right, constants);
        }
        CheckedExprKind::PreambleConst(name) => {
            constants.insert(name.clone());
        }
        CheckedExprKind::Call { args, .. } => {
            for arg in args {
                collect_expr_references(arg, constants);
            }
        }
    }
}
