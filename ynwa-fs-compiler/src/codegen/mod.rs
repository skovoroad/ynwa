//! Deterministic Lua 5.4 code generation from validated FootballScript IR.

use crate::ast::{BinOp, DomainLit, PlayerList, PlayerSide, UnaryOp};
use crate::ir::{
    CheckedBlock, CheckedDecisionStmt, CheckedExpr, CheckedExprKind, CheckedForStmt,
    CheckedHandler, CheckedIfStmt, CheckedPreamble, CheckedStmt,
};
use crate::types::Type;
use serde::Serialize;
use std::fmt;
use std::str::FromStr;

/// One of the seven reaction handlers a player script must provide.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HandlerKind {
    IHaveBall,
    BallIsFree,
    TeamHasBall,
    OpponentHasBall,
    TeamHasSetPiece,
    OpponentHasSetPiece,
    IHaveSetPiece,
}

impl HandlerKind {
    pub const ALL: [HandlerKind; 7] = [
        HandlerKind::IHaveBall,
        HandlerKind::BallIsFree,
        HandlerKind::TeamHasBall,
        HandlerKind::OpponentHasBall,
        HandlerKind::TeamHasSetPiece,
        HandlerKind::OpponentHasSetPiece,
        HandlerKind::IHaveSetPiece,
    ];

    pub fn index(self) -> usize {
        match self {
            HandlerKind::IHaveBall => 0,
            HandlerKind::BallIsFree => 1,
            HandlerKind::TeamHasBall => 2,
            HandlerKind::OpponentHasBall => 3,
            HandlerKind::TeamHasSetPiece => 4,
            HandlerKind::OpponentHasSetPiece => 5,
            HandlerKind::IHaveSetPiece => 6,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            HandlerKind::IHaveBall => "i_have_ball",
            HandlerKind::BallIsFree => "ball_is_free",
            HandlerKind::TeamHasBall => "team_has_ball",
            HandlerKind::OpponentHasBall => "opponent_has_ball",
            HandlerKind::TeamHasSetPiece => "team_has_set_piece",
            HandlerKind::OpponentHasSetPiece => "opponent_has_set_piece",
            HandlerKind::IHaveSetPiece => "i_have_set_piece",
        }
    }
}

impl FromStr for HandlerKind {
    type Err = UnknownHandlerKind;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "i_have_ball" => Ok(HandlerKind::IHaveBall),
            "ball_is_free" => Ok(HandlerKind::BallIsFree),
            "team_has_ball" => Ok(HandlerKind::TeamHasBall),
            "opponent_has_ball" => Ok(HandlerKind::OpponentHasBall),
            "team_has_set_piece" => Ok(HandlerKind::TeamHasSetPiece),
            "opponent_has_set_piece" => Ok(HandlerKind::OpponentHasSetPiece),
            "i_have_set_piece" => Ok(HandlerKind::IHaveSetPiece),
            _ => Err(UnknownHandlerKind {
                name: s.to_string(),
            }),
        }
    }
}

/// A handler name that is not one of the seven reaction handlers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownHandlerKind {
    pub name: String,
}

impl fmt::Display for UnknownHandlerKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown handler kind `{}`", self.name)
    }
}

impl std::error::Error for UnknownHandlerKind {}

/// Lowers a validated preamble into standalone Lua defining its constants and blocks.
pub fn emit_preamble(preamble: &CheckedPreamble) -> String {
    let mut writer = LuaWriter::new();
    for constant in &preamble.constants {
        let value = emit_expr(&constant.value);
        writer.line(&format!(
            "function _fs_c_{}() return {value} end",
            constant.name
        ));
    }
    for block in &preamble.blocks {
        emit_block(block, &mut writer);
    }
    writer.output
}

/// Lowers a validated handler body into a named global Lua handler function.
pub fn emit_handler(kind: HandlerKind, handler: &CheckedHandler) -> String {
    let mut writer = LuaWriter::new();
    writer.line(&format!("function {}()", kind.as_str()));
    writer.indent += 1;
    for stmt in &handler.body {
        emit_stmt(stmt, &mut writer);
    }
    writer.indent -= 1;
    writer.line("end");
    writer.output
}

/// Accumulates generated Lua while tracking indentation and `_fs_tN` nesting depth.
struct LuaWriter {
    output: String,
    indent: usize,
    temp_depth: usize,
}

impl LuaWriter {
    fn new() -> Self {
        Self {
            output: String::new(),
            indent: 0,
            temp_depth: 0,
        }
    }

    fn line(&mut self, text: &str) {
        for _ in 0..self.indent {
            self.output.push_str("    ");
        }
        self.output.push_str(text);
        self.output.push('\n');
    }
}

fn emit_block(block: &CheckedBlock, writer: &mut LuaWriter) {
    writer.line(&format!("function _fs_blk_{}()", block.name));
    writer.indent += 1;
    for stmt in &block.body {
        emit_stmt(stmt, writer);
    }
    writer.indent -= 1;
    writer.line("end");
}

fn emit_stmt(stmt: &CheckedStmt, writer: &mut LuaWriter) {
    match stmt {
        CheckedStmt::Let { name, value, .. } => {
            writer.line(&format!("local _fs_v_{name} = {}", emit_expr(value)));
        }
        CheckedStmt::Set { name, value, .. } => {
            writer.line(&format!("_fs_v_{name} = {}", emit_expr(value)));
        }
        CheckedStmt::If(if_stmt) => emit_if(if_stmt, writer),
        CheckedStmt::For(for_stmt) => emit_for(for_stmt, writer),
        CheckedStmt::Use { name, .. } => emit_use(name, writer),
        CheckedStmt::Decision(decision) => {
            writer.line(&format!("return {}", emit_decision(decision)));
        }
    }
}

fn emit_if(if_stmt: &CheckedIfStmt, writer: &mut LuaWriter) {
    writer.line(&format!(
        "if {} then",
        emit_expr(&if_stmt.if_branch.condition)
    ));
    writer.indent += 1;
    for stmt in &if_stmt.if_branch.body {
        emit_stmt(stmt, writer);
    }
    writer.indent -= 1;
    for branch in &if_stmt.else_if_branches {
        writer.line(&format!("elseif {} then", emit_expr(&branch.condition)));
        writer.indent += 1;
        for stmt in &branch.body {
            emit_stmt(stmt, writer);
        }
        writer.indent -= 1;
    }
    if !if_stmt.else_body.is_empty() {
        writer.line("else");
        writer.indent += 1;
        for stmt in &if_stmt.else_body {
            emit_stmt(stmt, writer);
        }
        writer.indent -= 1;
    }
    writer.line("end");
}

fn emit_for(for_stmt: &CheckedForStmt, writer: &mut LuaWriter) {
    let var = format!("_fs_v_{}", for_stmt.var);
    match (&for_stmt.order_by, &for_stmt.where_clause) {
        (None, None) => {
            writer.line(&format!(
                "for {var} in each({}) do",
                emit_expr(&for_stmt.source)
            ));
            writer.indent += 1;
            for stmt in &for_stmt.body {
                emit_stmt(stmt, writer);
            }
            writer.indent -= 1;
            writer.line("end");
        }
        (None, Some(where_clause)) => {
            writer.line(&format!(
                "for {var} in each({}) do",
                emit_expr(&for_stmt.source)
            ));
            writer.indent += 1;
            writer.line(&format!("if {} then", emit_expr(where_clause)));
            writer.indent += 1;
            for stmt in &for_stmt.body {
                emit_stmt(stmt, writer);
            }
            writer.indent -= 1;
            writer.line("end");
            writer.indent -= 1;
            writer.line("end");
        }
        (Some(order_by), None) => {
            writer.line(&format!(
                "for {var} in {}({}) do",
                order_by.lua_iterator,
                emit_expr(&for_stmt.source)
            ));
            writer.indent += 1;
            for stmt in &for_stmt.body {
                emit_stmt(stmt, writer);
            }
            writer.indent -= 1;
            writer.line("end");
        }
        (Some(order_by), Some(where_clause)) => {
            writer.temp_depth += 1;
            let temp = format!("_fs_t{}", writer.temp_depth);
            writer.line("do");
            writer.indent += 1;
            writer.line(&format!("local {temp} = {{}}"));
            writer.line(&format!(
                "for {var} in each({}) do",
                emit_expr(&for_stmt.source)
            ));
            writer.indent += 1;
            writer.line(&format!("if {} then", emit_expr(where_clause)));
            writer.indent += 1;
            writer.line(&format!("{temp}[#{temp} + 1] = {var}"));
            writer.indent -= 1;
            writer.line("end");
            writer.indent -= 1;
            writer.line("end");
            writer.line(&format!(
                "for {var} in {}({temp}) do",
                order_by.lua_iterator
            ));
            writer.indent += 1;
            for stmt in &for_stmt.body {
                emit_stmt(stmt, writer);
            }
            writer.indent -= 1;
            writer.line("end");
            writer.indent -= 1;
            writer.line("end");
            writer.temp_depth -= 1;
        }
    }
}

fn emit_use(name: &str, writer: &mut LuaWriter) {
    writer.line("do");
    writer.indent += 1;
    writer.line(&format!("local _fs_d = _fs_blk_{name}()"));
    writer.line("if _fs_d ~= nil then");
    writer.indent += 1;
    writer.line("return _fs_d");
    writer.indent -= 1;
    writer.line("end");
    writer.indent -= 1;
    writer.line("end");
}

fn emit_decision(decision: &CheckedDecisionStmt) -> String {
    match (&decision.arg, &decision.reason) {
        (None, None) => format!("{}()", decision.lua_fn),
        (None, Some(reason)) => format!("{}({})", decision.lua_fn, emit_expr(reason)),
        (Some(arg), None) => format!("{}({})", decision.lua_fn, emit_expr(arg)),
        (Some(arg), Some(reason)) => {
            format!(
                "{}({}, {})",
                decision.lua_fn,
                emit_expr(arg),
                emit_expr(reason)
            )
        }
    }
}

fn emit_expr(expr: &CheckedExpr) -> String {
    match &expr.kind {
        CheckedExprKind::Number(value) => format_number(*value),
        CheckedExprKind::String(value) => emit_string(value),
        CheckedExprKind::Bool(value) => value.to_string(),
        CheckedExprKind::Domain(lit) => emit_domain(lit),
        CheckedExprKind::Unary { op, operand } => emit_unary(*op, operand),
        CheckedExprKind::Binary { op, left, right } => emit_binary(*op, left, right),
        CheckedExprKind::LocalVar(name) => format!("_fs_v_{name}"),
        CheckedExprKind::PreambleConst(name) => format!("_fs_c_{name}()"),
        CheckedExprKind::StdlibGlobal { lua_fn, .. } => format!("{lua_fn}()"),
        CheckedExprKind::Call { lua_fn, args, .. } => {
            let args = args.iter().map(emit_expr).collect::<Vec<_>>().join(", ");
            format!("{lua_fn}({args})")
        }
    }
}

fn emit_domain(lit: &DomainLit) -> String {
    match lit {
        DomainLit::Player { side, number, .. } => {
            let constructor = match side {
                PlayerSide::Teammate => "teammate",
                PlayerSide::Opponent => "opponent",
            };
            format!("{constructor}({number})")
        }
        DomainLit::Region { from, to, .. } => {
            format!("region(\"{}\", \"{}\")", from.raw, to.raw)
        }
        DomainLit::PlayerList(list) => {
            let constructor = match list.side {
                PlayerSide::Teammate => "teammates",
                PlayerSide::Opponent => "opponents",
            };
            match &list.players {
                PlayerList::All => format!("{constructor}()"),
                PlayerList::Explicit(numbers) => {
                    let numbers = numbers
                        .iter()
                        .map(|number| number.to_string())
                        .collect::<Vec<_>>()
                        .join(", ");
                    format!("{constructor}({{{numbers}}})")
                }
            }
        }
    }
}

fn emit_unary(op: UnaryOp, operand: &CheckedExpr) -> String {
    match op {
        UnaryOp::Neg => {
            let mut negations = 1;
            let mut inner = operand;
            while let CheckedExprKind::Unary {
                op: UnaryOp::Neg,
                operand: next,
            } = &inner.kind
            {
                negations += 1;
                inner = next;
            }
            let inner_lua = emit_expr(inner);
            let mut output = String::new();
            for _ in 0..negations {
                output.push_str("(-");
            }
            output.push('(');
            output.push_str(&inner_lua);
            output.push(')');
            for _ in 0..negations {
                output.push(')');
            }
            output
        }
        UnaryOp::Not => format!("(not {})", emit_expr(operand)),
    }
}

fn emit_binary(op: BinOp, left: &CheckedExpr, right: &CheckedExpr) -> String {
    match op {
        BinOp::Add => {
            let symbol = if left.ty == Type::String { ".." } else { "+" };
            format!("({} {symbol} {})", emit_expr(left), emit_expr(right))
        }
        BinOp::Sub => format!("({} - {})", emit_expr(left), emit_expr(right)),
        BinOp::Mul => format!("({} * {})", emit_expr(left), emit_expr(right)),
        BinOp::Or => format!("({} or {})", emit_expr(left), emit_expr(right)),
        BinOp::And => format!("({} and {})", emit_expr(left), emit_expr(right)),
        BinOp::Eq => emit_equality(left, right, true),
        BinOp::NotEq => emit_equality(left, right, false),
        BinOp::Lt => format!("({} < {})", emit_expr(left), emit_expr(right)),
        BinOp::Le => format!("({} <= {})", emit_expr(left), emit_expr(right)),
        BinOp::Gt => format!("({} > {})", emit_expr(left), emit_expr(right)),
        BinOp::Ge => format!("({} >= {})", emit_expr(left), emit_expr(right)),
        BinOp::In => format!("is_in_area({}, {})", emit_expr(left), emit_expr(right)),
    }
}

fn emit_equality(left: &CheckedExpr, right: &CheckedExpr, positive: bool) -> String {
    match left.ty {
        Type::Boolean | Type::String => {
            let operator = if positive { "==" } else { "~=" };
            format!("({} {operator} {})", emit_expr(left), emit_expr(right))
        }
        other => {
            let helper = format!("eq_{}", other.as_str());
            if positive {
                format!("{helper}({}, {})", emit_expr(left), emit_expr(right))
            } else {
                format!("(not {helper}({}, {}))", emit_expr(left), emit_expr(right))
            }
        }
    }
}

fn emit_string(value: &str) -> String {
    let mut output = String::with_capacity(value.len() + 2);
    output.push('"');
    for ch in value.chars() {
        match ch {
            '\\' => output.push_str("\\\\"),
            '"' => output.push_str("\\\""),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\0' => output.push_str("\\0"),
            other => output.push(other),
        }
    }
    output.push('"');
    output
}

fn format_number(value: f64) -> String {
    if value == 0.0 {
        "0".to_string()
    } else {
        value.to_string()
    }
}

#[cfg(test)]
#[path = "codegen_tests.rs"]
mod tests;
