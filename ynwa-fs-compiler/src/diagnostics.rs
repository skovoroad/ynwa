use serde::Serialize;
use std::fmt;

/// A byte-offset + 1-based line/column position in source text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Position {
    pub offset: usize,
    pub line: u32,
    pub col: u32,
}

impl Position {
    pub fn new(offset: usize, line: u32, col: u32) -> Self {
        Self { offset, line, col }
    }
}

/// A half-open source range between two positions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Span {
    pub start: Position,
    pub end: Position,
}

impl Span {
    pub fn new(start: Position, end: Position) -> Self {
        Self { start, end }
    }
}

/// Diagnostic severity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Error,
    Warning,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Severity::Error => f.write_str("error"),
            Severity::Warning => f.write_str("warning"),
        }
    }
}

/// A single structured compiler diagnostic.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Diagnostic {
    pub severity: Severity,
    pub span: Span,
    pub kind: DiagnosticKind,
}

impl Diagnostic {
    pub fn error(span: Span, kind: DiagnosticKind) -> Self {
        Self {
            severity: Severity::Error,
            span,
            kind,
        }
    }

    pub fn warning(span: Span, kind: DiagnosticKind) -> Self {
        Self {
            severity: Severity::Warning,
            span,
            kind,
        }
    }
}

/// Machine-readable diagnostic category with structured parameters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum DiagnosticKind {
    UnexpectedCharacter { ch: char },
    InvalidToken { found: String },
    UnterminatedString,
    NewlineInString,
    DivisionNotSupported,
    ScientificNotationNotSupported,
    ExpectedToken { expected: String, found: String },
    UnexpectedToken { expected: String, found: String },
    MismatchedEndKeyword { expected: String, found: String },
    InvalidGridCell { raw: String },
    PositionalArgumentNotAllowed,
    ChainedComparisonNotAllowed,
    DuplicateForClause { clause: String },
    NestingTooDeep { max_depth: usize },
    IntegerOverflow { raw: String },
    BlockNotAllowedHere,
}

impl DiagnosticKind {
    /// Stable snake_case machine code for this diagnostic category.
    pub fn code(&self) -> &'static str {
        match self {
            DiagnosticKind::UnexpectedCharacter { .. } => "unexpected_character",
            DiagnosticKind::InvalidToken { .. } => "invalid_token",
            DiagnosticKind::UnterminatedString => "unterminated_string",
            DiagnosticKind::NewlineInString => "newline_in_string",
            DiagnosticKind::DivisionNotSupported => "division_not_supported",
            DiagnosticKind::ScientificNotationNotSupported => "scientific_notation_not_supported",
            DiagnosticKind::ExpectedToken { .. } => "expected_token",
            DiagnosticKind::UnexpectedToken { .. } => "unexpected_token",
            DiagnosticKind::MismatchedEndKeyword { .. } => "mismatched_end_keyword",
            DiagnosticKind::InvalidGridCell { .. } => "invalid_grid_cell",
            DiagnosticKind::PositionalArgumentNotAllowed => "positional_argument_not_allowed",
            DiagnosticKind::ChainedComparisonNotAllowed => "chained_comparison_not_allowed",
            DiagnosticKind::DuplicateForClause { .. } => "duplicate_for_clause",
            DiagnosticKind::NestingTooDeep { .. } => "nesting_too_deep",
            DiagnosticKind::IntegerOverflow { .. } => "integer_overflow",
            DiagnosticKind::BlockNotAllowedHere => "block_not_allowed_here",
        }
    }
}

impl fmt::Display for DiagnosticKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DiagnosticKind::UnexpectedCharacter { ch } => {
                write!(f, "unexpected character `{ch}`")
            }
            DiagnosticKind::InvalidToken { found } => write!(f, "invalid token `{found}`"),
            DiagnosticKind::UnterminatedString => f.write_str("unterminated string literal"),
            DiagnosticKind::NewlineInString => f.write_str("newline inside string literal"),
            DiagnosticKind::DivisionNotSupported => f.write_str("division is not supported"),
            DiagnosticKind::ScientificNotationNotSupported => {
                f.write_str("scientific notation is not supported")
            }
            DiagnosticKind::ExpectedToken { expected, found } => {
                write!(f, "expected {expected}, found {found}")
            }
            DiagnosticKind::UnexpectedToken { expected, found } => {
                write!(f, "expected {expected}, found {found}")
            }
            DiagnosticKind::MismatchedEndKeyword { expected, found } => {
                write!(
                    f,
                    "mismatched end keyword: expected `end {expected}`, found `end {found}`"
                )
            }
            DiagnosticKind::InvalidGridCell { raw } => write!(f, "invalid grid cell `{raw}`"),
            DiagnosticKind::PositionalArgumentNotAllowed => {
                f.write_str("positional call arguments are not allowed; use `name = expr`")
            }
            DiagnosticKind::ChainedComparisonNotAllowed => {
                f.write_str("chained comparisons are not allowed")
            }
            DiagnosticKind::DuplicateForClause { clause } => {
                write!(f, "duplicate `{clause}` clause in for loop")
            }
            DiagnosticKind::NestingTooDeep { max_depth } => {
                write!(f, "nesting depth exceeds maximum of {max_depth}")
            }
            DiagnosticKind::IntegerOverflow { raw } => {
                write!(f, "integer literal `{raw}` is too large")
            }
            DiagnosticKind::BlockNotAllowedHere => {
                f.write_str("block declarations are only allowed at the top level")
            }
        }
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} at {}:{}: {}",
            self.severity, self.span.start.line, self.span.start.col, self.kind
        )
    }
}
