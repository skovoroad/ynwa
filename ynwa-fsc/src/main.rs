mod cli;

use cli::{Command, InputSource};
use std::io::{Read, Write};
use std::process::ExitCode;
use ynwa_fs_compiler::diagnostics::Diagnostic;
use ynwa_fs_compiler::parser::parse;
use ynwa_fs_compiler::registry::StdlibRegistry;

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
        Command::Registry => registry(stdout, stderr),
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
