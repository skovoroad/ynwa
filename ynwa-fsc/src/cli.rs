use std::path::PathBuf;
use std::str::FromStr;
use ynwa_fs_compiler::codegen::HandlerKind;

pub const USAGE: &str = "\
Usage: ynwa-fsc <command> [options]

Commands:
  parse <file | ->   Parse FootballScript source and print the AST
  check <file | ->   Type-check a preamble or handler
  compile <file | -> Compile FootballScript source to Lua
  registry           Print the builtin standard-library registry as JSON
  catalog            Print the editor language catalog as JSON

Options:
  --json              Emit JSON output
  --preamble <file>   Check a handler against this preamble file
  --preamble-only     Check or compile a preamble file
  --handler <name>    Compile the named reaction handler
  --columns <N>       Pitch grid columns (default 26)
  --rows <N>          Pitch grid rows (default 40)
  --player <N>        Current player number for teammate-list warnings
  --help, -h          Print this help
";

/// Where the FootballScript source is read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputSource {
    File(PathBuf),
    Stdin,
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

/// A parsed `check` command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckCommand {
    pub input: InputSource,
    pub preamble: Option<InputSource>,
    pub preamble_only: bool,
    pub columns: u32,
    pub rows: u32,
    pub player: Option<u32>,
    pub json: bool,
}

/// A parsed `compile` command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompileCommand {
    pub input: InputSource,
    pub preamble: Option<InputSource>,
    pub preamble_only: bool,
    pub handler: Option<HandlerKind>,
    pub columns: u32,
    pub rows: u32,
    pub player: Option<u32>,
}

/// A parsed command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Help,
    Parse { input: InputSource, json: bool },
    Check(CheckCommand),
    Compile(CompileCommand),
    Registry,
    Catalog,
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
        "check" => parse_check(rest),
        "compile" => parse_compile(rest),
        "registry" => parse_registry(rest),
        "catalog" => parse_catalog(rest),
        other => Err(format!("unknown command `{other}`")),
    }
}

fn is_help_flag(arg: &str) -> bool {
    arg == "--help" || arg == "-h"
}

fn is_flag(arg: &str) -> bool {
    arg.starts_with('-') && arg != "-"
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

fn parse_check(args: &[String]) -> Result<Command, String> {
    let mut input: Option<InputSource> = None;
    let mut preamble: Option<InputSource> = None;
    let mut preamble_only = false;
    let mut columns: Option<u32> = None;
    let mut rows: Option<u32> = None;
    let mut player: Option<u32> = None;
    let mut json = false;

    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--json" => json = set_json(json)?,
            "--preamble-only" => {
                if preamble_only {
                    return Err("`--preamble-only` specified more than once".to_string());
                }
                preamble_only = true;
            }
            "--preamble" => {
                if preamble.is_some() {
                    return Err("`--preamble` specified more than once".to_string());
                }
                let value = iter
                    .next()
                    .ok_or_else(|| "--preamble requires a file path".to_string())?;
                preamble = Some(InputSource::from(value.as_str()));
            }
            "--columns" => parse_u32_flag_once(&mut columns, iter.next(), "--columns")?,
            "--rows" => parse_u32_flag_once(&mut rows, iter.next(), "--rows")?,
            "--player" => parse_u32_flag_once(&mut player, iter.next(), "--player")?,
            flag if is_flag(flag) => return Err(format!("unknown flag `{flag}`")),
            value if input.is_some() => return Err(format!("unexpected argument `{value}`")),
            value => input = Some(InputSource::from(value)),
        }
    }

    if preamble_only && preamble.is_some() {
        return Err("`--preamble` cannot be combined with `--preamble-only`".to_string());
    }

    let input = input.ok_or_else(|| "check requires a file path or `-`".to_string())?;
    Ok(Command::Check(CheckCommand {
        input,
        preamble,
        preamble_only,
        columns: columns.unwrap_or(26),
        rows: rows.unwrap_or(40),
        player,
        json,
    }))
}

fn parse_compile(args: &[String]) -> Result<Command, String> {
    let mut input: Option<InputSource> = None;
    let mut preamble: Option<InputSource> = None;
    let mut preamble_only = false;
    let mut handler: Option<HandlerKind> = None;
    let mut columns: Option<u32> = None;
    let mut rows: Option<u32> = None;
    let mut player: Option<u32> = None;

    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--preamble-only" => {
                if preamble_only {
                    return Err("`--preamble-only` specified more than once".to_string());
                }
                preamble_only = true;
            }
            "--handler" => {
                if handler.is_some() {
                    return Err("`--handler` specified more than once".to_string());
                }
                let value = iter
                    .next()
                    .ok_or_else(|| "--handler requires a value".to_string())?;
                handler = Some(HandlerKind::from_str(value).map_err(|err| err.to_string())?);
            }
            "--preamble" => {
                if preamble.is_some() {
                    return Err("`--preamble` specified more than once".to_string());
                }
                let value = iter
                    .next()
                    .ok_or_else(|| "--preamble requires a file path".to_string())?;
                preamble = Some(InputSource::from(value.as_str()));
            }
            "--columns" => parse_u32_flag_once(&mut columns, iter.next(), "--columns")?,
            "--rows" => parse_u32_flag_once(&mut rows, iter.next(), "--rows")?,
            "--player" => parse_u32_flag_once(&mut player, iter.next(), "--player")?,
            flag if is_flag(flag) => return Err(format!("unknown flag `{flag}`")),
            value if input.is_some() => return Err(format!("unexpected argument `{value}`")),
            value => input = Some(InputSource::from(value)),
        }
    }

    if preamble_only && handler.is_some() {
        return Err("`--preamble-only` cannot be combined with `--handler`".to_string());
    }
    if !preamble_only && handler.is_none() {
        return Err("compile requires `--preamble-only` or `--handler <name>`".to_string());
    }
    if preamble_only && preamble.is_some() {
        return Err("`--preamble` cannot be combined with `--preamble-only`".to_string());
    }
    if preamble_only && player.is_some() {
        return Err("`--player` cannot be combined with `--preamble-only`".to_string());
    }

    let input = input.ok_or_else(|| "compile requires a file path or `-`".to_string())?;
    Ok(Command::Compile(CompileCommand {
        input,
        preamble,
        preamble_only,
        handler,
        columns: columns.unwrap_or(26),
        rows: rows.unwrap_or(40),
        player,
    }))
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

fn parse_catalog(args: &[String]) -> Result<Command, String> {
    if let Some(arg) = args.first() {
        if is_flag(arg) {
            return Err(format!("unknown flag `{arg}`"));
        }
        return Err(format!("unexpected argument `{arg}`"));
    }
    Ok(Command::Catalog)
}

fn set_json(current: bool) -> Result<bool, String> {
    if current {
        return Err("`--json` specified more than once".to_string());
    }
    Ok(true)
}

fn parse_u32_flag(value: Option<&String>, flag: &str) -> Result<u32, String> {
    let value = value.ok_or_else(|| format!("{flag} requires a value"))?;
    value
        .parse::<u32>()
        .map_err(|_| format!("invalid value `{value}` for {flag}"))
}

fn parse_u32_flag_once(
    slot: &mut Option<u32>,
    value: Option<&String>,
    flag: &str,
) -> Result<(), String> {
    if slot.is_some() {
        return Err(format!("`{flag}` specified more than once"));
    }
    *slot = Some(parse_u32_flag(value, flag)?);
    Ok(())
}

#[cfg(test)]
#[path = "cli_tests.rs"]
mod tests;
