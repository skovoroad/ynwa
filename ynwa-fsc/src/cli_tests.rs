use std::path::PathBuf;

use super::{parse_args, Command, InputSource};

fn args(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
}

fn parse(values: &[&str]) -> Command {
    match parse_args(&args(values)) {
        Ok(command) => command,
        Err(error) => panic!("unexpected error for {values:?}: {error}"),
    }
}

fn parse_error(values: &[&str]) -> String {
    match parse_args(&args(values)) {
        Ok(command) => panic!("expected an error for {values:?}, got {command:?}"),
        Err(error) => error,
    }
}

fn expect_parse(command: Command) -> (InputSource, bool) {
    match command {
        Command::Parse { input, json } => (input, json),
        other => panic!("expected a parse command, got {other:?}"),
    }
}

#[test]
fn parse_accepts_a_file_path() {
    for values in [
        &["parse", "player.fs"][..],
        &["parse", "scripts/player.fs"][..],
    ] {
        let (input, json) = expect_parse(parse(values));
        assert_eq!(input, InputSource::File(PathBuf::from(values[1])));
        assert!(!json, "{values:?}: json output must be off by default");
    }
}

#[test]
fn parse_accepts_stdin() {
    let (input, json) = expect_parse(parse(&["parse", "-"]));
    assert_eq!(input, InputSource::Stdin);
    assert!(!json);
}

#[test]
fn json_flag_is_accepted_in_any_position() {
    for values in [
        &["parse", "player.fs", "--json"][..],
        &["parse", "--json", "player.fs"][..],
        &["parse", "--json", "-"][..],
    ] {
        let (_, json) = expect_parse(parse(values));
        assert!(json, "{values:?}: json output must be on");
    }
}

#[test]
fn registry_is_accepted_with_and_without_json() {
    for values in [&["registry"][..], &["registry", "--json"][..]] {
        assert_eq!(parse(values), Command::Registry);
    }
}

#[test]
fn help_flags_are_recognized() {
    for values in [
        &["--help"][..],
        &["-h"][..],
        &["parse", "--help"][..],
        &["registry", "-h"][..],
    ] {
        assert_eq!(parse(values), Command::Help);
    }
}

#[test]
fn missing_command_is_rejected() {
    let error = parse_error(&[]);
    assert!(
        error.contains("missing command"),
        "unexpected error: {error}"
    );
}

#[test]
fn unknown_command_is_rejected() {
    for values in [&["check", "player.fs"][..], &["--json"][..]] {
        let error = parse_error(values);
        assert!(
            error.contains("unknown command") && error.contains(values[0]),
            "{values:?}: unexpected error: {error}"
        );
    }
}

#[test]
fn parse_requires_an_input() {
    for values in [&["parse"][..], &["parse", "--json"][..]] {
        let error = parse_error(values);
        assert!(
            error.contains("requires") && error.contains('-'),
            "{values:?}: unexpected error: {error}"
        );
    }
}

#[test]
fn unknown_flags_are_rejected() {
    for values in [
        &["parse", "player.fs", "--pretty"][..],
        &["parse", "--output", "player.fs"][..],
        &["registry", "--verbose"][..],
    ] {
        let error = parse_error(values);
        assert!(
            error.contains("unknown flag"),
            "{values:?}: unexpected error: {error}"
        );
    }
}

#[test]
fn extra_positional_arguments_are_rejected() {
    for values in [
        &["parse", "player.fs", "other.fs"][..],
        &["registry", "player.fs"][..],
    ] {
        let error = parse_error(values);
        assert!(
            error.contains("unexpected argument"),
            "{values:?}: unexpected error: {error}"
        );
    }
}

#[test]
fn duplicate_json_flag_is_rejected() {
    for values in [
        &["parse", "player.fs", "--json", "--json"][..],
        &["registry", "--json", "--json"][..],
    ] {
        let error = parse_error(values);
        assert!(
            error.contains("--json") && error.contains("more than once"),
            "{values:?}: unexpected error: {error}"
        );
    }
}
