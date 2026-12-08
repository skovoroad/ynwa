use crate::diagnostics::Span;
use serde::Serialize;

/// A value paired with the source range it came from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Spanned<T> {
    pub node: T,
    pub span: Span,
}

impl<T> Spanned<T> {
    pub fn new(node: T, span: Span) -> Self {
        Self { node, span }
    }
}

/// A parsed FootballScript program: an ordered mix of blocks and statements.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Program {
    pub items: Vec<TopLevelItem>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TopLevelItem {
    Block(BlockDecl),
    Stmt(Box<Stmt>),
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BlockDecl {
    pub name: Spanned<String>,
    pub body: Vec<Stmt>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Stmt {
    Let {
        name: Spanned<String>,
        value: Expr,
        span: Span,
    },
    Set {
        name: Spanned<String>,
        value: Expr,
        span: Span,
    },
    If(IfStmt),
    For(ForStmt),
    Use {
        name: Spanned<String>,
        span: Span,
    },
    Decision(DecisionStmt),
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct IfStmt {
    pub if_branch: IfBranch,
    pub else_if_branches: Vec<IfBranch>,
    pub else_body: Vec<Stmt>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct IfBranch {
    pub condition: Expr,
    pub body: Vec<Stmt>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ForStmt {
    pub var: Spanned<String>,
    pub source: Expr,
    pub order_by: Option<OrderBy>,
    pub where_clause: Option<Expr>,
    pub body: Vec<Stmt>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OrderBy {
    pub key: Spanned<String>,
    pub direction: SortDirection,
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SortDirection {
    Asc,
    Desc,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DecisionStmt {
    pub action: Spanned<String>,
    pub arg: Option<Expr>,
    pub reason: Option<Expr>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ExprKind {
    Number(f64),
    String(String),
    Bool(bool),
    Ident(String),
    Domain(DomainLit),
    Call(CallExpr),
    Unary {
        op: UnaryOp,
        operand: Box<Expr>,
    },
    Binary {
        op: BinOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BinOp {
    Or,
    And,
    Eq,
    NotEq,
    Lt,
    Le,
    Gt,
    Ge,
    In,
    Add,
    Sub,
    Mul,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum UnaryOp {
    Neg,
    Not,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CallExpr {
    pub name: Spanned<String>,
    pub args: Vec<NamedArg>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NamedArg {
    pub name: Spanned<String>,
    pub value: Expr,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DomainLit {
    Player {
        side: PlayerSide,
        number: u32,
        span: Span,
    },
    Region {
        from: GridCell,
        to: GridCell,
        span: Span,
    },
    PlayerList(PlayerListLit),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PlayerSide {
    Teammate,
    Opponent,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GridCell {
    pub raw: String,
    pub col: u32,
    pub row: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlayerListLit {
    pub side: PlayerSide,
    pub players: PlayerList,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PlayerList {
    All,
    Explicit(Vec<u32>),
}
