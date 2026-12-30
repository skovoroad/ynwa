use std::collections::BTreeMap;

use ynwa_fs_compiler::diagnostics::{Diagnostic, DiagnosticKind, Position, Severity, Span};

use crate::expand::{compensate_diagnostic, expand_template_source, ExpandedSource};

fn overrides(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect()
}

#[test]
fn expands_parameters_using_defaults() {
    let expanded = expand_template_source(
        "Press within {let press_count = 3} and {let zone = region A1:B2}.",
        "decision: chase_ball",
        &BTreeMap::new(),
    );

    assert_eq!(
        expanded,
        ExpandedSource {
            source: "let press_count = 3\nlet zone = region A1:B2\ndecision: chase_ball"
                .to_string(),
            prefix_lines: 2,
            prefix_bytes: "let press_count = 3\nlet zone = region A1:B2\n".len(),
        }
    );
}

#[test]
fn expands_parameters_with_overrides_and_ignores_extra_keys() {
    let expanded = expand_template_source(
        "Press within {let press_count = 3} and {let zone = region A1:B2}.",
        "decision: chase_ball",
        &overrides(&[("press_count", "5"), ("unused_extra", "99")]),
    );

    assert_eq!(
        expanded.source,
        "let press_count = 5\nlet zone = region A1:B2\ndecision: chase_ball"
    );
}

#[test]
fn empty_string_override_replaces_default() {
    let expanded = expand_template_source(
        "Targets {let targets = teammates[1]}.",
        "decision: stop",
        &overrides(&[("targets", "")]),
    );

    assert_eq!(expanded.source, "let targets = \ndecision: stop");
    assert_eq!(expanded.prefix_lines, 1);
    assert_eq!(expanded.prefix_bytes, "let targets = \n".len());
}

#[test]
fn template_without_parameters_has_zero_prefix() {
    let expanded = expand_template_source(
        "Just run.",
        "decision: run_to attack_position",
        &overrides(&[("unused", "1")]),
    );

    assert_eq!(
        expanded,
        ExpandedSource {
            source: "decision: run_to attack_position".to_string(),
            prefix_lines: 0,
            prefix_bytes: 0,
        }
    );
}

#[test]
fn empty_code_keeps_generated_prefix() {
    let expanded = expand_template_source("{let press_count = 3}", "", &BTreeMap::new());

    assert_eq!(expanded.source, "let press_count = 3\n");
    assert_eq!(expanded.prefix_lines, 1);
    assert_eq!(expanded.prefix_bytes, "let press_count = 3\n".len());
}

#[test]
fn counts_multibyte_utf8_bytes_and_crlf_newlines() {
    let expanded = expand_template_source(
        "{let greeting = привет}",
        "decision: stop",
        &BTreeMap::new(),
    );

    let prefix = "let greeting = привет\n";
    assert_eq!(expanded.prefix_bytes, prefix.len());
    assert_eq!(expanded.prefix_bytes, 28);
    assert_eq!(expanded.prefix_lines, 1);

    let crlf = expand_template_source("{let zone = a\r\nb}", "decision: stop", &BTreeMap::new());
    let crlf_prefix = "let zone = a\r\nb\n";
    assert_eq!(crlf.prefix_bytes, crlf_prefix.len());
    assert_eq!(crlf.prefix_lines, 2);
    assert_eq!(crlf.source, format!("{crlf_prefix}decision: stop"));
}

#[test]
fn counts_multi_line_override_values() {
    let expanded = expand_template_source(
        "{let targets = teammates[1]}",
        "decision: stop",
        &overrides(&[("targets", "a\nb\nc")]),
    );

    let prefix = "let targets = a\nb\nc\n";
    assert_eq!(expanded.source, format!("{prefix}decision: stop"));
    assert_eq!(expanded.prefix_lines, 3);
    assert_eq!(expanded.prefix_bytes, prefix.len());
}

fn diagnostic(start: (usize, u32, u32), end: (usize, u32, u32)) -> Diagnostic {
    Diagnostic::error(
        Span::new(
            Position::new(start.0, start.1, start.2),
            Position::new(end.0, end.1, end.2),
        ),
        DiagnosticKind::UnreachableCode,
    )
}

fn position_values(position: Position) -> (usize, u32, u32) {
    (position.offset, position.line, position.col)
}

#[test]
fn compensation_is_identity_for_zero_prefix() {
    let original = diagnostic((10, 1, 5), (14, 1, 9));
    let compensated = compensate_diagnostic(original.clone(), 0, 0);
    assert_eq!(compensated, original);
}

#[test]
fn compensation_zeroes_last_prefix_line_and_shifts_first_code_line() {
    let prefix_lines = 2;
    let prefix_bytes = 30;

    let in_prefix = diagnostic((12, 2, 4), (15, 2, 7));
    let compensated_prefix = compensate_diagnostic(in_prefix, prefix_lines, prefix_bytes);
    assert_eq!(position_values(compensated_prefix.span.start), (0, 0, 0));
    assert_eq!(position_values(compensated_prefix.span.end), (0, 0, 0));
    assert_eq!(compensated_prefix.severity, Severity::Error);

    let first_code_line = diagnostic((34, 3, 6), (38, 3, 10));
    let compensated_code = compensate_diagnostic(first_code_line, prefix_lines, prefix_bytes);
    assert_eq!(position_values(compensated_code.span.start), (4, 1, 6));
    assert_eq!(position_values(compensated_code.span.end), (8, 1, 10));
}

#[test]
fn compensation_shifts_deeper_code_lines_preserving_column() {
    let compensated = compensate_diagnostic(diagnostic((50, 5, 12), (55, 5, 17)), 2, 30);
    assert_eq!(position_values(compensated.span.start), (20, 3, 12));
    assert_eq!(position_values(compensated.span.end), (25, 3, 17));
}

#[test]
fn compensation_zeroes_spans_inside_prefix() {
    let compensated = compensate_diagnostic(diagnostic((5, 1, 1), (10, 1, 6)), 1, 20);
    assert_eq!(position_values(compensated.span.start), (0, 0, 0));
    assert_eq!(position_values(compensated.span.end), (0, 0, 0));
}

#[test]
fn compensation_handles_spans_straddling_prefix_and_code_boundaries() {
    let compensated = compensate_diagnostic(diagnostic((18, 2, 3), (28, 3, 4)), 2, 20);
    assert_eq!(position_values(compensated.span.start), (0, 0, 0));
    assert_eq!(position_values(compensated.span.end), (8, 1, 4));
}

#[test]
fn compensation_handles_eof_span_on_empty_code_without_underflow() {
    let prefix_lines = 1;
    let prefix_bytes = 20;
    let eof = diagnostic(
        (prefix_bytes, prefix_lines + 1, 1),
        (prefix_bytes, prefix_lines + 1, 1),
    );

    let compensated = compensate_diagnostic(eof, prefix_lines, prefix_bytes);
    assert_eq!(position_values(compensated.span.start), (0, 1, 1));
    assert_eq!(position_values(compensated.span.end), (0, 1, 1));

    let short_offset = diagnostic((5, prefix_lines + 1, 1), (5, prefix_lines + 1, 1));
    let clamped = compensate_diagnostic(short_offset, prefix_lines, prefix_bytes);
    assert_eq!(position_values(clamped.span.start), (0, 1, 1));
}
