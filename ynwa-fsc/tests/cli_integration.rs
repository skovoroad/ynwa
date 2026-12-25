use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use ynwa_fs_compiler::lexer::KEYWORDS;
use ynwa_fs_compiler::registry::StdlibRegistry;

const BIN: &str = env!("CARGO_BIN_EXE_ynwa-fsc");
const VALID_PROGRAM: &str = "block a\nend block\nlet x = 1\nuse a";

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

/// A temporary FootballScript file removed when it goes out of scope.
struct TempScript {
    path: PathBuf,
}

impl TempScript {
    fn new(source: &str) -> Self {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("ynwa-fsc-{}-{}.fs", std::process::id(), id));
        fs::write(&path, source).expect("temporary script must be writable");
        Self { path }
    }

    fn path(&self) -> &str {
        self.path.to_str().expect("temporary path must be utf-8")
    }
}

impl Drop for TempScript {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

fn run(args: &[&str]) -> Output {
    Command::new(BIN)
        .args(args)
        .output()
        .expect("ynwa-fsc must be runnable")
}

fn run_with_stdin(args: &[&str], source: &str) -> Output {
    let mut child = Command::new(BIN)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("ynwa-fsc must be runnable");
    child
        .stdin
        .take()
        .expect("stdin must be piped")
        .write_all(source.as_bytes())
        .expect("stdin must accept the source");
    child.wait_with_output().expect("ynwa-fsc must finish")
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout must be utf-8")
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr must be utf-8")
}

fn json(text: &str) -> serde_json::Value {
    serde_json::from_str(text).expect("output must be valid JSON")
}

#[test]
fn parsing_a_valid_file_prints_the_ast_and_exits_with_zero() {
    let script = TempScript::new(VALID_PROGRAM);
    let output = run(&["parse", script.path()]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(stdout(&output).contains("Program"), "{}", stdout(&output));
    assert!(output.stderr.is_empty());
}

#[test]
fn parsing_a_valid_file_with_json_prints_json_and_exits_with_zero() {
    let script = TempScript::new(VALID_PROGRAM);
    let output = run(&["parse", "--json", script.path()]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let ast = json(&stdout(&output));
    let items = ast["items"].as_array().expect("items must be an array");
    assert!(items[0]["block"].is_object(), "{ast}");
    assert_eq!(items[1]["stmt"]["let"]["value"]["kind"]["number"], 1.0);
    assert!(items[2]["stmt"]["use"].is_object(), "{ast}");
}

#[test]
fn parsing_valid_stdin_prints_the_ast_and_exits_with_zero() {
    let text = run_with_stdin(&["parse", "-"], VALID_PROGRAM);
    assert_eq!(text.status.code(), Some(0), "{}", stderr(&text));
    assert!(stdout(&text).contains("Program"), "{}", stdout(&text));

    let as_json = run_with_stdin(&["parse", "-", "--json"], VALID_PROGRAM);
    assert_eq!(as_json.status.code(), Some(0), "{}", stderr(&as_json));
    assert!(json(&stdout(&as_json))["items"].is_array());
}

#[test]
fn lexical_errors_report_a_human_readable_diagnostic_and_exit_with_one() {
    let script = TempScript::new("let x = 1 $");
    let output = run(&["parse", script.path()]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let message = stderr(&output);
    assert!(message.contains("1:11"), "{message}");
    assert!(message.contains("unexpected_character"), "{message}");
    assert!(output.stdout.is_empty());
}

#[test]
fn syntax_errors_report_a_human_readable_diagnostic_and_exit_with_one() {
    let output = run_with_stdin(&["parse", "-"], "let = 1");

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let message = stderr(&output);
    assert!(message.contains("1:5"), "{message}");
    assert!(message.contains("error"), "{message}");
}

#[test]
fn lexical_errors_with_json_report_a_structured_diagnostic_and_exit_with_one() {
    let output = run_with_stdin(&["parse", "--json", "-"], "let x = 1 $");

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let diagnostic = json(&stderr(&output));
    assert_eq!(diagnostic["kind"]["code"], "unexpected_character");
    assert_eq!(diagnostic["severity"], "error");
    assert_eq!(diagnostic["span"]["start"]["line"], 1);
    assert_eq!(diagnostic["span"]["start"]["col"], 11);
    assert!(output.stdout.is_empty());
}

#[test]
fn registry_prints_the_builtin_catalog_as_json_and_exits_with_zero() {
    for args in [&["registry"][..], &["registry", "--json"][..]] {
        let output = run(args);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));

        let catalog = json(&stdout(&output));
        for section in ["globals", "functions", "actions", "order_by_keys"] {
            assert!(catalog[section].is_object(), "{section}: {catalog}");
        }
    }
}

#[test]
fn catalog_prints_the_sorted_language_catalog_and_exits_with_zero() {
    let output = run(&["catalog"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(output.stderr.is_empty(), "{}", stderr(&output));

    let catalog = json(&stdout(&output));
    assert_eq!(
        catalog
            .as_object()
            .expect("catalog must be an object")
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        vec![
            "actions",
            "functions",
            "globals",
            "keywords",
            "order_by_keys"
        ]
    );
    assert_eq!(catalog["keywords"], serde_json::json!(KEYWORDS));

    let registry = StdlibRegistry::builtin();
    let globals: Vec<&str> = registry.globals().map(|(name, _)| name).collect();
    let functions: Vec<&str> = registry.functions().map(|(name, _)| name).collect();
    let actions: Vec<&str> = registry.actions().map(|(name, _)| name).collect();
    let order_by_keys: Vec<&str> = registry.order_by_keys().map(|(name, _)| name).collect();
    assert_eq!(catalog["globals"], serde_json::json!(globals));
    assert_eq!(catalog["functions"], serde_json::json!(functions));
    assert_eq!(catalog["actions"], serde_json::json!(actions));
    assert_eq!(catalog["order_by_keys"], serde_json::json!(order_by_keys));

    for section in [
        "keywords",
        "globals",
        "functions",
        "actions",
        "order_by_keys",
    ] {
        let entries = catalog[section]
            .as_array()
            .unwrap_or_else(|| panic!("{section} must be an array"));
        assert!(!entries.is_empty(), "{section} must not be empty");
        let names: Vec<&str> = entries
            .iter()
            .map(|entry| entry.as_str().expect("catalog entries must be strings"))
            .collect();
        assert!(
            names.windows(2).all(|pair| pair[0] < pair[1]),
            "{section} must be sorted and duplicate-free: {names:?}"
        );
    }
}

#[test]
fn catalog_rejects_extra_arguments_and_exits_with_two() {
    for args in [&["catalog", "extra"][..], &["catalog", "--verbose"][..]] {
        let output = run(args);
        assert_eq!(
            output.status.code(),
            Some(2),
            "{args:?}: {}",
            stderr(&output)
        );
        assert!(!output.stderr.is_empty(), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
    }
}

#[test]
fn help_prints_usage_and_exits_with_zero() {
    for args in [&["--help"][..], &["-h"][..]] {
        let output = run(args);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert!(stdout(&output).contains("Usage"), "{}", stdout(&output));
    }
}

#[test]
fn invalid_arguments_print_an_error_and_exit_with_two() {
    for args in [
        &["check"][..],
        &["parse"][..],
        &["parse", "player.fs", "--pretty"][..],
        &["parse", "player.fs", "other.fs"][..],
    ] {
        let output = run(args);
        assert_eq!(
            output.status.code(),
            Some(2),
            "{args:?}: {}",
            stderr(&output)
        );
        assert!(!output.stderr.is_empty(), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
    }
}

#[test]
fn a_missing_file_prints_an_error_and_exits_with_two() {
    let missing = Path::new("ynwa-fsc-does-not-exist.fs");
    let output = run(&["parse", missing.to_str().unwrap()]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(stderr(&output).contains("ynwa-fsc-does-not-exist.fs"));
    assert!(output.stdout.is_empty());
}

#[test]
fn checking_a_valid_preamble_exits_zero() {
    let script = TempScript::new("block a\nend block\nlet x = 1");
    let output = run(&["check", script.path(), "--preamble-only"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(output.stdout.is_empty(), "{}", stdout(&output));
    assert!(output.stderr.is_empty(), "{}", stderr(&output));
}

#[test]
fn checking_a_valid_handler_with_preamble_exits_zero() {
    let preamble = TempScript::new("block a\nend block\nlet x = 1");
    let handler = TempScript::new("decision: stop");
    let output = run(&["check", handler.path(), "--preamble", preamble.path()]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(output.stdout.is_empty(), "{}", stdout(&output));
    assert!(output.stderr.is_empty(), "{}", stderr(&output));
}

#[test]
fn checking_warnings_prints_to_stderr_and_exits_zero() {
    let handler = TempScript::new("let x = 1");
    let output = run(&["check", handler.path()]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(output.stdout.is_empty(), "{}", stdout(&output));
    assert!(
        stderr(&output).contains("unused_variable"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn checking_semantic_errors_exits_one() {
    let handler = TempScript::new("let x = unknown");
    let output = run(&["check", handler.path()]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("unknown_identifier"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn checking_syntax_errors_exits_one() {
    let handler = TempScript::new("let = 1");
    let output = run(&["check", handler.path()]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(stderr(&output).contains("error"), "{}", stderr(&output));
}

#[test]
fn checking_semantic_errors_with_json_prints_structured_diagnostics() {
    let handler = TempScript::new("let x = unknown");
    let output = run(&["check", "--json", handler.path()]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let diagnostics = json(&stderr(&output));
    let first = diagnostics[0]
        .as_object()
        .expect("first diagnostic is an object");
    assert_eq!(first["kind"]["code"], "unknown_identifier");
    assert_eq!(first["severity"], "error");
}

#[test]
fn checking_a_handler_with_a_broken_preamble_short_circuits() {
    let preamble = TempScript::new("set x = 1");
    let handler = TempScript::new("decision: stop");
    let output = run(&["check", handler.path(), "--preamble", preamble.path()]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("top_level_statement_in_preamble"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn checking_a_missing_file_exits_two() {
    let output = run(&["check", "ynwa-fsc-does-not-exist.fs"]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
}

#[test]
fn checking_a_missing_preamble_exits_two() {
    let handler = TempScript::new("decision: stop");
    let output = run(&["check", handler.path(), "--preamble", "missing-preamble.fs"]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
}

#[test]
fn compiling_a_preamble_prints_lua_and_exits_zero() {
    let script = TempScript::new("block a\nend block\nlet x = 1");
    let output = run(&["compile", script.path(), "--preamble-only"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("function _fs_c_x() return 1 end"),
        "{}",
        stdout(&output)
    );
    assert!(
        stdout(&output).contains("function _fs_blk_a()"),
        "{}",
        stdout(&output)
    );
    assert!(output.stderr.is_empty(), "{}", stderr(&output));
}

#[test]
fn compiling_a_handler_prints_lua_and_exits_zero() {
    let preamble = TempScript::new("block a\nend block\nlet x = 1");
    let handler = TempScript::new("decision: stop");
    let output = run(&[
        "compile",
        handler.path(),
        "--handler",
        "i_have_ball",
        "--preamble",
        preamble.path(),
    ]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("function i_have_ball()"),
        "{}",
        stdout(&output)
    );
    assert!(
        stdout(&output).contains("return stop()"),
        "{}",
        stdout(&output)
    );
    assert!(output.stderr.is_empty(), "{}", stderr(&output));
}

#[test]
fn compiling_a_handler_without_preamble_exits_zero() {
    let handler = TempScript::new("decision: chase_ball");
    let output = run(&["compile", handler.path(), "--handler", "team_has_ball"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("function team_has_ball()"),
        "{}",
        stdout(&output)
    );
    assert!(
        stdout(&output).contains("return chase_ball()"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn compiling_warnings_print_to_stderr_and_exit_zero() {
    let handler = TempScript::new("let x = 1");
    let output = run(&["compile", handler.path(), "--handler", "i_have_ball"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("unused_variable"),
        "{}",
        stderr(&output)
    );
    assert!(
        stdout(&output).contains("function i_have_ball()"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn compiling_semantic_errors_exit_one() {
    let handler = TempScript::new("let x = unknown");
    let output = run(&["compile", handler.path(), "--handler", "i_have_ball"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("unknown_identifier"),
        "{}",
        stderr(&output)
    );
    assert!(output.stdout.is_empty(), "{}", stdout(&output));
}

#[test]
fn compiling_syntax_errors_exit_one() {
    let handler = TempScript::new("let = 1");
    let output = run(&["compile", handler.path(), "--handler", "i_have_ball"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(stderr(&output).contains("error"), "{}", stderr(&output));
    assert!(output.stdout.is_empty(), "{}", stdout(&output));
}

#[test]
fn compiling_invalid_usage_exits_two() {
    let handler = TempScript::new("decision: stop");
    for args in [
        &["compile", handler.path()][..],
        &[
            "compile",
            handler.path(),
            "--preamble-only",
            "--handler",
            "i_have_ball",
        ][..],
        &[
            "compile",
            handler.path(),
            "--handler",
            "i_have_ball",
            "--preamble-only",
        ][..],
    ] {
        let output = run(args);
        assert_eq!(
            output.status.code(),
            Some(2),
            "{args:?}: {}",
            stderr(&output)
        );
        assert!(!output.stderr.is_empty(), "{args:?}");
    }
}

#[test]
fn compiling_an_unknown_handler_exits_two() {
    let handler = TempScript::new("decision: stop");
    let output = run(&["compile", handler.path(), "--handler", "wat"]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("unknown handler kind"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn compiling_a_missing_file_exits_two() {
    let output = run(&["compile", "ynwa-fsc-does-not-exist.fs", "--preamble-only"]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));

    let handler = TempScript::new("decision: stop");
    let missing_preamble = run(&[
        "compile",
        handler.path(),
        "--handler",
        "i_have_ball",
        "--preamble",
        "missing-preamble.fs",
    ]);
    assert_eq!(
        missing_preamble.status.code(),
        Some(2),
        "{}",
        stderr(&missing_preamble)
    );
}
