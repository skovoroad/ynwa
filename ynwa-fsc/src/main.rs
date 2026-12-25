mod cli;

use cli::{CheckCommand, Command, CompileCommand, InputSource};
use std::io::{Read, Write};
use std::process::ExitCode;
use ynwa_fs_compiler::codegen::{emit_handler, emit_preamble};
use ynwa_fs_compiler::diagnostics::Diagnostic;
use ynwa_fs_compiler::ir::CheckedPreamble;
use ynwa_fs_compiler::lexer::KEYWORDS;
use ynwa_fs_compiler::parser::parse;
use ynwa_fs_compiler::registry::StdlibRegistry;
use ynwa_fs_compiler::sema::{check_handler, check_preamble, AnalysisConfig, GridDimensions};

const EXIT_OK: u8 = 0;
const EXIT_DIAGNOSTIC: u8 = 1;
const EXIT_USAGE: u8 = 2;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    run(
        &args,
        &mut std::io::stdin().lock(),
        &mut std::io::stdout().lock(),
        &mut std::io::stderr().lock(),
    )
}

fn run(
    args: &[String],
    stdin: &mut impl Read,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> ExitCode {
    match cli::parse_args(args) {
        Ok(command) => execute(command, stdin, stdout, stderr),
        Err(message) => {
            let text = format!("{message}\n\n{}", cli::USAGE);
            fail(stderr, text.trim_end())
        }
    }
}

fn execute(
    command: Command,
    stdin: &mut impl Read,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> ExitCode {
    match command {
        Command::Help => {
            write_line(stdout, cli::USAGE.trim_end());
            ExitCode::from(EXIT_OK)
        }
        Command::Parse { input, json } => parse_source(input, json, stdin, stdout, stderr),
        Command::Check(check) => check_source(check, stdin, stdout, stderr),
        Command::Compile(compile) => compile_source(compile, stdin, stdout, stderr),
        Command::Registry => registry(stdout, stderr),
        Command::Catalog => catalog(stdout, stderr),
    }
}

fn parse_source(
    input: InputSource,
    json: bool,
    stdin: &mut impl Read,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> ExitCode {
    let (label, source) = match read_source(input, stdin) {
        Ok(read) => read,
        Err(message) => return fail(stderr, &message),
    };

    match parse(&source) {
        Ok(program) => {
            let rendered = if json {
                serde_json::to_string_pretty(&program)
            } else {
                Ok(format!("{program:#?}"))
            };
            match rendered {
                Ok(text) => {
                    write_line(stdout, &text);
                    ExitCode::from(EXIT_OK)
                }
                Err(error) => fail(stderr, &format!("failed to render AST: {error}")),
            }
        }
        Err(diagnostic) => {
            let rendered = if json {
                serde_json::to_string(&diagnostic)
            } else {
                Ok(render_diagnostic(&label, &diagnostic))
            };
            match rendered {
                Ok(text) => report(stderr, &text, EXIT_DIAGNOSTIC),
                Err(error) => fail(stderr, &format!("failed to render diagnostic: {error}")),
            }
        }
    }
}

fn check_source(
    check: CheckCommand,
    stdin: &mut impl Read,
    _stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> ExitCode {
    let CheckCommand {
        input,
        preamble,
        preamble_only,
        columns,
        rows,
        player,
        json,
    } = check;
    let config = AnalysisConfig {
        registry: StdlibRegistry::builtin(),
        grid: GridDimensions { columns, rows },
    };

    if preamble_only {
        let (label, source) = match read_source(input, stdin) {
            Ok(read) => read,
            Err(message) => return fail(stderr, &message),
        };
        return match parse(&source) {
            Err(diagnostic) => {
                render_diagnostics(&[diagnostic], &label, json, stderr, EXIT_DIAGNOSTIC)
            }
            Ok(program) => match check_preamble(&program, &config) {
                Ok((_, warnings)) => render_diagnostics(&warnings, &label, json, stderr, EXIT_OK),
                Err(errors) => render_diagnostics(&errors, &label, json, stderr, EXIT_DIAGNOSTIC),
            },
        };
    }

    let preamble = match preamble {
        Some(input) => match load_preamble(input, &config, json, stdin, stderr) {
            Ok(preamble) => preamble,
            Err(code) => return code,
        },
        None => CheckedPreamble::empty(),
    };

    let (label, source) = match read_source(input, stdin) {
        Ok(read) => read,
        Err(message) => return fail(stderr, &message),
    };
    match parse(&source) {
        Err(diagnostic) => render_diagnostics(&[diagnostic], &label, json, stderr, EXIT_DIAGNOSTIC),
        Ok(program) => match check_handler(&program, &preamble, &config, player) {
            Ok((_, warnings)) => render_diagnostics(&warnings, &label, json, stderr, EXIT_OK),
            Err(errors) => render_diagnostics(&errors, &label, json, stderr, EXIT_DIAGNOSTIC),
        },
    }
}

fn load_preamble(
    input: InputSource,
    config: &AnalysisConfig,
    json: bool,
    stdin: &mut impl Read,
    stderr: &mut impl Write,
) -> Result<CheckedPreamble, ExitCode> {
    let (label, source) = match read_source(input, stdin) {
        Ok(read) => read,
        Err(message) => return Err(fail(stderr, &message)),
    };
    let program = match parse(&source) {
        Ok(program) => program,
        Err(diagnostic) => {
            return Err(render_diagnostics(
                &[diagnostic],
                &label,
                json,
                stderr,
                EXIT_DIAGNOSTIC,
            ))
        }
    };
    match check_preamble(&program, config) {
        Ok((preamble, _)) => Ok(preamble),
        Err(errors) => Err(render_diagnostics(
            &errors,
            &label,
            json,
            stderr,
            EXIT_DIAGNOSTIC,
        )),
    }
}

fn compile_source(
    compile: CompileCommand,
    stdin: &mut impl Read,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> ExitCode {
    let CompileCommand {
        input,
        preamble,
        preamble_only,
        handler,
        columns,
        rows,
        player,
    } = compile;
    let config = AnalysisConfig {
        registry: StdlibRegistry::builtin(),
        grid: GridDimensions { columns, rows },
    };

    if preamble_only {
        let (label, source) = match read_source(input, stdin) {
            Ok(read) => read,
            Err(message) => return fail(stderr, &message),
        };
        return match parse(&source) {
            Err(diagnostic) => {
                render_diagnostics(&[diagnostic], &label, false, stderr, EXIT_DIAGNOSTIC)
            }
            Ok(program) => match check_preamble(&program, &config) {
                Ok((preamble, warnings)) => {
                    write_line(stdout, &emit_preamble(&preamble));
                    render_diagnostics(&warnings, &label, false, stderr, EXIT_OK)
                }
                Err(errors) => render_diagnostics(&errors, &label, false, stderr, EXIT_DIAGNOSTIC),
            },
        };
    }

    let kind = handler.expect("handler mode requires --handler");
    let preamble = match preamble {
        Some(input) => match load_preamble(input, &config, false, stdin, stderr) {
            Ok(preamble) => preamble,
            Err(code) => return code,
        },
        None => CheckedPreamble::empty(),
    };

    let (label, source) = match read_source(input, stdin) {
        Ok(read) => read,
        Err(message) => return fail(stderr, &message),
    };
    match parse(&source) {
        Err(diagnostic) => {
            render_diagnostics(&[diagnostic], &label, false, stderr, EXIT_DIAGNOSTIC)
        }
        Ok(program) => match check_handler(&program, &preamble, &config, player) {
            Ok((handler, warnings)) => {
                write_line(stdout, &emit_handler(kind, &handler));
                render_diagnostics(&warnings, &label, false, stderr, EXIT_OK)
            }
            Err(errors) => render_diagnostics(&errors, &label, false, stderr, EXIT_DIAGNOSTIC),
        },
    }
}

fn render_diagnostics(
    diagnostics: &[Diagnostic],
    label: &str,
    json: bool,
    stderr: &mut impl Write,
    code: u8,
) -> ExitCode {
    if json {
        match serde_json::to_string(diagnostics) {
            Ok(text) => report(stderr, &text, code),
            Err(error) => fail(stderr, &format!("failed to render diagnostics: {error}")),
        }
    } else {
        for diagnostic in diagnostics {
            write_line(stderr, &render_diagnostic(label, diagnostic));
        }
        ExitCode::from(code)
    }
}

fn read_source(input: InputSource, stdin: &mut impl Read) -> Result<(String, String), String> {
    match input {
        InputSource::Stdin => {
            let mut source = String::new();
            stdin
                .read_to_string(&mut source)
                .map_err(|error| format!("failed to read stdin: {error}"))?;
            Ok(("<stdin>".to_string(), source))
        }
        InputSource::File(path) => {
            let source = std::fs::read_to_string(&path)
                .map_err(|error| format!("failed to read {}: {error}", path.display()))?;
            Ok((path.display().to_string(), source))
        }
    }
}

fn render_diagnostic(label: &str, diagnostic: &Diagnostic) -> String {
    let start = diagnostic.span.start;
    format!(
        "{label}:{}:{}: {} [{}]: {}",
        start.line,
        start.col,
        diagnostic.severity,
        diagnostic.kind.code(),
        diagnostic.kind
    )
}

fn registry(stdout: &mut impl Write, stderr: &mut impl Write) -> ExitCode {
    match serde_json::to_string_pretty(&StdlibRegistry::builtin()) {
        Ok(text) => {
            write_line(stdout, &text);
            ExitCode::from(EXIT_OK)
        }
        Err(error) => fail(stderr, &format!("failed to render registry: {error}")),
    }
}

fn catalog(stdout: &mut impl Write, stderr: &mut impl Write) -> ExitCode {
    let registry = StdlibRegistry::builtin();
    let globals: Vec<&str> = registry.globals().map(|(name, _)| name).collect();
    let functions: Vec<&str> = registry.functions().map(|(name, _)| name).collect();
    let actions: Vec<&str> = registry.actions().map(|(name, _)| name).collect();
    let order_by_keys: Vec<&str> = registry.order_by_keys().map(|(name, _)| name).collect();
    let catalog = serde_json::json!({
        "keywords": KEYWORDS,
        "globals": globals,
        "functions": functions,
        "actions": actions,
        "order_by_keys": order_by_keys,
    });
    match serde_json::to_string_pretty(&catalog) {
        Ok(text) => {
            write_line(stdout, &text);
            ExitCode::from(EXIT_OK)
        }
        Err(error) => fail(stderr, &format!("failed to render catalog: {error}")),
    }
}

fn write_line(writer: &mut impl Write, text: &str) {
    let _ = writeln!(writer, "{text}");
}

fn fail(stderr: &mut impl Write, message: &str) -> ExitCode {
    write_line(stderr, &format!("error: {message}"));
    ExitCode::from(EXIT_USAGE)
}

fn report(stderr: &mut impl Write, text: &str, code: u8) -> ExitCode {
    write_line(stderr, text);
    ExitCode::from(code)
}
