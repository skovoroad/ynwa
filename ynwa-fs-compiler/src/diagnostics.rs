use crate::ast::{BinOp, UnaryOp};
use crate::types::Type;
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
    UnexpectedCharacter {
        ch: char,
    },
    InvalidToken {
        found: String,
    },
    UnterminatedString,
    NewlineInString,
    DivisionNotSupported,
    ScientificNotationNotSupported,
    ExpectedToken {
        expected: String,
        found: String,
    },
    UnexpectedToken {
        expected: String,
        found: String,
    },
    MismatchedEndKeyword {
        expected: String,
        found: String,
    },
    InvalidGridCell {
        raw: String,
    },
    PositionalArgumentNotAllowed,
    ChainedComparisonNotAllowed,
    DuplicateForClause {
        clause: String,
    },
    NestingTooDeep {
        max_depth: usize,
    },
    IntegerOverflow {
        raw: String,
    },
    BlockNotAllowedHere,

    // File-role validation.
    TopLevelStatementInPreamble {
        statement: String,
    },
    NonLiteralPreambleConstant,
    BlockNotAllowedInHandler,

    // Name resolution, scoping, and symbol roles.
    UnknownIdentifier {
        name: String,
    },
    UnknownFunction {
        name: String,
    },
    UnknownAction {
        name: String,
    },
    UnknownUseBlock {
        name: String,
    },
    UnknownOrderByKey {
        name: String,
    },
    SymbolUsedInWrongRole {
        name: String,
        actual_role: String,
        expected_role: String,
    },
    DuplicateBlockName {
        name: String,
    },
    DuplicateConstantName {
        name: String,
    },
    DuplicateVariable {
        name: String,
    },
    NameConflictsWithStdlib {
        name: String,
    },
    NameConflictsWithPreambleBlock {
        name: String,
    },
    NameConflictsWithPreambleConstant {
        name: String,
    },
    CannotAssignToUndeclaredVariable {
        name: String,
    },
    CannotAssignToLoopVariable {
        name: String,
    },
    CannotAssignToPreambleConstant {
        name: String,
    },
    CannotAssignToStdlibGlobal {
        name: String,
    },

    // Call and decision arguments.
    CallOnStdlibGlobal {
        name: String,
    },
    UnknownArgumentName {
        function: String,
        param: String,
    },
    MissingCallArgument {
        function: String,
        param: String,
    },
    DuplicateCallArgument {
        function: String,
        param: String,
    },
    DecisionArityMismatch {
        action: String,
        expected: usize,
        found: usize,
    },

    // Type checking.
    SetTypeMismatch {
        name: String,
        expected: Type,
        found: Type,
    },
    NonBooleanCondition {
        found: Type,
    },
    ForSourceMustBePlayerList {
        found: Type,
    },
    UnaryOperatorTypeMismatch {
        op: UnaryOp,
        operand: Type,
    },
    BinaryOperatorTypeMismatch {
        op: BinOp,
        left: Type,
        right: Type,
    },
    EqualityTypeMismatch {
        left: Type,
        right: Type,
    },
    InOperatorTypeMismatch {
        left: Type,
        right: Type,
    },
    ArgumentTypeMismatch {
        function: String,
        param: String,
        expected: Vec<Type>,
        found: Type,
    },
    DecisionArgumentTypeMismatch {
        action: String,
        expected: Vec<Type>,
        found: Type,
    },
    BecauseMustBeString {
        found: Type,
    },

    // Domain and structural checks.
    PlayerNumberOutOfRange {
        number: u32,
    },
    RegionOutOfBounds {
        cell: String,
    },
    InvertedRegion,
    CyclicBlockUse {
        cycle: Vec<String>,
    },
    TooManyLocals {
        limit: usize,
    },

    // Warnings.
    UnusedVariable {
        name: String,
    },
    UnusedLoopVariable {
        name: String,
    },
    UnreachableCode,
    SelfInTeammatesList {
        number: u32,
    },
    UnusedPreambleBlock {
        name: String,
    },
    UnusedPreambleConstant {
        name: String,
    },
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

            DiagnosticKind::TopLevelStatementInPreamble { .. } => "top_level_statement_in_preamble",
            DiagnosticKind::NonLiteralPreambleConstant => "non_literal_preamble_constant",
            DiagnosticKind::BlockNotAllowedInHandler => "block_not_allowed_in_handler",

            DiagnosticKind::UnknownIdentifier { .. } => "unknown_identifier",
            DiagnosticKind::UnknownFunction { .. } => "unknown_function",
            DiagnosticKind::UnknownAction { .. } => "unknown_action",
            DiagnosticKind::UnknownUseBlock { .. } => "unknown_use_block",
            DiagnosticKind::UnknownOrderByKey { .. } => "unknown_order_by_key",
            DiagnosticKind::SymbolUsedInWrongRole { .. } => "symbol_used_in_wrong_role",
            DiagnosticKind::DuplicateBlockName { .. } => "duplicate_block_name",
            DiagnosticKind::DuplicateConstantName { .. } => "duplicate_constant_name",
            DiagnosticKind::DuplicateVariable { .. } => "duplicate_variable",
            DiagnosticKind::NameConflictsWithStdlib { .. } => "name_conflicts_with_stdlib",
            DiagnosticKind::NameConflictsWithPreambleBlock { .. } => {
                "name_conflicts_with_preamble_block"
            }
            DiagnosticKind::NameConflictsWithPreambleConstant { .. } => {
                "name_conflicts_with_preamble_constant"
            }
            DiagnosticKind::CannotAssignToUndeclaredVariable { .. } => {
                "cannot_assign_to_undeclared_variable"
            }
            DiagnosticKind::CannotAssignToLoopVariable { .. } => "cannot_assign_to_loop_variable",
            DiagnosticKind::CannotAssignToPreambleConstant { .. } => {
                "cannot_assign_to_preamble_constant"
            }
            DiagnosticKind::CannotAssignToStdlibGlobal { .. } => "cannot_assign_to_stdlib_global",

            DiagnosticKind::CallOnStdlibGlobal { .. } => "call_on_stdlib_global",
            DiagnosticKind::UnknownArgumentName { .. } => "unknown_argument_name",
            DiagnosticKind::MissingCallArgument { .. } => "missing_call_argument",
            DiagnosticKind::DuplicateCallArgument { .. } => "duplicate_call_argument",
            DiagnosticKind::DecisionArityMismatch { .. } => "decision_arity_mismatch",

            DiagnosticKind::SetTypeMismatch { .. } => "set_type_mismatch",
            DiagnosticKind::NonBooleanCondition { .. } => "non_boolean_condition",
            DiagnosticKind::ForSourceMustBePlayerList { .. } => "for_source_must_be_player_list",
            DiagnosticKind::UnaryOperatorTypeMismatch { .. } => "unary_operator_type_mismatch",
            DiagnosticKind::BinaryOperatorTypeMismatch { .. } => "binary_operator_type_mismatch",
            DiagnosticKind::EqualityTypeMismatch { .. } => "equality_type_mismatch",
            DiagnosticKind::InOperatorTypeMismatch { .. } => "in_operator_type_mismatch",
            DiagnosticKind::ArgumentTypeMismatch { .. } => "argument_type_mismatch",
            DiagnosticKind::DecisionArgumentTypeMismatch { .. } => {
                "decision_argument_type_mismatch"
            }
            DiagnosticKind::BecauseMustBeString { .. } => "because_must_be_string",

            DiagnosticKind::PlayerNumberOutOfRange { .. } => "player_number_out_of_range",
            DiagnosticKind::RegionOutOfBounds { .. } => "region_out_of_bounds",
            DiagnosticKind::InvertedRegion => "inverted_region",
            DiagnosticKind::CyclicBlockUse { .. } => "cyclic_block_use",
            DiagnosticKind::TooManyLocals { .. } => "too_many_locals",

            DiagnosticKind::UnusedVariable { .. } => "unused_variable",
            DiagnosticKind::UnusedLoopVariable { .. } => "unused_loop_variable",
            DiagnosticKind::UnreachableCode => "unreachable_code",
            DiagnosticKind::SelfInTeammatesList { .. } => "self_in_teammates_list",
            DiagnosticKind::UnusedPreambleBlock { .. } => "unused_preamble_block",
            DiagnosticKind::UnusedPreambleConstant { .. } => "unused_preamble_constant",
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

            DiagnosticKind::TopLevelStatementInPreamble { statement } => write!(
                f,
                "top-level `{statement}` is not allowed in a preamble; only `block` declarations and literal `let` constants are allowed"
            ),
            DiagnosticKind::NonLiteralPreambleConstant => f.write_str(
                "preamble constants must be initialized with a literal value",
            ),
            DiagnosticKind::BlockNotAllowedInHandler => {
                f.write_str("block declarations are not allowed in a handler")
            }

            DiagnosticKind::UnknownIdentifier { name } => write!(f, "unknown identifier `{name}`"),
            DiagnosticKind::UnknownFunction { name } => write!(f, "unknown function `{name}`"),
            DiagnosticKind::UnknownAction { name } => write!(f, "unknown action `{name}`"),
            DiagnosticKind::UnknownUseBlock { name } => write!(f, "unknown block `{name}` in `use`"),
            DiagnosticKind::UnknownOrderByKey { name } => {
                write!(f, "unknown `order by` key `{name}`")
            }
            DiagnosticKind::SymbolUsedInWrongRole {
                name,
                actual_role,
                expected_role,
            } => write!(f, "`{name}` is a {actual_role}, not a {expected_role}"),
            DiagnosticKind::DuplicateBlockName { name } => {
                write!(f, "`block {name}` conflicts with an already declared preamble symbol")
            }
            DiagnosticKind::DuplicateConstantName { name } => write!(
                f,
                "preamble constant `{name}` conflicts with an already declared preamble symbol"
            ),
            DiagnosticKind::DuplicateVariable { name } => {
                write!(f, "`{name}` is already declared in this scope")
            }
            DiagnosticKind::NameConflictsWithStdlib { name } => {
                write!(f, "`{name}` conflicts with a built-in symbol")
            }
            DiagnosticKind::NameConflictsWithPreambleBlock { name } => {
                write!(f, "`{name}` conflicts with a preamble block")
            }
            DiagnosticKind::NameConflictsWithPreambleConstant { name } => {
                write!(f, "`{name}` conflicts with a preamble constant")
            }
            DiagnosticKind::CannotAssignToUndeclaredVariable { name } => {
                write!(f, "cannot assign to undeclared variable `{name}`")
            }
            DiagnosticKind::CannotAssignToLoopVariable { name } => {
                write!(f, "cannot assign to loop variable `{name}`")
            }
            DiagnosticKind::CannotAssignToPreambleConstant { name } => {
                write!(f, "cannot assign to preamble constant `{name}`")
            }
            DiagnosticKind::CannotAssignToStdlibGlobal { name } => {
                write!(f, "cannot assign to built-in value `{name}`")
            }

            DiagnosticKind::CallOnStdlibGlobal { name } => write!(
                f,
                "`{name}` is a built-in value, not a function; remove the parentheses"
            ),
            DiagnosticKind::UnknownArgumentName { function, param } => {
                write!(f, "function `{function}` has no parameter `{param}`")
            }
            DiagnosticKind::MissingCallArgument { function, param } => {
                write!(f, "missing argument `{param}` for function `{function}`")
            }
            DiagnosticKind::DuplicateCallArgument { function, param } => {
                write!(f, "duplicate argument `{param}` for function `{function}`")
            }
            DiagnosticKind::DecisionArityMismatch {
                action,
                expected,
                found,
            } => write!(
                f,
                "action `{action}` expects {expected} argument(s), found {found}"
            ),

            DiagnosticKind::SetTypeMismatch {
                name,
                expected,
                found,
            } => write!(
                f,
                "cannot assign {found} to `{name}` declared as {expected}"
            ),
            DiagnosticKind::NonBooleanCondition { found } => {
                write!(f, "condition must be boolean, found {found}")
            }
            DiagnosticKind::ForSourceMustBePlayerList { found } => {
                write!(f, "`for` source must be a player list, found {found}")
            }
            DiagnosticKind::UnaryOperatorTypeMismatch { op, operand } => write!(
                f,
                "operator `{}` requires {}, found {operand}",
                unary_op_symbol(*op),
                unary_operand_expectation(*op),
            ),
            DiagnosticKind::BinaryOperatorTypeMismatch { op, left, right } => write!(
                f,
                "operator `{}` requires {}, found {left} and {right}",
                bin_op_symbol(*op),
                binary_operand_expectation(*op),
            ),
            DiagnosticKind::EqualityTypeMismatch { left, right } => {
                write!(f, "`==`/`!=` requires matching operand types, found {left} and {right}")
            }
            DiagnosticKind::InOperatorTypeMismatch { left, right } => write!(
                f,
                "`in` requires `(player | position) in area`, found {left} and {right}"
            ),
            DiagnosticKind::ArgumentTypeMismatch {
                function,
                param,
                expected,
                found,
            } => write!(
                f,
                "argument `{param}` for function `{function}` must be {}, found {found}",
                join_types(expected),
            ),
            DiagnosticKind::DecisionArgumentTypeMismatch {
                action,
                expected,
                found,
            } => write!(
                f,
                "argument for action `{action}` must be {}, found {found}",
                join_types(expected),
            ),
            DiagnosticKind::BecauseMustBeString { found } => {
                write!(f, "`because` reason must be string, found {found}")
            }

            DiagnosticKind::PlayerNumberOutOfRange { number } => {
                write!(f, "player number {number} is outside the range 1..11")
            }
            DiagnosticKind::RegionOutOfBounds { cell } => {
                write!(f, "grid cell `{cell}` is outside the pitch bounds")
            }
            DiagnosticKind::InvertedRegion => {
                f.write_str("inverted region: `from` must not be after `to`")
            }
            DiagnosticKind::CyclicBlockUse { cycle } => {
                write!(f, "cyclic `use` between blocks: {}", cycle.join(" -> "))
            }
            DiagnosticKind::TooManyLocals { limit } => {
                write!(f, "too many local variables (limit is {limit})")
            }

            DiagnosticKind::UnusedVariable { name } => write!(f, "unused variable `{name}`"),
            DiagnosticKind::UnusedLoopVariable { name } => {
                write!(f, "unused loop variable `{name}`")
            }
            DiagnosticKind::UnreachableCode => f.write_str("unreachable code"),
            DiagnosticKind::SelfInTeammatesList { number } => {
                write!(f, "player {number} is listed in its own `teammates[...]`")
            }
            DiagnosticKind::UnusedPreambleBlock { name } => {
                write!(f, "unused preamble block `{name}`")
            }
            DiagnosticKind::UnusedPreambleConstant { name } => {
                write!(f, "unused preamble constant `{name}`")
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

fn bin_op_symbol(op: BinOp) -> &'static str {
    match op {
        BinOp::Or => "or",
        BinOp::And => "and",
        BinOp::Eq => "==",
        BinOp::NotEq => "!=",
        BinOp::Lt => "<",
        BinOp::Le => "<=",
        BinOp::Gt => ">",
        BinOp::Ge => ">=",
        BinOp::In => "in",
        BinOp::Add => "+",
        BinOp::Sub => "-",
        BinOp::Mul => "*",
    }
}

fn unary_op_symbol(op: UnaryOp) -> &'static str {
    match op {
        UnaryOp::Neg => "-",
        UnaryOp::Not => "not",
    }
}

fn binary_operand_expectation(op: BinOp) -> &'static str {
    match op {
        BinOp::Add => "(number, number) or (string, string)",
        BinOp::Or | BinOp::And => "boolean operands",
        BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge | BinOp::Sub | BinOp::Mul => {
            "number operands"
        }
        BinOp::Eq | BinOp::NotEq | BinOp::In => unreachable!("handled by dedicated variants"),
    }
}

fn unary_operand_expectation(op: UnaryOp) -> &'static str {
    match op {
        UnaryOp::Neg => "number",
        UnaryOp::Not => "boolean",
    }
}

fn join_types(types: &[Type]) -> String {
    types
        .iter()
        .map(|ty| ty.as_str())
        .collect::<Vec<_>>()
        .join(" | ")
}
