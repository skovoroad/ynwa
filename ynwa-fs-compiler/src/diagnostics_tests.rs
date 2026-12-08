use crate::diagnostics::{Diagnostic, DiagnosticKind, Position, Severity, Span};
use serde_json::json;

fn pos(offset: usize, line: u32, col: u32) -> Position {
    Position::new(offset, line, col)
}

fn span(start: (usize, u32, u32), end: (usize, u32, u32)) -> Span {
    Span::new(pos(start.0, start.1, start.2), pos(end.0, end.1, end.2))
}

fn all_kinds() -> Vec<(DiagnosticKind, &'static str)> {
    vec![
        (
            DiagnosticKind::UnexpectedCharacter { ch: 'x' },
            "unexpected_character",
        ),
        (
            DiagnosticKind::InvalidToken {
                found: "..".to_string(),
            },
            "invalid_token",
        ),
        (DiagnosticKind::UnterminatedString, "unterminated_string"),
        (DiagnosticKind::NewlineInString, "newline_in_string"),
        (
            DiagnosticKind::DivisionNotSupported,
            "division_not_supported",
        ),
        (
            DiagnosticKind::ScientificNotationNotSupported,
            "scientific_notation_not_supported",
        ),
        (
            DiagnosticKind::ExpectedToken {
                expected: "then".to_string(),
                found: "end of input".to_string(),
            },
            "expected_token",
        ),
        (
            DiagnosticKind::UnexpectedToken {
                expected: "statement".to_string(),
                found: "`1`".to_string(),
            },
            "unexpected_token",
        ),
        (
            DiagnosticKind::MismatchedEndKeyword {
                expected: "if".to_string(),
                found: "for".to_string(),
            },
            "mismatched_end_keyword",
        ),
        (
            DiagnosticKind::InvalidGridCell {
                raw: "A1_B".to_string(),
            },
            "invalid_grid_cell",
        ),
        (
            DiagnosticKind::PositionalArgumentNotAllowed,
            "positional_argument_not_allowed",
        ),
        (
            DiagnosticKind::ChainedComparisonNotAllowed,
            "chained_comparison_not_allowed",
        ),
        (
            DiagnosticKind::DuplicateForClause {
                clause: "order by".to_string(),
            },
            "duplicate_for_clause",
        ),
        (
            DiagnosticKind::NestingTooDeep { max_depth: 64 },
            "nesting_too_deep",
        ),
        (
            DiagnosticKind::IntegerOverflow {
                raw: "99999999999999999999".to_string(),
            },
            "integer_overflow",
        ),
        (
            DiagnosticKind::BlockNotAllowedHere,
            "block_not_allowed_here",
        ),
    ]
}

#[test]
fn positions_are_one_based_with_byte_offsets() {
    let start = pos(0, 1, 1);
    assert_eq!(start.offset, 0);
    assert_eq!(start.line, 1);
    assert_eq!(start.col, 1);

    let end = pos(4, 2, 3);
    let sp = Span::new(start, end);
    assert_eq!(sp.start, start);
    assert_eq!(sp.end, end);
}

#[test]
fn every_kind_has_stable_code() {
    for (kind, code) in all_kinds() {
        assert_eq!(kind.code(), code, "code for {kind:?}");
    }
}

#[test]
fn every_kind_has_non_empty_display() {
    for (kind, _) in all_kinds() {
        let text = kind.to_string();
        assert!(!text.is_empty(), "display for {kind:?} must not be empty");
    }
}

#[test]
fn diagnostic_display_includes_severity_and_location() {
    let diag = Diagnostic::error(
        span((0, 1, 1), (3, 1, 4)),
        DiagnosticKind::DivisionNotSupported,
    );
    let text = diag.to_string();
    assert!(text.contains("error"), "display: {text}");
    assert!(text.contains("1:1"), "display: {text}");
}

#[test]
fn serializes_deterministically_with_tagged_kind() {
    let diag = Diagnostic::error(
        span((0, 1, 1), (1, 1, 2)),
        DiagnosticKind::UnexpectedCharacter { ch: 'x' },
    );

    let first = serde_json::to_value(&diag).unwrap();
    let second = serde_json::to_value(&diag).unwrap();
    assert_eq!(first, second, "serialization must be deterministic");

    assert_eq!(first["severity"], json!("error"));
    assert_eq!(
        first["span"]["start"],
        json!({"offset": 0, "line": 1, "col": 1})
    );
    assert_eq!(
        first["span"]["end"],
        json!({"offset": 1, "line": 1, "col": 2})
    );
    assert_eq!(first["kind"]["code"], json!("unexpected_character"));
    assert_eq!(first["kind"]["ch"], json!("x"));
}

#[test]
fn serializes_structured_fields_alongside_code() {
    let diag = Diagnostic::error(
        span((0, 1, 1), (1, 1, 2)),
        DiagnosticKind::NestingTooDeep { max_depth: 64 },
    );
    let value = serde_json::to_value(&diag).unwrap();
    assert_eq!(value["severity"], json!("error"));
    assert_eq!(value["kind"]["code"], json!("nesting_too_deep"));
    assert_eq!(value["kind"]["max_depth"], json!(64));
}

#[test]
fn warning_severity_serializes_as_warning() {
    let diag = Diagnostic::warning(
        span((0, 1, 1), (1, 1, 2)),
        DiagnosticKind::InvalidGridCell {
            raw: "A0".to_string(),
        },
    );
    let value = serde_json::to_value(&diag).unwrap();
    assert_eq!(value["severity"], json!("warning"));
    assert_eq!(value["kind"]["code"], json!("invalid_grid_cell"));
    assert_eq!(value["kind"]["raw"], json!("A0"));
}

#[test]
fn severity_display_is_lowercase() {
    assert_eq!(Severity::Error.to_string(), "error");
    assert_eq!(Severity::Warning.to_string(), "warning");
}

#[test]
fn serializes_every_kind_deterministically_with_matching_code() {
    for (kind, code) in all_kinds() {
        let diag = Diagnostic::error(span((0, 1, 1), (1, 1, 2)), kind.clone());
        let first = serde_json::to_string(&diag).unwrap();
        let second = serde_json::to_string(&diag).unwrap();
        assert_eq!(
            first, second,
            "serialization must be deterministic for {kind:?}"
        );
        let value: serde_json::Value = serde_json::from_str(&first).unwrap();
        assert_eq!(value["kind"]["code"], json!(code), "code tag for {kind:?}");
    }
}
