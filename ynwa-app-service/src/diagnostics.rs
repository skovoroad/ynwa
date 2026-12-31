use ynwa_fs_compiler::diagnostics::{Diagnostic, Severity};

use crate::contracts::{CodeDiagnostic, DiagnosticSeverity};

pub(crate) fn code_diagnostic(diagnostic: &Diagnostic) -> CodeDiagnostic {
    CodeDiagnostic {
        severity: match diagnostic.severity {
            Severity::Error => DiagnosticSeverity::Error,
            Severity::Warning => DiagnosticSeverity::Warning,
        },
        line: diagnostic.span.start.line,
        col: diagnostic.span.start.col,
        message: diagnostic.to_string(),
    }
}
