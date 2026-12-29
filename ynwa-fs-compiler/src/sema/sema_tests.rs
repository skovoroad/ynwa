use crate::ast::SortDirection;
use crate::diagnostics::{Diagnostic, DiagnosticKind};
use crate::ir::{CheckedExprKind, CheckedHandler, CheckedStmt};
use crate::parser::parse;
use crate::registry::StdlibRegistry;
use crate::sema::{check_handler, AnalysisConfig, GridDimensions, MAX_LOCALS};
use crate::types::Type;

fn config() -> AnalysisConfig {
    AnalysisConfig {
        registry: StdlibRegistry::builtin(),
        grid: GridDimensions {
            columns: 26,
            rows: 40,
        },
    }
}

type HandlerResult = Result<(CheckedHandler, Vec<Diagnostic>), Vec<Diagnostic>>;

fn parse_program(src: &str) -> crate::ast::Program {
    match parse(src) {
        Ok(program) => program,
        Err(diagnostic) => panic!("unexpected parse error: {diagnostic:?}"),
    }
}

fn check_h(src: &str, player: Option<u32>) -> HandlerResult {
    let program = parse_program(src);
    check_handler(&program, &config(), player)
}

fn codes(diagnostics: &[Diagnostic]) -> Vec<&'static str> {
    diagnostics
        .iter()
        .map(|diagnostic| diagnostic.kind.code())
        .collect()
}

fn err_codes<T>(result: &Result<(T, Vec<Diagnostic>), Vec<Diagnostic>>) -> Vec<&'static str> {
    match result {
        Err(diagnostics) => codes(diagnostics),
        Ok(_) => panic!("expected errors"),
    }
}

fn warn_codes<T>(result: &Result<(T, Vec<Diagnostic>), Vec<Diagnostic>>) -> Vec<&'static str> {
    match result {
        Ok((_, warnings)) => codes(warnings),
        Err(diagnostics) => panic!("expected success, got {:?}", codes(diagnostics)),
    }
}

fn assert_ok<T>(result: &Result<(T, Vec<Diagnostic>), Vec<Diagnostic>>) {
    if let Err(diagnostics) = result {
        panic!("expected success, got {:?}", codes(diagnostics));
    }
}

fn let_type(stmts: &[CheckedStmt], name: &str) -> Type {
    for stmt in stmts {
        if let CheckedStmt::Let { name: n, value, .. } = stmt {
            if n == name {
                return value.ty;
            }
        }
    }
    panic!("let `{name}` not found");
}

#[test]
fn handler_infers_all_seven_types() {
    let handler = check_h(
        "let a = teammate 10\nlet b = teammates[...]\nlet c = region A1\nlet d = my_position\n\
         let e = 1\nlet f = true\nlet g = \"x\"",
        None,
    )
    .expect("ok")
    .0;
    assert_eq!(let_type(&handler.body, "a"), Type::Player);
    assert_eq!(let_type(&handler.body, "b"), Type::PlayerList);
    assert_eq!(let_type(&handler.body, "c"), Type::Area);
    assert_eq!(let_type(&handler.body, "d"), Type::Position);
    assert_eq!(let_type(&handler.body, "e"), Type::Number);
    assert_eq!(let_type(&handler.body, "f"), Type::Boolean);
    assert_eq!(let_type(&handler.body, "g"), Type::String);
}

#[test]
fn operators_type_check() {
    let handler = check_h(
        "let a = 1 + 2\nlet b = \"a\" + \"b\"\nlet c = 1 == 1\nlet d = teammate 1 == teammate 2\n\
         let e = \"a\" != \"b\"\nlet f = my_position == ball_position\n\
         let g = teammate 1 in region A1\nlet h = my_position in region A1\n\
         let i = 3 < 4\nlet j = 4 <= 4\nlet k = 5 > 4\nlet l = 6 >= 6\n\
         let m = not true\nlet n = true and false\nlet o = true or false\n\
         let p = -5\nlet q = 6 - 2\nlet r = 7 * 8\n\
         let s = teammates[1] == teammates[2]\nlet t = region A1 == region A1",
        None,
    )
    .expect("ok")
    .0;
    assert_eq!(let_type(&handler.body, "a"), Type::Number);
    assert_eq!(let_type(&handler.body, "b"), Type::String);
    for name in [
        "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "s", "t",
    ] {
        assert_eq!(let_type(&handler.body, name), Type::Boolean, "{name}");
    }
    for name in ["p", "q", "r"] {
        assert_eq!(let_type(&handler.body, name), Type::Number, "{name}");
    }
}

#[test]
fn overloaded_calls_reorder_arguments_into_lua_order() {
    let handler = check_h(
        "let d = distance(to = ball_position, from = my_position)",
        None,
    )
    .expect("ok")
    .0;
    match &handler.body[0] {
        CheckedStmt::Let { value, .. } => match &value.kind {
            CheckedExprKind::Call { name, lua_fn, args } => {
                assert_eq!(name, "distance");
                assert_eq!(lua_fn, "distance");
                assert_eq!(args.len(), 2);
                assert!(
                    matches!(&args[0].kind, CheckedExprKind::StdlibGlobal { name, .. } if name == "my_position")
                );
                assert!(
                    matches!(&args[1].kind, CheckedExprKind::StdlibGlobal { name, .. } if name == "ball_position")
                );
            }
            other => panic!("expected call, got {other:?}"),
        },
        other => panic!("expected let, got {other:?}"),
    }
}

#[test]
fn directional_predicates_accept_player_or_position_arguments_in_any_order() {
    let combinations = [
        ("teammate 1", "my_position"),
        ("my_position", "teammate 1"),
        ("teammate 1", "opponent 2"),
        ("my_position", "ball"),
        ("ball", "teammate 1"),
    ];
    for predicate in ["is_ahead", "is_behind", "is_left", "is_right"] {
        for (pos, of) in combinations {
            for src in [
                format!("let a = {predicate}(pos = {pos}, of = {of})"),
                format!("let a = {predicate}(of = {of}, pos = {pos})"),
            ] {
                let handler = check_h(&src, None)
                    .unwrap_or_else(|diagnostics| {
                        panic!("`{src}` failed: {:?}", codes(&diagnostics))
                    })
                    .0;
                assert_eq!(let_type(&handler.body, "a"), Type::Boolean, "{src}");
            }
        }
    }
}

#[test]
fn ball_global_lowers_to_ball_position_call() {
    let handler = check_h("let x = ball", None).expect("ok").0;
    assert_eq!(let_type(&handler.body, "x"), Type::Position);
    match &handler.body[0] {
        CheckedStmt::Let { value, .. } => match &value.kind {
            CheckedExprKind::StdlibGlobal { name, lua_fn } => {
                assert_eq!(name, "ball");
                assert_eq!(lua_fn, "ball_position");
            }
            other => panic!("expected stdlib global, got {other:?}"),
        },
        other => panic!("expected let, got {other:?}"),
    }
}

#[test]
fn ball_identifier_conflicts_with_stdlib() {
    assert_eq!(
        err_codes(&check_h("let ball = my_position", None)),
        vec!["name_conflicts_with_stdlib"]
    );
}

#[test]
fn order_by_resolves_lua_iterator() {
    let handler = check_h(
        "for p in teammates[...] order by distance_to_me desc do end for",
        None,
    )
    .expect("ok")
    .0;
    match &handler.body[0] {
        CheckedStmt::For(for_stmt) => {
            let order_by = for_stmt.order_by.as_ref().expect("order_by");
            assert_eq!(order_by.key, "distance_to_me");
            assert_eq!(order_by.direction, SortDirection::Desc);
            assert_eq!(order_by.lua_iterator, "order_by_distance_to_me_desc");
        }
        other => panic!("expected for, got {other:?}"),
    }
}

#[test]
fn sequential_non_overlapping_scopes_are_allowed() {
    let result = check_h(
        "for p in teammates[...] do let a = 1 end for\nfor p in teammates[...] do let a = 1 end for",
        None,
    );
    assert_ok(&result);
}

#[test]
fn removed_keywords_are_ordinary_identifiers() {
    let handler = check_h("let block = my_position\nlet use = block", None)
        .expect("ok")
        .0;
    assert_eq!(let_type(&handler.body, "block"), Type::Position);
    assert_eq!(let_type(&handler.body, "use"), Type::Position);
}

#[test]
fn unknown_identifier_is_reported() {
    let result = check_h("let x = unknown", None);
    assert_eq!(err_codes(&result), vec!["unknown_identifier"]);
}

#[test]
fn set_target_errors_are_reported() {
    assert_eq!(
        err_codes(&check_h("set x = 1", None)),
        vec!["cannot_assign_to_undeclared_variable"]
    );
    assert_eq!(
        err_codes(&check_h(
            "for p in teammates[...] do set p = p end for",
            None
        )),
        vec!["cannot_assign_to_loop_variable"]
    );
    assert_eq!(
        err_codes(&check_h("set ball_position = my_position", None)),
        vec!["cannot_assign_to_stdlib_global"]
    );
}

#[test]
fn shadowing_is_rejected() {
    let cases = [
        "let x = 1\nlet x = 2",
        "let x = 1\nif true then let x = 2 end if",
        "let p = 1\nfor p in teammates[...] do end for",
        "for p in teammates[...] do let p = 1 end for",
        "for p in teammates[...] do for p in teammates[...] do end for end for",
    ];
    for src in cases {
        assert_eq!(
            err_codes(&check_h(src, None)),
            vec!["duplicate_variable"],
            "{src}"
        );
    }
}

#[test]
fn name_conflicts_are_reported() {
    assert_eq!(
        err_codes(&check_h("let distance = 1", None)),
        vec!["name_conflicts_with_stdlib"]
    );
    assert_eq!(
        err_codes(&check_h("for is_free in teammates[...] do end for", None)),
        vec!["name_conflicts_with_stdlib"]
    );
}

#[test]
fn unknown_order_by_key_is_reported() {
    assert_eq!(
        err_codes(&check_h(
            "for p in teammates[...] order by nope do end for",
            None
        )),
        vec!["unknown_order_by_key"]
    );
}

#[test]
fn self_initialization_is_rejected() {
    assert_eq!(
        err_codes(&check_h("let x = x", None)),
        vec!["unknown_identifier"]
    );
    assert_eq!(
        err_codes(&check_h("let x = x + 1", None)),
        vec!["unknown_identifier"]
    );
    assert_eq!(
        err_codes(&check_h("for p in p do end for", None)),
        vec!["unknown_identifier"]
    );
}

#[test]
fn role_mismatches_are_reported() {
    let cases = [
        ("let d = distance", "function"),
        ("let a = chase_ball", "action"),
        ("let k = distance_to_me", "order_by_key"),
    ];
    for (src, actual_role) in cases {
        match check_h(src, None) {
            Err(diagnostics) => {
                assert_eq!(diagnostics.len(), 1, "{src}");
                match &diagnostics[0].kind {
                    DiagnosticKind::SymbolUsedInWrongRole {
                        actual_role: actual,
                        expected_role,
                        ..
                    } => {
                        assert_eq!(actual, actual_role);
                        assert_eq!(expected_role, "value");
                    }
                    other => panic!("expected role mismatch, got {other:?}"),
                }
            }
            Ok(_) => panic!("expected error for {src}"),
        }
    }
}

#[test]
fn operator_type_errors_are_reported() {
    let cases: &[(&str, &str)] = &[
        ("let x = \"a\" + 1", "binary_operator_type_mismatch"),
        ("let x = true - 1", "binary_operator_type_mismatch"),
        ("let x = true * 1", "binary_operator_type_mismatch"),
        ("let x = true < 1", "binary_operator_type_mismatch"),
        ("let x = true <= 1", "binary_operator_type_mismatch"),
        ("let x = true > 1", "binary_operator_type_mismatch"),
        ("let x = true >= 1", "binary_operator_type_mismatch"),
        ("let x = \"a\" and true", "binary_operator_type_mismatch"),
        ("let x = 1 or true", "binary_operator_type_mismatch"),
        ("let x = not 1", "unary_operator_type_mismatch"),
        ("let x = -true", "unary_operator_type_mismatch"),
        ("let x = 1 == true", "equality_type_mismatch"),
        ("let x = 1 != true", "equality_type_mismatch"),
        ("let x = 1 in region A1", "in_operator_type_mismatch"),
        ("let x = \"a\" in region A1", "in_operator_type_mismatch"),
        ("let x = teammate 1 in 1", "in_operator_type_mismatch"),
    ];
    for (src, code) in cases {
        assert_eq!(err_codes(&check_h(src, None)), vec![*code], "{src}");
    }
}

#[test]
fn statement_type_errors_are_reported() {
    let cases: &[(&str, &str)] = &[
        ("if 1 then end if", "non_boolean_condition"),
        (
            "if true then else if 1 then end if",
            "non_boolean_condition",
        ),
        ("for p in 1 do end for", "for_source_must_be_player_list"),
        ("let x = 1\nset x = \"a\"", "set_type_mismatch"),
        ("decision: stop because 1", "because_must_be_string"),
        (
            "for p in teammates[...] where 1 do end for",
            "non_boolean_condition",
        ),
    ];
    for (src, code) in cases {
        assert_eq!(err_codes(&check_h(src, None)), vec![*code], "{src}");
    }
}

#[test]
fn call_argument_errors_are_reported() {
    assert_eq!(
        err_codes(&check_h(
            "let x = distance(from = my_position, to = ball_position, extra = 1)",
            None
        )),
        vec!["unknown_argument_name"]
    );
    assert_eq!(
        err_codes(&check_h("let x = distance(from = my_position)", None)),
        vec!["missing_call_argument"]
    );
    assert_eq!(
        err_codes(&check_h(
            "let x = distance(from = my_position, from = ball_position, to = ball_position)",
            None
        )),
        vec!["duplicate_call_argument"]
    );
    assert_eq!(
        err_codes(&check_h(
            "let x = distance(from = 1, to = ball_position)",
            None
        )),
        vec!["argument_type_mismatch"]
    );
}

#[test]
fn empty_call_errors_are_reported() {
    assert_eq!(
        err_codes(&check_h("let x = ball_position()", None)),
        vec!["call_on_stdlib_global"]
    );
    assert_eq!(
        err_codes(&check_h("let x = distance()", None)),
        vec!["missing_call_argument", "missing_call_argument"]
    );
    assert_eq!(
        err_codes(&check_h("let x = nope()", None)),
        vec!["unknown_function"]
    );
    assert_eq!(
        err_codes(&check_h("let f = 1\nlet x = f()", None)),
        vec!["unknown_function"]
    );
}

#[test]
fn decision_errors_are_reported() {
    let cases: &[(&str, &str)] = &[
        ("decision: nope", "unknown_action"),
        ("decision: stop teammate 1", "decision_arity_mismatch"),
        ("decision: run_to", "decision_arity_mismatch"),
        ("decision: run_to 1", "decision_argument_type_mismatch"),
        ("decision: stop because 1", "because_must_be_string"),
    ];
    for (src, code) in cases {
        assert_eq!(err_codes(&check_h(src, None)), vec![*code], "{src}");
    }
}

#[test]
fn player_number_bounds_are_enforced() {
    let valid = [
        "let x = teammate 1",
        "let x = teammate 11",
        "let x = opponent 1",
        "let x = opponent 11",
        "let x = teammates[1]",
        "let x = opponents[11]",
    ];
    for src in valid {
        assert_ok(&check_h(src, None));
    }
    let invalid = [
        "let x = teammate 0",
        "let x = teammate 12",
        "let x = opponent 0",
        "let x = opponent 12",
        "let x = teammates[0]",
        "let x = teammates[12]",
        "let x = opponents[0]",
        "let x = opponents[12]",
    ];
    for src in invalid {
        assert_eq!(
            err_codes(&check_h(src, None)),
            vec!["player_number_out_of_range"],
            "{src}"
        );
    }
}

#[test]
fn region_bounds_are_enforced() {
    let out_of_bounds = [
        "let x = region A0",
        "let x = region A41",
        "let x = region AA1",
    ];
    for src in out_of_bounds {
        assert_eq!(
            err_codes(&check_h(src, None)),
            vec!["region_out_of_bounds"],
            "{src}"
        );
    }
    let inverted = [
        "let x = region B2:A1",
        "let x = region A3:A2",
        "let x = region B1:A1",
    ];
    for src in inverted {
        assert_eq!(
            err_codes(&check_h(src, None)),
            vec!["inverted_region"],
            "{src}"
        );
    }
}

#[test]
fn max_locals_boundary_is_enforced() {
    let mut ok_source = String::new();
    for i in 0..MAX_LOCALS {
        ok_source.push_str(&format!("let v{i} = 1\n"));
    }
    assert_ok(&check_h(&ok_source, None));

    let mut err_source = String::new();
    for i in 0..=MAX_LOCALS {
        err_source.push_str(&format!("let v{i} = 1\n"));
    }
    assert_eq!(
        err_codes(&check_h(&err_source, None)),
        vec!["too_many_locals"]
    );

    let mut nested_source = ok_source;
    nested_source.push_str("if true then let nested = 1 end if\n");
    assert_eq!(
        err_codes(&check_h(&nested_source, None)),
        vec!["too_many_locals"]
    );
}

#[test]
fn sequential_scopes_reuse_local_slots() {
    let mut source = String::new();
    for i in 0..MAX_LOCALS {
        source.push_str(&format!(
            "for p in teammates[...] do let a{i} = 1 end for\n"
        ));
    }
    assert_ok(&check_h(&source, None));
}

#[test]
fn collects_independent_errors_and_suppresses_cascades() {
    let result = check_h("let a = unknown\nlet b = a + 1\nif 123 then end if", None);
    assert_eq!(
        err_codes(&result),
        vec!["unknown_identifier", "non_boolean_condition"]
    );
}

#[test]
fn unused_let_is_warned() {
    assert_eq!(
        warn_codes(&check_h("let x = 1", None)),
        vec!["unused_variable"]
    );
}

#[test]
fn write_only_let_is_still_warned() {
    assert_eq!(
        warn_codes(&check_h("let x = 1\nset x = 2", None)),
        vec!["unused_variable"]
    );
}

#[test]
fn unused_for_var_is_warned() {
    assert_eq!(
        warn_codes(&check_h("for p in teammates[...] do end for", None)),
        vec!["unused_loop_variable"]
    );
}

#[test]
fn for_var_reads_suppress_unused_warning() {
    for src in [
        "for p in teammates[...] where p in region A1 do end for",
        "for p in teammates[...] do let x = p end for",
    ] {
        let warnings = warn_codes(&check_h(src, None));
        assert!(
            !warnings.contains(&"unused_loop_variable"),
            "{src}: {warnings:?}"
        );
    }
}

#[test]
fn unreachable_code_after_decision_is_warned() {
    let warnings = warn_codes(&check_h("decision: stop\nlet x = 1", None));
    assert!(warnings.contains(&"unreachable_code"), "{warnings:?}");
}

#[test]
fn unreachable_code_after_exhaustive_if_is_warned() {
    let src = "if true then decision: stop else decision: stop end if\nlet x = 1";
    let warnings = warn_codes(&check_h(src, None));
    assert!(warnings.contains(&"unreachable_code"), "{warnings:?}");
}

#[test]
fn no_unreachable_warning_when_else_is_missing() {
    let warnings = warn_codes(&check_h(
        "if true then decision: stop end if\nlet x = 1",
        None,
    ));
    assert!(!warnings.contains(&"unreachable_code"), "{warnings:?}");
}

#[test]
fn no_unreachable_warning_when_a_branch_does_not_exit() {
    let src = "if true then decision: stop else let y = 1 end if\nlet x = 1";
    let warnings = warn_codes(&check_h(src, None));
    assert!(!warnings.contains(&"unreachable_code"), "{warnings:?}");
}

#[test]
fn self_in_teammates_is_warned() {
    let warnings = warn_codes(&check_h("let x = teammates[7, 9]", Some(7)));
    assert!(warnings.contains(&"self_in_teammates_list"), "{warnings:?}");

    let warnings = warn_codes(&check_h("let x = teammates[7, 9]", None));
    assert!(
        !warnings.contains(&"self_in_teammates_list"),
        "{warnings:?}"
    );
}
