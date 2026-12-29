use crate::ast::{BinOp, DomainLit, SortDirection, UnaryOp};
use crate::diagnostics::Span;
use crate::types::Type;
use serde::Serialize;

/// A validated, typed handler body.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CheckedHandler {
    pub body: Vec<CheckedStmt>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckedStmt {
    Let {
        name: String,
        value: CheckedExpr,
        span: Span,
    },
    Set {
        name: String,
        value: CheckedExpr,
        span: Span,
    },
    If(CheckedIfStmt),
    For(CheckedForStmt),
    Decision(CheckedDecisionStmt),
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CheckedIfStmt {
    pub if_branch: CheckedIfBranch,
    pub else_if_branches: Vec<CheckedIfBranch>,
    pub else_body: Vec<CheckedStmt>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CheckedIfBranch {
    pub condition: CheckedExpr,
    pub body: Vec<CheckedStmt>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CheckedForStmt {
    pub var: String,
    pub source: CheckedExpr,
    pub order_by: Option<CheckedOrderBy>,
    pub where_clause: Option<CheckedExpr>,
    pub body: Vec<CheckedStmt>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CheckedOrderBy {
    pub key: String,
    pub direction: SortDirection,
    pub lua_iterator: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CheckedDecisionStmt {
    pub lua_fn: String,
    pub arg: Option<CheckedExpr>,
    pub reason: Option<CheckedExpr>,
    pub span: Span,
}

/// A fully resolved expression carrying its inferred type.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CheckedExpr {
    pub kind: CheckedExprKind,
    pub ty: Type,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckedExprKind {
    Number(f64),
    String(String),
    Bool(bool),
    Domain(DomainLit),
    Unary {
        op: UnaryOp,
        operand: Box<CheckedExpr>,
    },
    Binary {
        op: BinOp,
        left: Box<CheckedExpr>,
        right: Box<CheckedExpr>,
    },
    LocalVar(String),
    StdlibGlobal {
        name: String,
        lua_fn: String,
    },
    Call {
        name: String,
        lua_fn: String,
        args: Vec<CheckedExpr>,
    },
}
