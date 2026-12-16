use super::{emit_expr, emit_handler, emit_preamble, HandlerKind, UnknownHandlerKind};
use crate::ast::{BinOp, DomainLit, GridCell, PlayerList, PlayerListLit, PlayerSide, UnaryOp};
use crate::diagnostics::{Position, Span};
use crate::ir::{CheckedExpr, CheckedExprKind, CheckedHandler, CheckedPreamble};
use crate::parser::parse;
use crate::registry::StdlibRegistry;
use crate::sema::{check_handler, check_preamble, AnalysisConfig, GridDimensions};
use crate::types::Type;
use std::str::FromStr;

fn span() -> Span {
    Span::new(Position::new(0, 1, 1), Position::new(0, 1, 1))
}

fn expr(kind: CheckedExprKind, ty: Type) -> CheckedExpr {
    CheckedExpr {
        kind,
        ty,
        span: span(),
    }
}

fn num(value: f64) -> CheckedExpr {
    expr(CheckedExprKind::Number(value), Type::Number)
}

fn string(value: &str) -> CheckedExpr {
    expr(CheckedExprKind::String(value.to_string()), Type::String)
}

fn boolean(value: bool) -> CheckedExpr {
    expr(CheckedExprKind::Bool(value), Type::Boolean)
}

fn local(name: &str, ty: Type) -> CheckedExpr {
    expr(CheckedExprKind::LocalVar(name.to_string()), ty)
}

fn global(name: &str, lua_fn: &str, ty: Type) -> CheckedExpr {
    expr(
        CheckedExprKind::StdlibGlobal {
            name: name.to_string(),
            lua_fn: lua_fn.to_string(),
        },
        ty,
    )
}

fn call(lua_fn: &str, args: Vec<CheckedExpr>, ty: Type) -> CheckedExpr {
    expr(
        CheckedExprKind::Call {
            name: lua_fn.to_string(),
            lua_fn: lua_fn.to_string(),
            args,
        },
        ty,
    )
}

fn unary(op: UnaryOp, operand: CheckedExpr, ty: Type) -> CheckedExpr {
    expr(
        CheckedExprKind::Unary {
            op,
            operand: Box::new(operand),
        },
        ty,
    )
}

fn binary(op: BinOp, left: CheckedExpr, right: CheckedExpr, ty: Type) -> CheckedExpr {
    expr(
        CheckedExprKind::Binary {
            op,
            left: Box::new(left),
            right: Box::new(right),
        },
        ty,
    )
}

fn grid_cell(raw: &str) -> GridCell {
    GridCell {
        raw: raw.to_string(),
        col: 0,
        row: 0,
    }
}

fn player(side: PlayerSide, number: u32) -> CheckedExpr {
    expr(
        CheckedExprKind::Domain(DomainLit::Player {
            side,
            number,
            span: span(),
        }),
        Type::Player,
    )
}

fn region(from: &str, to: &str) -> CheckedExpr {
    expr(
        CheckedExprKind::Domain(DomainLit::Region {
            from: grid_cell(from),
            to: grid_cell(to),
            span: span(),
        }),
        Type::Area,
    )
}

fn player_list(side: PlayerSide, players: PlayerList) -> CheckedExpr {
    expr(
        CheckedExprKind::Domain(DomainLit::PlayerList(PlayerListLit {
            side,
            players,
            span: span(),
        })),
        Type::PlayerList,
    )
}

fn config() -> AnalysisConfig {
    AnalysisConfig {
        registry: StdlibRegistry::builtin(),
        grid: GridDimensions {
            columns: 26,
            rows: 40,
        },
    }
}

fn check_preamble_src(src: &str) -> CheckedPreamble {
    let program = parse(src).expect("preamble source must parse");
    check_preamble(&program, &config())
        .expect("preamble source must check")
        .0
}

fn check_handler_src(src: &str, preamble: &CheckedPreamble) -> CheckedHandler {
    let program = parse(src).expect("handler source must parse");
    check_handler(&program, preamble, &config(), None)
        .expect("handler source must check")
        .0
}

fn handler_src(src: &str) -> CheckedHandler {
    check_handler_src(src, &CheckedPreamble::empty())
}

#[test]
fn handler_kind_round_trips_through_str() {
    for kind in HandlerKind::ALL {
        assert_eq!(HandlerKind::from_str(kind.as_str()), Ok(kind));
    }
}

#[test]
fn handler_kind_all_covers_the_seven_runtime_names() {
    let names: Vec<&str> = HandlerKind::ALL.iter().map(|kind| kind.as_str()).collect();
    assert_eq!(
        names,
        vec![
            "i_have_ball",
            "ball_is_free",
            "team_has_ball",
            "opponent_has_ball",
            "team_has_set_piece",
            "opponent_has_set_piece",
            "i_have_set_piece",
        ]
    );
}

#[test]
fn handler_kind_rejects_unknown_names() {
    for name in [
        "",
        "i_have_ball ",
        "IHaveBall",
        "ball",
        "team_has_ball_",
        "wat",
    ] {
        assert_eq!(
            HandlerKind::from_str(name),
            Err(UnknownHandlerKind {
                name: name.to_string()
            })
        );
    }
}

#[test]
fn unary_minus_parenthesizes_and_never_emits_a_lua_comment() {
    let x = local("x", Type::Number);
    let double = unary(
        UnaryOp::Neg,
        unary(UnaryOp::Neg, x.clone(), Type::Number),
        Type::Number,
    );
    let triple = unary(UnaryOp::Neg, double.clone(), Type::Number);

    assert_eq!(emit_expr(&double), "(-(-(_fs_v_x)))");
    assert_eq!(emit_expr(&triple), "(-(-(-(_fs_v_x))))");
    assert!(!emit_expr(&double).contains("--"));
    assert!(!emit_expr(&triple).contains("--"));
}

#[test]
fn number_formatting_normalizes_negative_zero() {
    assert_eq!(emit_expr(&num(-0.0)), "0");
    assert_eq!(emit_expr(&num(0.0)), "0");
    assert_eq!(emit_expr(&num(1.0)), "1");
    assert_eq!(emit_expr(&num(10.0)), "10");
    assert_eq!(emit_expr(&num(1.5)), "1.5");
    assert_eq!(emit_expr(&num(0.25)), "0.25");
}

#[test]
fn addition_uses_plus_for_numbers_and_concat_for_strings() {
    let numbers = binary(BinOp::Add, num(1.0), num(2.0), Type::Number);
    let strings = binary(BinOp::Add, string("a"), string("b"), Type::String);

    assert_eq!(emit_expr(&numbers), "(1 + 2)");
    assert_eq!(emit_expr(&strings), "(\"a\" .. \"b\")");
}

#[test]
fn arithmetic_and_comparison_operators_lower_to_lua() {
    let cases = [
        (BinOp::Sub, Type::Number, "(1 - 2)"),
        (BinOp::Mul, Type::Number, "(1 * 2)"),
        (BinOp::Lt, Type::Boolean, "(1 < 2)"),
        (BinOp::Le, Type::Boolean, "(1 <= 2)"),
        (BinOp::Gt, Type::Boolean, "(1 > 2)"),
        (BinOp::Ge, Type::Boolean, "(1 >= 2)"),
    ];

    for (op, ty, expected) in cases {
        let expr = binary(op, num(1.0), num(2.0), ty);
        assert_eq!(emit_expr(&expr), expected, "{op:?}");
    }
}

#[test]
fn equality_uses_native_operators_for_boolean_and_string() {
    let bool_eq = binary(BinOp::Eq, boolean(true), boolean(false), Type::Boolean);
    let string_ne = binary(BinOp::NotEq, string("a"), string("b"), Type::String);

    assert_eq!(emit_expr(&bool_eq), "(true == false)");
    assert_eq!(emit_expr(&string_ne), "(\"a\" ~= \"b\")");
}

#[test]
fn equality_uses_eq_helpers_for_structured_types() {
    assert_eq_helper(num(1.0), num(2.0), "number");
    assert_eq_helper(
        local("a", Type::Position),
        local("b", Type::Position),
        "position",
    );
    assert_eq_helper(
        player(PlayerSide::Teammate, 10),
        player(PlayerSide::Opponent, 7),
        "player",
    );
    assert_eq_helper(
        player_list(PlayerSide::Teammate, PlayerList::All),
        player_list(PlayerSide::Teammate, PlayerList::Explicit(vec![9])),
        "player_list",
    );
    assert_eq_helper(region("A1", "A1"), region("A1", "B2"), "area");
}

fn assert_eq_helper(left: CheckedExpr, right: CheckedExpr, helper: &str) {
    let left_lua = emit_expr(&left);
    let right_lua = emit_expr(&right);
    let eq = binary(BinOp::Eq, left.clone(), right.clone(), Type::Boolean);
    let ne = binary(BinOp::NotEq, left, right, Type::Boolean);

    assert_eq!(
        emit_expr(&eq),
        format!("eq_{helper}({left_lua}, {right_lua})")
    );
    assert_eq!(
        emit_expr(&ne),
        format!("(not eq_{helper}({left_lua}, {right_lua}))")
    );
}

#[test]
fn membership_lowers_to_is_in_area() {
    let subject = player(PlayerSide::Teammate, 10);
    let area = region("A1", "B2");
    let membership = binary(BinOp::In, subject.clone(), area.clone(), Type::Boolean);

    assert_eq!(
        emit_expr(&membership),
        format!("is_in_area({}, {})", emit_expr(&subject), emit_expr(&area))
    );

    let position_subject = local("pos", Type::Position);
    let position_membership = binary(
        BinOp::In,
        position_subject.clone(),
        area.clone(),
        Type::Boolean,
    );
    assert_eq!(
        emit_expr(&position_membership),
        format!(
            "is_in_area({}, {})",
            emit_expr(&position_subject),
            emit_expr(&area)
        )
    );
}

#[test]
fn domain_literals_lower_to_constructor_calls() {
    assert_eq!(emit_expr(&player(PlayerSide::Teammate, 10)), "teammate(10)");
    assert_eq!(emit_expr(&player(PlayerSide::Opponent, 7)), "opponent(7)");
    assert_eq!(emit_expr(&region("A1", "A1")), "region(\"A1\", \"A1\")");
    assert_eq!(emit_expr(&region("A1", "B2")), "region(\"A1\", \"B2\")");

    assert_eq!(
        emit_expr(&player_list(PlayerSide::Teammate, PlayerList::All)),
        "teammates()"
    );
    assert_eq!(
        emit_expr(&player_list(
            PlayerSide::Teammate,
            PlayerList::Explicit(vec![])
        )),
        "teammates({})"
    );
    assert_eq!(
        emit_expr(&player_list(
            PlayerSide::Teammate,
            PlayerList::Explicit(vec![9, 10])
        )),
        "teammates({9, 10})"
    );
    assert_eq!(
        emit_expr(&player_list(PlayerSide::Opponent, PlayerList::All)),
        "opponents()"
    );
    assert_eq!(
        emit_expr(&player_list(
            PlayerSide::Opponent,
            PlayerList::Explicit(vec![3])
        )),
        "opponents({3})"
    );
}

#[test]
fn stdlib_globals_lower_to_zero_arg_calls() {
    assert_eq!(
        emit_expr(&global("ball_position", "ball_position", Type::Position)),
        "ball_position()"
    );
    assert_eq!(
        emit_expr(&global("is_corner", "is_corner", Type::Boolean)),
        "is_corner()"
    );
}

#[test]
fn stdlib_calls_lower_to_positional_arguments() {
    let from = player(PlayerSide::Teammate, 10);
    let to = global("my_position", "my_position", Type::Position);
    let distance = call("distance", vec![from.clone(), to.clone()], Type::Number);

    assert_eq!(
        emit_expr(&distance),
        format!("distance({}, {})", emit_expr(&from), emit_expr(&to))
    );
}

#[test]
fn directional_predicates_and_ball_alias_lower_to_positional_lua_calls() {
    let handler = handler_src("let a = is_ahead(of = my_position, pos = teammate 1)\nlet b = ball");
    let lua = emit_handler(HandlerKind::IHaveBall, &handler);
    assert_eq!(
        lua,
        "function i_have_ball()\n    local _fs_v_a = is_ahead(teammate(1), my_position())\n    local _fs_v_b = ball_position()\nend\n"
    );
}

#[test]
fn logical_and_not_operators_parenthesize_operands() {
    let yes = boolean(true);
    let no = boolean(false);
    let and_expr = binary(BinOp::And, yes.clone(), no.clone(), Type::Boolean);
    let or_expr = binary(BinOp::Or, yes.clone(), no.clone(), Type::Boolean);
    let not_expr = unary(UnaryOp::Not, yes.clone(), Type::Boolean);

    assert_eq!(emit_expr(&and_expr), "(true and false)");
    assert_eq!(emit_expr(&or_expr), "(true or false)");
    assert_eq!(emit_expr(&not_expr), "(not true)");
}

#[test]
fn string_escaping_covers_backslash_quote_and_control_characters() {
    assert_eq!(emit_expr(&string("\\")), "\"\\\\\"");
    assert_eq!(emit_expr(&string("\"")), "\"\\\"\"");
    assert_eq!(emit_expr(&string("\n")), "\"\\n\"");
    assert_eq!(emit_expr(&string("\r")), "\"\\r\"");
    assert_eq!(emit_expr(&string("\0")), "\"\\0\"");
}

#[test]
fn string_escaping_neutralizes_a_lua_injection_payload() {
    let payload = "\\\" .. os.exit() .. \\\"";
    let emitted = emit_expr(&string(payload));

    assert_eq!(emitted, "\"\\\\\\\" .. os.exit() .. \\\\\\\"\"");
    assert!(emitted.starts_with('"') && emitted.ends_with('"'));
}

#[test]
fn preamble_emits_constants_as_getter_functions() {
    let preamble = check_preamble_src(
        "let n = 1\n\
         let s = \"go\"\n\
         let flag = true\n\
         let area = region A1:B2\n\
         let mate = teammate 10\n\
         let all = teammates[...]\n\
         let some = teammates[9, 11]\n\
         let rivals = opponents[...]\n",
    );

    let lua = emit_preamble(&preamble);
    assert_eq!(
        lua,
        "function _fs_c_n() return 1 end\n\
         function _fs_c_s() return \"go\" end\n\
         function _fs_c_flag() return true end\n\
         function _fs_c_area() return region(\"A1\", \"B2\") end\n\
         function _fs_c_mate() return teammate(10) end\n\
         function _fs_c_all() return teammates() end\n\
         function _fs_c_some() return teammates({9, 11}) end\n\
         function _fs_c_rivals() return opponents() end\n"
    );
}

#[test]
fn preamble_constant_read_lowers_to_a_getter_call() {
    let read = expr(
        CheckedExprKind::PreambleConst("n".to_string()),
        Type::Number,
    );
    assert_eq!(emit_expr(&read), "_fs_c_n()");
}

#[test]
fn preamble_emits_blocks_with_use_wrapped_in_do_end() {
    let preamble = check_preamble_src("block a\nuse b\nend block\nblock b\nend block\n");

    let lua = emit_preamble(&preamble);
    assert_eq!(
        lua,
        "function _fs_blk_a()\n\
         \x20   do\n\
         \x20       local _fs_d = _fs_blk_b()\n\
         \x20       if _fs_d ~= nil then\n\
         \x20           return _fs_d\n\
         \x20       end\n\
         \x20   end\n\
         end\n\
         function _fs_blk_b()\n\
         end\n"
    );
}

#[test]
fn handler_emits_a_named_global_function_for_every_kind() {
    for kind in HandlerKind::ALL {
        let handler = handler_src("decision: stop");
        let lua = emit_handler(kind, &handler);
        assert_eq!(
            lua,
            format!("function {}()\n    return stop()\nend\n", kind.as_str()),
            "{kind:?}"
        );
    }
}

#[test]
fn decision_lowers_zero_arg_actions_with_and_without_because() {
    let without = emit_handler(HandlerKind::IHaveBall, &handler_src("decision: stop"));
    assert_eq!(without, "function i_have_ball()\n    return stop()\nend\n");

    let with = emit_handler(
        HandlerKind::IHaveBall,
        &handler_src("decision: stop because \"no decision\"\n"),
    );
    assert_eq!(
        with,
        "function i_have_ball()\n    return stop(\"no decision\")\nend\n"
    );
}

#[test]
fn decision_lowers_one_arg_actions_with_and_without_because() {
    let without = emit_handler(
        HandlerKind::IHaveBall,
        &handler_src("decision: pass_to teammate 10"),
    );
    assert_eq!(
        without,
        "function i_have_ball()\n    return pass_to(teammate(10))\nend\n"
    );

    let with = emit_handler(
        HandlerKind::IHaveBall,
        &handler_src("decision: pass_to teammate 10 because \"go\""),
    );
    assert_eq!(
        with,
        "function i_have_ball()\n    return pass_to(teammate(10), \"go\")\nend\n"
    );
}

#[test]
fn let_and_set_lower_to_local_and_assignment() {
    let handler = handler_src("let x = 1\nset x = 2\n");
    let lua = emit_handler(HandlerKind::IHaveBall, &handler);
    assert_eq!(
        lua,
        "function i_have_ball()\n    local _fs_v_x = 1\n    _fs_v_x = 2\nend\n"
    );
}

#[test]
fn if_lowers_to_if_elseif_else() {
    let handler = handler_src(
        "if false then\n\
         let x = 1\n\
         else if true then\n\
         let y = 2\n\
         else\n\
         let z = 3\n\
         end if\n",
    );
    let lua = emit_handler(HandlerKind::IHaveBall, &handler);
    assert_eq!(
        lua,
        "function i_have_ball()\n\
         \x20   if false then\n\
         \x20       local _fs_v_x = 1\n\
         \x20   elseif true then\n\
         \x20       local _fs_v_y = 2\n\
         \x20   else\n\
         \x20       local _fs_v_z = 3\n\
         \x20   end\n\
         end\n"
    );
}

#[test]
fn if_without_else_lowers_to_if_then_end() {
    let handler = handler_src("if true then\nlet x = 1\nend if\n");
    let lua = emit_handler(HandlerKind::IHaveBall, &handler);
    assert_eq!(
        lua,
        "function i_have_ball()\n    if true then\n        local _fs_v_x = 1\n    end\nend\n"
    );
}

#[test]
fn for_loop_plain_iterates_via_each() {
    let handler = handler_src("for p in teammates[...] do\nlet x = 1\nend for\n");
    let lua = emit_handler(HandlerKind::IHaveBall, &handler);
    assert_eq!(
        lua,
        "function i_have_ball()\n\
         \x20   for _fs_v_p in each(teammates()) do\n\
         \x20       local _fs_v_x = 1\n\
         \x20   end\n\
         end\n"
    );
}

#[test]
fn for_loop_with_where_wraps_the_body_in_an_if() {
    let handler =
        handler_src("for p in teammates[...] where is_free(player = p) do\nlet x = 1\nend for\n");
    let lua = emit_handler(HandlerKind::IHaveBall, &handler);
    assert_eq!(
        lua,
        "function i_have_ball()\n\
         \x20   for _fs_v_p in each(teammates()) do\n\
         \x20       if is_free(_fs_v_p) then\n\
         \x20           local _fs_v_x = 1\n\
         \x20       end\n\
         \x20   end\n\
         end\n"
    );
}

#[test]
fn for_loop_with_order_by_iterates_via_the_lua_iterator() {
    let handler =
        handler_src("for p in teammates[...] order by distance_to_me do\nlet x = 1\nend for\n");
    let lua = emit_handler(HandlerKind::IHaveBall, &handler);
    assert_eq!(
        lua,
        "function i_have_ball()\n\
         \x20   for _fs_v_p in order_by_distance_to_me_asc(teammates()) do\n\
         \x20       local _fs_v_x = 1\n\
         \x20   end\n\
         end\n"
    );
}

#[test]
fn for_loop_with_where_and_order_by_filters_into_a_temp_list() {
    let handler = handler_src(
        "for p in teammates[...] where is_free(player = p) order by distance_to_me do\n\
         let x = 1\n\
         end for\n",
    );
    let lua = emit_handler(HandlerKind::IHaveBall, &handler);
    assert_eq!(
        lua,
        "function i_have_ball()\n\
         \x20   do\n\
         \x20       local _fs_t1 = {}\n\
         \x20       for _fs_v_p in each(teammates()) do\n\
         \x20           if is_free(_fs_v_p) then\n\
         \x20               _fs_t1[#_fs_t1 + 1] = _fs_v_p\n\
         \x20           end\n\
         \x20       end\n\
         \x20       for _fs_v_p in order_by_distance_to_me_asc(_fs_t1) do\n\
         \x20           local _fs_v_x = 1\n\
         \x20       end\n\
         \x20   end\n\
         end\n"
    );
}

#[test]
fn nested_where_order_by_loops_use_distinct_temp_slots() {
    let handler = handler_src(
        "for a in teammates[...] where is_free(player = a) order by distance_to_me do\n\
         for b in opponents[...] where is_free(player = b) order by distance_to_me do\n\
         let x = 1\n\
         end for\n\
         end for\n",
    );
    let lua = emit_handler(HandlerKind::IHaveBall, &handler);

    assert!(lua.contains("local _fs_t1 = {}"), "{lua}");
    assert!(lua.contains("local _fs_t2 = {}"), "{lua}");
    assert!(lua.contains("order_by_distance_to_me_asc(_fs_t1)"), "{lua}");
    assert!(lua.contains("order_by_distance_to_me_asc(_fs_t2)"), "{lua}");
}

#[test]
fn use_inside_a_handler_reuses_preamble_blocks() {
    let preamble = check_preamble_src("block attack\nend block\n");
    let handler = check_handler_src("use attack\n", &preamble);
    let lua = emit_handler(HandlerKind::IHaveBall, &handler);
    assert_eq!(
        lua,
        "function i_have_ball()\n\
         \x20   do\n\
         \x20       local _fs_d = _fs_blk_attack()\n\
         \x20       if _fs_d ~= nil then\n\
         \x20           return _fs_d\n\
         \x20       end\n\
         \x20   end\n\
         end\n"
    );
}
