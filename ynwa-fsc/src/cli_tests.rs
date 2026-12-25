use std::path::PathBuf;

use super::{parse_args, CheckCommand, Command, CompileCommand, HandlerKind, InputSource};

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

fn expect_check(command: Command) -> CheckCommand {
    match command {
        Command::Check(check) => check,
        other => panic!("expected a check command, got {other:?}"),
    }
}

fn expect_compile(command: Command) -> CompileCommand {
    match command {
        Command::Compile(compile) => compile,
        other => panic!("expected a compile command, got {other:?}"),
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
fn catalog_is_accepted_without_arguments() {
    assert_eq!(parse(&["catalog"]), Command::Catalog);
}

#[test]
fn catalog_rejects_arguments() {
    for values in [
        &["catalog", "--json"][..],
        &["catalog", "--verbose"][..],
        &["catalog", "player.fs"][..],
    ] {
        let error = parse_error(values);
        assert!(
            error.contains("unknown flag") || error.contains("unexpected argument"),
            "{values:?}: unexpected error: {error}"
        );
    }
}

#[test]
fn help_flags_are_recognized() {
    for values in [
        &["--help"][..],
        &["-h"][..],
        &["parse", "--help"][..],
        &["registry", "-h"][..],
        &["catalog", "-h"][..],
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
    for values in [&["wat", "player.fs"][..], &["--json"][..]] {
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
        &["check", "player.fs", "--json", "--json"][..],
    ] {
        let error = parse_error(values);
        assert!(
            error.contains("--json") && error.contains("more than once"),
            "{values:?}: unexpected error: {error}"
        );
    }
}

#[test]
fn check_accepts_a_file_with_defaults() {
    let check = expect_check(parse(&["check", "player.fs"]));
    assert_eq!(check.input, InputSource::File(PathBuf::from("player.fs")));
    assert_eq!(check.preamble, None);
    assert!(!check.preamble_only);
    assert_eq!(check.columns, 26);
    assert_eq!(check.rows, 40);
    assert_eq!(check.player, None);
    assert!(!check.json);
}

#[test]
fn check_accepts_all_flags() {
    let check = expect_check(parse(&[
        "check",
        "handler.fs",
        "--preamble",
        "preamble.fs",
        "--columns",
        "30",
        "--rows",
        "20",
        "--player",
        "7",
        "--json",
    ]));
    assert_eq!(check.input, InputSource::File(PathBuf::from("handler.fs")));
    assert_eq!(
        check.preamble,
        Some(InputSource::File(PathBuf::from("preamble.fs")))
    );
    assert_eq!(check.columns, 30);
    assert_eq!(check.rows, 20);
    assert_eq!(check.player, Some(7));
    assert!(check.json);
}

#[test]
fn check_accepts_preamble_only_mode() {
    let check = expect_check(parse(&["check", "preamble.fs", "--preamble-only"]));
    assert!(check.preamble_only);
}

#[test]
fn check_accepts_stdin() {
    let check = expect_check(parse(&["check", "-", "--json"]));
    assert_eq!(check.input, InputSource::Stdin);
    assert!(check.json);
}

#[test]
fn check_requires_an_input() {
    for values in [&["check"][..], &["check", "--json"][..]] {
        let error = parse_error(values);
        assert!(error.contains("requires"), "{values:?}: {error}");
    }
}

#[test]
fn check_rejects_invalid_numeric_values() {
    for flag in ["--columns", "--rows", "--player"] {
        let error = parse_error(&["check", "player.fs", flag, "abc"]);
        assert!(error.contains("invalid value"), "{flag}: {error}");
    }
}

#[test]
fn check_rejects_missing_flag_values() {
    for flag in ["--preamble", "--columns", "--rows", "--player"] {
        let error = parse_error(&["check", "player.fs", flag]);
        assert!(error.contains("requires"), "{flag}: {error}");
    }
}

#[test]
fn check_rejects_unknown_flags() {
    let error = parse_error(&["check", "player.fs", "--pretty"]);
    assert!(error.contains("unknown flag"), "{error}");
}

#[test]
fn check_rejects_duplicate_numeric_flags() {
    for flag in ["--columns", "--rows", "--player"] {
        let error = parse_error(&["check", "player.fs", flag, "1", flag, "2"]);
        assert!(
            error.contains(flag) && error.contains("more than once"),
            "{flag}: {error}"
        );
    }
}

#[test]
fn check_rejects_preamble_only_with_a_preamble_file() {
    for values in [
        &[
            "check",
            "handler.fs",
            "--preamble",
            "preamble.fs",
            "--preamble-only",
        ][..],
        &[
            "check",
            "handler.fs",
            "--preamble-only",
            "--preamble",
            "preamble.fs",
        ][..],
    ] {
        let error = parse_error(values);
        assert!(
            error.contains("--preamble") && error.contains("--preamble-only"),
            "{values:?}: {error}"
        );
    }
}

#[test]
fn compile_accepts_preamble_only_mode() {
    let compile = expect_compile(parse(&["compile", "preamble.fs", "--preamble-only"]));
    assert_eq!(
        compile.input,
        InputSource::File(PathBuf::from("preamble.fs"))
    );
    assert!(compile.preamble_only);
    assert_eq!(compile.handler, None);
    assert_eq!(compile.preamble, None);
    assert_eq!(compile.columns, 26);
    assert_eq!(compile.rows, 40);
    assert_eq!(compile.player, None);
}

#[test]
fn compile_accepts_handler_mode_with_and_without_preamble() {
    let with = expect_compile(parse(&[
        "compile",
        "handler.fs",
        "--handler",
        "i_have_ball",
        "--preamble",
        "preamble.fs",
        "--columns",
        "30",
        "--rows",
        "20",
        "--player",
        "7",
    ]));
    assert_eq!(with.input, InputSource::File(PathBuf::from("handler.fs")));
    assert!(!with.preamble_only);
    assert_eq!(with.handler, Some(HandlerKind::IHaveBall));
    assert_eq!(
        with.preamble,
        Some(InputSource::File(PathBuf::from("preamble.fs")))
    );
    assert_eq!(with.columns, 30);
    assert_eq!(with.rows, 20);
    assert_eq!(with.player, Some(7));

    let without = expect_compile(parse(&[
        "compile",
        "handler.fs",
        "--handler",
        "ball_is_free",
    ]));
    assert_eq!(without.handler, Some(HandlerKind::BallIsFree));
    assert_eq!(without.preamble, None);
}

#[test]
fn compile_accepts_every_handler_name() {
    for name in [
        "i_have_ball",
        "ball_is_free",
        "team_has_ball",
        "opponent_has_ball",
        "team_has_set_piece",
        "opponent_has_set_piece",
        "i_have_set_piece",
    ] {
        let compile = expect_compile(parse(&["compile", "handler.fs", "--handler", name]));
        assert_eq!(compile.handler.unwrap().as_str(), name, "handler `{name}`");
    }
}

#[test]
fn compile_accepts_stdin() {
    let compile = expect_compile(parse(&["compile", "-", "--handler", "i_have_ball"]));
    assert_eq!(compile.input, InputSource::Stdin);
}

#[test]
fn compile_requires_a_mode() {
    for values in [&["compile", "handler.fs"][..], &["compile", "-"][..]] {
        let error = parse_error(values);
        assert!(
            error.contains("--preamble-only") && error.contains("--handler"),
            "{values:?}: {error}"
        );
    }
}

#[test]
fn compile_requires_an_input() {
    for values in [
        &["compile", "--preamble-only"][..],
        &["compile", "--handler", "i_have_ball"][..],
    ] {
        let error = parse_error(values);
        assert!(error.contains("requires"), "{values:?}: {error}");
    }
}

#[test]
fn compile_rejects_preamble_only_with_handler() {
    let error = parse_error(&[
        "compile",
        "handler.fs",
        "--preamble-only",
        "--handler",
        "i_have_ball",
    ]);
    assert!(
        error.contains("--preamble-only") && error.contains("--handler"),
        "{error}"
    );
}

#[test]
fn compile_rejects_preamble_only_with_preamble_or_player() {
    for values in [
        &[
            "compile",
            "handler.fs",
            "--preamble-only",
            "--preamble",
            "preamble.fs",
        ][..],
        &["compile", "handler.fs", "--preamble-only", "--player", "7"][..],
    ] {
        let error = parse_error(values);
        assert!(error.contains("--preamble-only"), "{values:?}: {error}");
    }
}

#[test]
fn compile_rejects_unknown_handler_names() {
    for name in ["", "wat", "IHaveBall", "i_have_ball ", "team_has_ball_"] {
        let error = parse_error(&["compile", "handler.fs", "--handler", name]);
        assert!(error.contains("unknown handler kind"), "`{name}`: {error}");
    }
}

#[test]
fn compile_rejects_invalid_numeric_values() {
    for flag in ["--columns", "--rows", "--player"] {
        let error = parse_error(&[
            "compile",
            "handler.fs",
            "--handler",
            "i_have_ball",
            flag,
            "abc",
        ]);
        assert!(error.contains("invalid value"), "{flag}: {error}");
    }
}

#[test]
fn compile_rejects_missing_flag_values() {
    let error = parse_error(&["compile", "handler.fs", "--handler"]);
    assert!(error.contains("requires"), "{error}");

    for flag in ["--preamble", "--columns", "--rows", "--player"] {
        let error = parse_error(&["compile", "handler.fs", "--handler", "i_have_ball", flag]);
        assert!(error.contains("requires"), "{flag}: {error}");
    }
}

#[test]
fn compile_rejects_unknown_flags() {
    let error = parse_error(&[
        "compile",
        "handler.fs",
        "--handler",
        "i_have_ball",
        "--pretty",
    ]);
    assert!(error.contains("unknown flag"), "{error}");
}

#[test]
fn compile_rejects_duplicate_flags() {
    for values in [
        &[
            "compile",
            "handler.fs",
            "--handler",
            "i_have_ball",
            "--handler",
            "ball_is_free",
        ][..],
        &[
            "compile",
            "handler.fs",
            "--handler",
            "i_have_ball",
            "--preamble",
            "a.fs",
            "--preamble",
            "b.fs",
        ][..],
        &[
            "compile",
            "handler.fs",
            "--preamble-only",
            "--preamble-only",
        ][..],
    ] {
        let error = parse_error(values);
        assert!(error.contains("more than once"), "{values:?}: {error}");
    }
}
