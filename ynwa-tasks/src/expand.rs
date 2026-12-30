use std::collections::BTreeMap;

use ynwa_fs_compiler::diagnostics::{Diagnostic, Position};

use crate::placeholders::extract_params;

/// Assembled FootballScript source with the size of its generated `let` prefix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpandedSource {
    pub source: String,
    pub prefix_lines: u32,
    pub prefix_bytes: usize,
}

pub fn expand_template_source(
    description: &str,
    code: &str,
    overrides: &BTreeMap<String, String>,
) -> ExpandedSource {
    let mut prefix = String::new();
    for param in extract_params(description) {
        let value = overrides
            .get(&param.name)
            .map(String::as_str)
            .unwrap_or(&param.default_value);
        prefix.push_str("let ");
        prefix.push_str(&param.name);
        prefix.push_str(" = ");
        prefix.push_str(value);
        prefix.push('\n');
    }

    let prefix_lines = prefix.bytes().filter(|byte| *byte == b'\n').count() as u32;
    let prefix_bytes = prefix.len();
    let mut source = prefix;
    source.push_str(code);

    ExpandedSource {
        source,
        prefix_lines,
        prefix_bytes,
    }
}

pub fn compensate_diagnostic(
    mut diagnostic: Diagnostic,
    prefix_lines: u32,
    prefix_bytes: usize,
) -> Diagnostic {
    diagnostic.span.start = compensate_position(diagnostic.span.start, prefix_lines, prefix_bytes);
    diagnostic.span.end = compensate_position(diagnostic.span.end, prefix_lines, prefix_bytes);
    diagnostic
}

fn compensate_position(position: Position, prefix_lines: u32, prefix_bytes: usize) -> Position {
    if position.line <= prefix_lines {
        Position::new(0, 0, 0)
    } else {
        Position::new(
            position.offset.saturating_sub(prefix_bytes),
            position.line - prefix_lines,
            position.col,
        )
    }
}
