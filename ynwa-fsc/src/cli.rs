use std::path::PathBuf;

pub const USAGE: &str = "\
Usage: ynwa-fsc <command> [options]

Commands:
  parse <file | ->  Parse FootballScript source and print the AST
  registry          Print the builtin standard-library registry as JSON

Options:
  --json            Emit JSON output
  --help, -h        Print this help
";

/// Where the FootballScript source is read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputSource {
    File(PathBuf),
    Stdin,
}

/// A parsed command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Help,
    Parse { input: InputSource, json: bool },
    Registry,
}

pub fn parse_args(args: &[String]) -> Result<Command, String> {
    if args.iter().any(|arg| is_help_flag(arg)) {
        return Ok(Command::Help);
    }

    let Some((command, rest)) = args.split_first() else {
        return Err("missing command".to_string());
    };
    match command.as_str() {
        "parse" => parse_parse(rest),
        "registry" => parse_registry(rest),
        other => Err(format!("unknown command `{other}`")),
    }
}

fn is_help_flag(arg: &str) -> bool {
    arg == "--help" || arg == "-h"
}

fn is_flag(arg: &str) -> bool {
    arg.starts_with('-') && arg != "-"
}

impl From<&str> for InputSource {
    fn from(value: &str) -> Self {
        if value == "-" {
            InputSource::Stdin
        } else {
            InputSource::File(PathBuf::from(value))
        }
    }
}

fn parse_parse(args: &[String]) -> Result<Command, String> {
    let mut input: Option<InputSource> = None;
    let mut json = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json = set_json(json)?,
            flag if is_flag(flag) => return Err(format!("unknown flag `{flag}`")),
            value if input.is_some() => return Err(format!("unexpected argument `{value}`")),
            value => input = Some(InputSource::from(value)),
        }
    }
    let input = input.ok_or_else(|| "parse requires a file path or `-`".to_string())?;
    Ok(Command::Parse { input, json })
}

fn parse_registry(args: &[String]) -> Result<Command, String> {
    let mut json = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json = set_json(json)?,
            flag if is_flag(flag) => return Err(format!("unknown flag `{flag}`")),
            value => return Err(format!("unexpected argument `{value}`")),
        }
    }
    Ok(Command::Registry)
}

fn set_json(current: bool) -> Result<bool, String> {
    if current {
        return Err("`--json` specified more than once".to_string());
    }
    Ok(true)
}

#[cfg(test)]
#[path = "cli_tests.rs"]
mod tests;
