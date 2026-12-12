//! Team-level compilation: one preamble plus eleven players with seven handlers each.

use crate::ast::{Stmt, TopLevelItem};
use crate::codegen::{emit_handler, emit_preamble, HandlerKind};
use crate::diagnostics::{Diagnostic, DiagnosticKind};
use crate::ir::{CheckedExpr, CheckedExprKind, CheckedHandler, CheckedStmt};
use crate::parser::parse;
use crate::sema::{check_handler, check_preamble, AnalysisConfig};
use std::collections::{HashMap, HashSet};

/// The complete FootballScript source for a team.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamSource {
    pub preamble: String,
    /// Index 0..10 corresponds to tactical number 1..=11.
    pub players: [PlayerSource; 11],
}

/// The seven reaction handlers for one player, indexed by [`HandlerKind::index`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerSource {
    handlers: [String; 7],
}

impl PlayerSource {
    pub fn new(build: impl FnMut(HandlerKind) -> String) -> Self {
        Self {
            handlers: HandlerKind::ALL.map(build),
        }
    }

    pub fn handler(&self, kind: HandlerKind) -> &str {
        &self.handlers[kind.index()]
    }
}

/// A fully compiled team: one preamble chunk and eleven player scripts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledTeam {
    pub preamble_lua: String,
    pub player_scripts: [String; 11],
}

/// Which part of a team a diagnostic originates from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TeamDiagnosticLocation {
    Preamble,
    Handler { player: u32, handler: HandlerKind },
}

/// A compiler diagnostic tagged with its team location.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamDiagnostic {
    pub location: TeamDiagnosticLocation,
    pub diagnostic: Diagnostic,
}

impl TeamDiagnostic {
    fn preamble(diagnostic: Diagnostic) -> Self {
        Self {
            location: TeamDiagnosticLocation::Preamble,
            diagnostic,
        }
    }

    fn handler(player: u32, handler: HandlerKind, diagnostic: Diagnostic) -> Self {
        Self {
            location: TeamDiagnosticLocation::Handler { player, handler },
            diagnostic,
        }
    }
}

/// Compiles an entire team, failing fast on preamble errors.
pub fn assemble_team(
    source: &TeamSource,
    config: &AnalysisConfig,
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

    let mut handler_errors = Vec::new();
    let mut checked_handlers: Vec<[Option<CheckedHandler>; 7]> =
        (0..11).map(|_| std::array::from_fn(|_| None)).collect();

    for (idx, player_source) in source.players.iter().enumerate() {
        let player_number = (idx + 1) as u32;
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

    if !handler_errors.is_empty() {
        return Err(handler_errors);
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
    let player_scripts = std::array::from_fn(|idx| {
        HandlerKind::ALL
            .iter()
            .map(|&kind| {
                emit_handler(
                    kind,
                    checked_handlers[idx][kind.index()]
                        .as_ref()
                        .expect("checked handler must be present after error-free checks"),
                )
            })
            .collect::<Vec<_>>()
            .join("\n\n")
    });

    Ok((
        CompiledTeam {
            preamble_lua,
            player_scripts,
        },
        warnings,
    ))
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
