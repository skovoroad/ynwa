use crate::ast::{BinOp, DomainLit, SortDirection, UnaryOp};
use crate::diagnostics::Span;
use crate::types::Type;
use serde::Serialize;

/// A validated, typed preamble ready for Lua code generation.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CheckedPreamble {
    pub constants: Vec<CheckedConstant>,
    pub blocks: Vec<CheckedBlock>,
}

impl CheckedPreamble {
    /// An empty preamble, usable when checking a standalone handler.
    pub fn empty() -> Self {
        Self {
            constants: Vec::new(),
            blocks: Vec::new(),
        }
    }

    pub fn has_block(&self, name: &str) -> bool {
        self.blocks.iter().any(|block| block.name == name)
    }

    pub fn constant(&self, name: &str) -> Option<&CheckedConstant> {
        self.constants.iter().find(|constant| constant.name == name)
    }
}

/// A validated, immutable preamble constant.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CheckedConstant {
    pub name: String,
    pub value: CheckedExpr,
    pub ty: Type,
    pub span: Span,
}

/// A validated preamble block.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CheckedBlock {
    pub name: String,
    pub body: Vec<CheckedStmt>,
    pub span: Span,
}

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
    Use {
        name: String,
        span: Span,
    },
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
    PreambleConst(String),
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
