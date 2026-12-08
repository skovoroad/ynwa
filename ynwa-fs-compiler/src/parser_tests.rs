use crate::ast::BinOp::{Add, And, Mul, Or, Sub};
use crate::ast::*;
use crate::diagnostics::{Diagnostic, DiagnosticKind, Position, Span};
use crate::parser::parse;

fn dummy_span() -> Span {
    Span::new(Position::new(0, 0, 0), Position::new(0, 0, 0))
}

fn e(kind: ExprKind) -> Expr {
    Expr {
        kind,
        span: dummy_span(),
    }
}

fn num(v: f64) -> ExprKind {
    ExprKind::Number(v)
}

fn ident(name: &str) -> ExprKind {
    ExprKind::Ident(name.to_string())
}

fn bool_lit(v: bool) -> ExprKind {
    ExprKind::Bool(v)
}

fn str_lit(v: &str) -> ExprKind {
    ExprKind::String(v.to_string())
}

fn unary(op: UnaryOp, operand: ExprKind) -> ExprKind {
    ExprKind::Unary {
        op,
        operand: Box::new(e(operand)),
    }
}

fn binary(op: BinOp, left: ExprKind, right: ExprKind) -> ExprKind {
    ExprKind::Binary {
        op,
        left: Box::new(e(left)),
        right: Box::new(e(right)),
    }
}

fn stripped(expr: &Expr) -> ExprKind {
    match &expr.kind {
        ExprKind::Number(v) => ExprKind::Number(*v),
        ExprKind::String(v) => ExprKind::String(v.clone()),
        ExprKind::Bool(v) => ExprKind::Bool(*v),
        ExprKind::Ident(v) => ExprKind::Ident(v.clone()),
        ExprKind::Domain(d) => ExprKind::Domain(d.clone()),
        ExprKind::Call(c) => ExprKind::Call(c.clone()),
        ExprKind::Unary { op, operand } => ExprKind::Unary {
            op: *op,
            operand: Box::new(e(stripped(operand))),
        },
        ExprKind::Binary { op, left, right } => ExprKind::Binary {
            op: *op,
            left: Box::new(e(stripped(left))),
            right: Box::new(e(stripped(right))),
        },
    }
}

fn parse_program(src: &str) -> Program {
    parse(src).unwrap_or_else(|err| panic!("must parse `{src}`: {err}"))
}

fn parse_single_stmt(src: &str) -> Stmt {
    let program = parse_program(src);
    assert_eq!(program.items.len(), 1, "expected one item for `{src}`");
    match program.items.into_iter().next().unwrap() {
        TopLevelItem::Stmt(stmt) => *stmt,
        other => panic!("expected statement for `{src}`, got {other:?}"),
    }
}

fn parse_expr(src: &str) -> Expr {
    let stmt = parse_single_stmt(&format!("let x = {src}"));
    match stmt {
        Stmt::Let { value, .. } => value,
        other => panic!("expected let for `{src}`, got {other:?}"),
    }
}

fn player_lit(expr: &Expr) -> (PlayerSide, u32) {
    match &expr.kind {
        ExprKind::Domain(DomainLit::Player { side, number, .. }) => (*side, *number),
        other => panic!("expected player literal, got {other:?}"),
    }
}

fn cell(raw: &str, col: u32, row: u32) -> GridCell {
    GridCell {
        raw: raw.to_string(),
        col,
        row,
    }
}

fn region_lit(expr: &Expr) -> (GridCell, GridCell) {
    match &expr.kind {
        ExprKind::Domain(DomainLit::Region { from, to, .. }) => (from.clone(), to.clone()),
        other => panic!("expected region literal, got {other:?}"),
    }
}

fn player_list_lit(expr: &Expr) -> (PlayerSide, PlayerList) {
    match &expr.kind {
        ExprKind::Domain(DomainLit::PlayerList(list)) => (list.side, list.players.clone()),
        other => panic!("expected player list literal, got {other:?}"),
    }
}

#[test]
fn parses_top_level_blocks_and_statements() {
    let program = parse_program("block a\nend block\nlet x = 1\nuse a");
    assert_eq!(program.items.len(), 3);
    assert!(matches!(program.items[0], TopLevelItem::Block(_)));
    assert!(matches!(
        &program.items[1],
        TopLevelItem::Stmt(stmt) if matches!(stmt.as_ref(), Stmt::Let { .. })
    ));
    assert!(matches!(
        &program.items[2],
        TopLevelItem::Stmt(stmt) if matches!(stmt.as_ref(), Stmt::Use { .. })
    ));
}

#[test]
fn parses_block_declaration() {
    let program = parse_program("block my_block\nlet x = 1\nset x = 2\nend block");
    assert_eq!(program.items.len(), 1);
    match &program.items[0] {
        TopLevelItem::Block(block) => {
            assert_eq!(block.name.node, "my_block");
            assert_eq!(block.body.len(), 2);
        }
        other => panic!("expected block, got {other:?}"),
    }
}

#[test]
fn parses_let_and_set_statements() {
    match parse_single_stmt("let x = 1") {
        Stmt::Let { name, value, .. } => {
            assert_eq!(name.node, "x");
            assert_eq!(stripped(&value), num(1.0));
        }
        other => panic!("expected let, got {other:?}"),
    }

    match parse_single_stmt("set y = true") {
        Stmt::Set { name, value, .. } => {
            assert_eq!(name.node, "y");
            assert_eq!(stripped(&value), bool_lit(true));
        }
        other => panic!("expected set, got {other:?}"),
    }
}

fn ident_name(expr: &Expr) -> &str {
    match &expr.kind {
        ExprKind::Ident(name) => name,
        other => panic!("expected identifier, got {other:?}"),
    }
}

#[test]
fn parses_if_forms() {
    let cases: [(&str, usize, usize, &[&str]); 4] = [
        ("if a then\nlet x = 1\nend if", 0, 0, &["a"]),
        (
            "if a then\nlet x = 1\nelse\nlet y = 2\nend if",
            0,
            1,
            &["a"],
        ),
        (
            "if a then\nlet x = 1\nelse if b then\nlet y = 2\nend if",
            1,
            0,
            &["a", "b"],
        ),
        (
            "if a then\nlet x = 1\nelse if b then\nlet y = 2\nelse if c then\nlet z = 3\nelse\nlet w = 4\nend if",
            2,
            1,
            &["a", "b", "c"],
        ),
    ];

    for (src, else_if_count, else_body_len, conditions) in cases {
        match parse_single_stmt(src) {
            Stmt::If(if_stmt) => {
                assert_eq!(if_stmt.else_if_branches.len(), else_if_count, "for `{src}`");
                assert_eq!(if_stmt.else_body.len(), else_body_len, "for `{src}`");
                assert_eq!(if_stmt.if_branch.body.len(), 1, "for `{src}`");
                assert!(
                    if_stmt.else_if_branches.iter().all(|b| b.body.len() == 1),
                    "for `{src}`"
                );

                let got: Vec<&str> = std::iter::once(&if_stmt.if_branch.condition)
                    .chain(if_stmt.else_if_branches.iter().map(|b| &b.condition))
                    .map(ident_name)
                    .collect();
                assert_eq!(got, conditions, "for `{src}`");
            }
            other => panic!("expected if for `{src}`, got {other:?}"),
        }
    }
}

#[test]
fn parses_for_with_all_clause_combinations() {
    let cases: Vec<(&str, Option<SortDirection>, bool)> = vec![
        ("", None, false),
        (
            "order by distance_to_me asc",
            Some(SortDirection::Asc),
            false,
        ),
        (
            "order by distance_to_me desc",
            Some(SortDirection::Desc),
            false,
        ),
        ("order by distance_to_me", Some(SortDirection::Asc), false),
        ("where true", None, true),
        (
            "order by distance_to_me asc\nwhere true",
            Some(SortDirection::Asc),
            true,
        ),
        (
            "where true\norder by distance_to_me desc",
            Some(SortDirection::Desc),
            true,
        ),
    ];
    for (clauses, dir, has_where) in cases {
        let src = format!("for p in teammates[]\n{clauses}\ndo\nlet x = 1\nend for");
        match parse_single_stmt(&src) {
            Stmt::For(for_stmt) => {
                assert_eq!(for_stmt.var.node, "p", "for `{src}`");
                assert_eq!(
                    for_stmt.order_by.as_ref().map(|o| o.direction),
                    dir,
                    "for `{src}`"
                );
                assert_eq!(for_stmt.where_clause.is_some(), has_where, "for `{src}`");
                if let Some(order_by) = &for_stmt.order_by {
                    assert_eq!(order_by.key.node, "distance_to_me", "for `{src}`");
                }
                assert_eq!(for_stmt.body.len(), 1, "for `{src}`");
            }
            other => panic!("expected for, got {other:?} for `{src}`"),
        }
    }
}

#[test]
fn parses_use_statement() {
    match parse_single_stmt("use my_block") {
        Stmt::Use { name, .. } => assert_eq!(name.node, "my_block"),
        other => panic!("expected use, got {other:?}"),
    }
}

#[test]
fn parses_decision_statement_forms() {
    let d = match parse_single_stmt("decision: chase_ball") {
        Stmt::Decision(d) => d,
        other => panic!("expected decision, got {other:?}"),
    };
    assert_eq!(d.action.node, "chase_ball");
    assert!(d.arg.is_none());
    assert!(d.reason.is_none());

    let d = match parse_single_stmt(r#"decision: chase_ball because "press""#) {
        Stmt::Decision(d) => d,
        other => panic!("expected decision, got {other:?}"),
    };
    assert_eq!(d.action.node, "chase_ball");
    assert!(d.arg.is_none());
    assert_eq!(stripped(d.reason.as_ref().unwrap()), str_lit("press"));

    let d = match parse_single_stmt(r#"decision: run_to target because "go""#) {
        Stmt::Decision(d) => d,
        other => panic!("expected decision, got {other:?}"),
    };
    assert_eq!(d.action.node, "run_to");
    assert_eq!(stripped(d.arg.as_ref().unwrap()), ident("target"));
    assert_eq!(stripped(d.reason.as_ref().unwrap()), str_lit("go"));

    let d = match parse_single_stmt(r#"decision: run_to target because "go " + "home""#) {
        Stmt::Decision(d) => d,
        other => panic!("expected decision, got {other:?}"),
    };
    assert_eq!(d.action.node, "run_to");
    assert_eq!(stripped(d.arg.as_ref().unwrap()), ident("target"));
    assert_eq!(
        stripped(d.reason.as_ref().unwrap()),
        binary(Add, str_lit("go "), str_lit("home"))
    );

    let d = match parse_single_stmt("decision: run_to target") {
        Stmt::Decision(d) => d,
        other => panic!("expected decision, got {other:?}"),
    };
    assert_eq!(d.action.node, "run_to");
    assert_eq!(stripped(d.arg.as_ref().unwrap()), ident("target"));
    assert!(d.reason.is_none());

    let program = parse_program("decision: chase_ball\nlet x = 1");
    assert_eq!(program.items.len(), 2);
    match &program.items[0] {
        TopLevelItem::Stmt(stmt) => {
            assert!(matches!(stmt.as_ref(), Stmt::Decision(d) if d.arg.is_none()));
        }
        other => panic!("expected decision, got {other:?}"),
    }
}

#[test]
fn parses_domain_literals() {
    assert_eq!(
        player_lit(&parse_expr("teammate 0")),
        (PlayerSide::Teammate, 0)
    );
    assert_eq!(
        player_lit(&parse_expr("teammate 12")),
        (PlayerSide::Teammate, 12)
    );
    assert_eq!(
        player_lit(&parse_expr("opponent 7")),
        (PlayerSide::Opponent, 7)
    );

    assert_eq!(
        region_lit(&parse_expr("region a1")),
        (cell("A1", 1, 1), cell("A1", 1, 1))
    );
    assert_eq!(
        region_lit(&parse_expr("region A1:b2")),
        (cell("A1", 1, 1), cell("B2", 2, 2))
    );
    assert_eq!(
        region_lit(&parse_expr("region A0")),
        (cell("A0", 1, 0), cell("A0", 1, 0))
    );
    assert_eq!(
        region_lit(&parse_expr("region AA10:AB20")),
        (cell("AA10", 27, 10), cell("AB20", 28, 20))
    );
    assert_eq!(
        region_lit(&parse_expr("region AAAAAAA1")),
        (
            cell("AAAAAAA1", 321_272_407, 1),
            cell("AAAAAAA1", 321_272_407, 1)
        )
    );

    assert_eq!(
        player_list_lit(&parse_expr("teammates[]")),
        (PlayerSide::Teammate, PlayerList::Explicit(vec![]))
    );
    assert_eq!(
        player_list_lit(&parse_expr("teammates[...]")),
        (PlayerSide::Teammate, PlayerList::All)
    );
    assert_eq!(
        player_list_lit(&parse_expr("teammates[9, 9, 10]")),
        (PlayerSide::Teammate, PlayerList::Explicit(vec![9, 9, 10]))
    );
    assert_eq!(
        player_list_lit(&parse_expr("opponents[1, 2]")),
        (PlayerSide::Opponent, PlayerList::Explicit(vec![1, 2]))
    );
}

#[test]
fn parses_calls_with_named_args_and_empty_args() {
    let expr = parse_expr("foo()");
    match &expr.kind {
        ExprKind::Call(call) => {
            assert_eq!(call.name.node, "foo");
            assert!(call.args.is_empty());
        }
        other => panic!("expected call, got {other:?}"),
    }

    let expr = parse_single_stmt("let x = distance(from = teammate 10, to = ball_position)");
    let expr = match expr {
        Stmt::Let { value, .. } => value,
        other => panic!("expected let, got {other:?}"),
    };
    match &expr.kind {
        ExprKind::Call(call) => {
            assert_eq!(call.name.node, "distance");
            assert_eq!(call.args.len(), 2);
            assert_eq!(call.args[0].name.node, "from");
            assert_eq!(
                call.args[0].name.span,
                first_span(
                    "let x = distance(from = teammate 10, to = ball_position)",
                    "from"
                )
            );
            assert_eq!(call.args[1].name.node, "to");
            assert_eq!(player_lit(&call.args[0].value), (PlayerSide::Teammate, 10));
            assert_eq!(stripped(&call.args[1].value), ident("ball_position"));
        }
        other => panic!("expected call, got {other:?}"),
    }
}

#[test]
fn parses_primary_expressions() {
    assert_eq!(stripped(&parse_expr("true")), bool_lit(true));
    assert_eq!(stripped(&parse_expr("false")), bool_lit(false));
    assert_eq!(stripped(&parse_expr(r#""hi""#)), str_lit("hi"));
    assert_eq!(stripped(&parse_expr("10.5")), num(10.5));
    assert_eq!(stripped(&parse_expr("07")), num(7.0));
    assert_eq!(stripped(&parse_expr(".5")), num(0.5));
    assert_eq!(stripped(&parse_expr("10.")), num(10.0));
    assert_eq!(stripped(&parse_expr("(a)")), ident("a"));
}

#[test]
fn parses_operator_precedence() {
    assert_eq!(
        stripped(&parse_expr("1 + 2 * 3")),
        binary(Add, num(1.0), binary(Mul, num(2.0), num(3.0)))
    );
    assert_eq!(
        stripped(&parse_expr("(1 + 2) * 3")),
        binary(Mul, binary(Add, num(1.0), num(2.0)), num(3.0))
    );
    assert_eq!(
        stripped(&parse_expr("a or b and c")),
        binary(Or, ident("a"), binary(And, ident("b"), ident("c")))
    );
    assert_eq!(
        stripped(&parse_expr("not a and b")),
        binary(And, unary(UnaryOp::Not, ident("a")), ident("b"))
    );
    assert_eq!(
        stripped(&parse_expr("not a == b")),
        unary(UnaryOp::Not, binary(BinOp::Eq, ident("a"), ident("b")))
    );
    assert_eq!(
        stripped(&parse_expr("a < b and c")),
        binary(And, binary(BinOp::Lt, ident("a"), ident("b")), ident("c"))
    );
    assert_eq!(
        stripped(&parse_expr("-a * b")),
        binary(Mul, unary(UnaryOp::Neg, ident("a")), ident("b"))
    );
    assert_eq!(
        stripped(&parse_expr("x in r")),
        binary(BinOp::In, ident("x"), ident("r"))
    );
}

#[test]
fn parses_left_associativity() {
    assert_eq!(
        stripped(&parse_expr("a + b + c")),
        binary(Add, binary(Add, ident("a"), ident("b")), ident("c"))
    );
    assert_eq!(
        stripped(&parse_expr("a - b - c")),
        binary(Sub, binary(Sub, ident("a"), ident("b")), ident("c"))
    );
    assert_eq!(
        stripped(&parse_expr("a * b * c")),
        binary(Mul, binary(Mul, ident("a"), ident("b")), ident("c"))
    );
    assert_eq!(
        stripped(&parse_expr("a and b and c")),
        binary(And, binary(And, ident("a"), ident("b")), ident("c"))
    );
    assert_eq!(
        stripped(&parse_expr("a or b or c")),
        binary(Or, binary(Or, ident("a"), ident("b")), ident("c"))
    );
}

#[test]
fn parses_repeated_unary_operators() {
    assert_eq!(
        stripped(&parse_expr("--x")),
        unary(UnaryOp::Neg, unary(UnaryOp::Neg, ident("x")))
    );
    assert_eq!(
        stripped(&parse_expr("- -x")),
        unary(UnaryOp::Neg, unary(UnaryOp::Neg, ident("x")))
    );
    assert_eq!(
        stripped(&parse_expr("not not a")),
        unary(UnaryOp::Not, unary(UnaryOp::Not, ident("a")))
    );
    assert_eq!(
        stripped(&parse_expr("-(a + b)")),
        unary(UnaryOp::Neg, binary(Add, ident("a"), ident("b")))
    );
}

fn parse_err(src: &str) -> Diagnostic {
    match parse(src) {
        Ok(program) => panic!("expected parse error for `{src}`, got {program:?}"),
        Err(err) => err,
    }
}

fn line_col(src: &str, offset: usize) -> (u32, u32) {
    let mut line = 1u32;
    let mut col = 1u32;
    for (i, ch) in src.char_indices() {
        if i >= offset {
            break;
        }
        if ch == '\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
    }
    (line, col)
}

fn span_of(src: &str, start: usize, end: usize) -> Span {
    let (sl, sc) = line_col(src, start);
    let (el, ec) = line_col(src, end);
    Span::new(Position::new(start, sl, sc), Position::new(end, el, ec))
}

fn first_span(src: &str, needle: &str) -> Span {
    let start = src
        .find(needle)
        .unwrap_or_else(|| panic!("`{needle}` not found in `{src}`"));
    span_of(src, start, start + needle.len())
}

fn last_span(src: &str, needle: &str) -> Span {
    let start = src
        .rfind(needle)
        .unwrap_or_else(|| panic!("`{needle}` not found in `{src}`"));
    span_of(src, start, start + needle.len())
}

fn eof_span(src: &str) -> Span {
    let end = src.len();
    span_of(src, end, end)
}

#[test]
fn rejects_positional_call_arguments() {
    let src = "let y = foo(x)";
    let err = parse_err(src);
    assert_eq!(err.kind, DiagnosticKind::PositionalArgumentNotAllowed);
    assert_eq!(err.span, first_span(src, "x"));

    let src = "let y = distance(1)";
    let err = parse_err(src);
    assert_eq!(err.kind, DiagnosticKind::PositionalArgumentNotAllowed);
    assert_eq!(err.span, first_span(src, "1"));
}

#[test]
fn rejects_chained_comparisons() {
    for (src, needle) in [
        ("let y = a < b < c", "<"),
        ("let y = a == b == c", "=="),
        ("let y = x in a in b", "in"),
    ] {
        let err = parse_err(src);
        assert_eq!(
            err.kind,
            DiagnosticKind::ChainedComparisonNotAllowed,
            "for `{src}`"
        );
        assert_eq!(err.span, last_span(src, needle), "for `{src}`");
    }
}

#[test]
fn rejects_duplicate_for_clauses() {
    let src = "for p in teammates[]\norder by distance_to_me\norder by distance_to_me\ndo\nlet x = 1\nend for";
    let err = parse_err(src);
    assert_eq!(
        err.kind,
        DiagnosticKind::DuplicateForClause {
            clause: "order by".to_string()
        }
    );
    assert_eq!(err.span, last_span(src, "order"));

    let src = "for p in teammates[]\nwhere true\nwhere true\ndo\nlet x = 1\nend for";
    let err = parse_err(src);
    assert_eq!(
        err.kind,
        DiagnosticKind::DuplicateForClause {
            clause: "where".to_string()
        }
    );
    assert_eq!(err.span, last_span(src, "where"));
}

#[test]
fn rejects_invalid_sort_direction() {
    let src = "for p in teammates[]\norder by distance_to_me sideways\ndo\nlet x = 1\nend for";
    let err = parse_err(src);
    assert_eq!(
        err.kind,
        DiagnosticKind::ExpectedToken {
            expected: "`do`".to_string(),
            found: "identifier `sideways`".to_string()
        }
    );
    assert_eq!(err.span, first_span(src, "sideways"));
}

#[test]
fn rejects_mismatched_end_keywords() {
    for (src, found, expected) in [
        ("if a then\nlet x = 1\nend for", "for", "if"),
        ("if a then\nlet x = 1\nend block", "block", "if"),
        ("block b\nlet x = 1\nend if", "if", "block"),
        ("block b\nlet x = 1\nend for", "for", "block"),
        ("for p in teammates[]\ndo\nlet x = 1\nend if", "if", "for"),
        (
            "for p in teammates[]\ndo\nlet x = 1\nend block",
            "block",
            "for",
        ),
    ] {
        let err = parse_err(src);
        assert_eq!(
            err.kind,
            DiagnosticKind::MismatchedEndKeyword {
                expected: expected.to_string(),
                found: found.to_string()
            },
            "for `{src}`"
        );
        assert_eq!(err.span, first_span(src, found), "for `{src}`");
    }
}

#[test]
fn rejects_unclosed_constructs() {
    for (src, expected, found) in [
        ("if a then\nlet x = 1", "`end`", "end of input"),
        (
            "for p in teammates[]\ndo\nlet x = 1",
            "`end`",
            "end of input",
        ),
        ("block b\nlet x = 1", "`end`", "end of input"),
        ("let y = (1 + 2", "`)`", "end of input"),
        ("let y = teammates[1, 2", "`]`", "end of input"),
    ] {
        let err = parse_err(src);
        assert_eq!(
            err.kind,
            DiagnosticKind::ExpectedToken {
                expected: expected.to_string(),
                found: found.to_string()
            },
            "for `{src}`"
        );
        assert_eq!(err.span, eof_span(src), "for `{src}`");
    }
}

#[test]
fn rejects_nested_block_declarations() {
    let src = "if a then\nblock b\nend block\nend if";
    let err = parse_err(src);
    assert_eq!(err.kind, DiagnosticKind::BlockNotAllowedHere);
    assert_eq!(err.span, first_span(src, "block"));
}

#[test]
fn rejects_excessive_nesting_depth() {
    let prefix = "let y = ";
    let depth_limit = 64usize;

    let parens = format!("{prefix}{}1{}", "(".repeat(200), ")".repeat(200));
    let err = parse_err(&parens);
    assert_eq!(
        err.kind,
        DiagnosticKind::NestingTooDeep {
            max_depth: depth_limit
        }
    );
    assert_eq!(err.span.start.offset, prefix.len() + depth_limit + 1);
    assert_eq!(err.span.start.line, 1);
    assert_eq!(err.span.start.col, (prefix.len() + depth_limit + 2) as u32);

    let unaries = format!("{prefix}{}1", "-".repeat(200));
    let err = parse_err(&unaries);
    assert_eq!(
        err.kind,
        DiagnosticKind::NestingTooDeep {
            max_depth: depth_limit
        }
    );
    assert_eq!(err.span.start.offset, prefix.len() + depth_limit);
    assert_eq!(err.span.start.col, (prefix.len() + depth_limit + 1) as u32);

    let ifs = format!(
        "{}let x = 1\n{}",
        "if true then\n".repeat(200),
        "end if\n".repeat(200)
    );
    let err = parse_err(&ifs);
    assert_eq!(
        err.kind,
        DiagnosticKind::NestingTooDeep {
            max_depth: depth_limit
        }
    );
    assert_eq!(err.span.start.line, 65);
    assert_eq!(err.span.start.col, 1);

    let fors = format!(
        "{}let x = 1\n{}",
        "for p in teammates[]\ndo\n".repeat(200),
        "end for\n".repeat(200)
    );
    let err = parse_err(&fors);
    assert_eq!(
        err.kind,
        DiagnosticKind::NestingTooDeep {
            max_depth: depth_limit
        }
    );
    assert_eq!(err.span.start.line, 129);
    assert_eq!(err.span.start.col, 1);
}

#[test]
fn rejects_malformed_region_cells() {
    for (src, needle, raw) in [
        ("let y = region A", "A", "A"),
        ("let y = region 12", "12", "12"),
        ("let y = region A1_B", "A1_B", "A1_B"),
        ("let y = region AAAAAAAAAA1", "AAAAAAAAAA1", "AAAAAAAAAA1"),
    ] {
        let err = parse_err(src);
        assert_eq!(
            err.kind,
            DiagnosticKind::InvalidGridCell {
                raw: raw.to_string()
            },
            "for `{src}`"
        );
        assert_eq!(err.span, first_span(src, needle), "for `{src}`");
    }

    let src = "let y = region A1:";
    let err = parse_err(src);
    assert_eq!(
        err.kind,
        DiagnosticKind::InvalidGridCell {
            raw: "end of input".to_string()
        }
    );
    assert_eq!(err.span, eof_span(src));
}

#[test]
fn rejects_invalid_player_numbers() {
    for (src, needle, found) in [
        ("let y = teammate 1.5", "1.5", "number `1.5`"),
        ("let y = teammate -1", "-", "`-`"),
        ("let y = teammate x", "x", "identifier `x`"),
    ] {
        let err = parse_err(src);
        assert_eq!(
            err.kind,
            DiagnosticKind::ExpectedToken {
                expected: "integer literal".to_string(),
                found: found.to_string()
            },
            "for `{src}`"
        );
        assert_eq!(err.span, first_span(src, needle), "for `{src}`");
    }

    let src = "let y = teammate 99999999999999999999";
    let err = parse_err(src);
    assert_eq!(
        err.kind,
        DiagnosticKind::IntegerOverflow {
            raw: "99999999999999999999".to_string()
        }
    );
    assert_eq!(err.span, first_span(src, "99999999999999999999"));
}

#[test]
fn rejects_keywords_as_identifiers() {
    for (src, needle, found) in [
        ("let if = 1", "if", "`if`"),
        ("block for\nend block", "for", "`for`"),
    ] {
        let err = parse_err(src);
        assert_eq!(
            err.kind,
            DiagnosticKind::ExpectedToken {
                expected: "identifier".to_string(),
                found: found.to_string()
            },
            "for `{src}`"
        );
        assert_eq!(err.span, first_span(src, needle), "for `{src}`");
    }
}

#[test]
fn rejects_missing_delimiters() {
    for (src, needle, expected, found) in [
        ("let x 1", "1", "`=`", "integer `1`"),
        ("set x true", "true", "`=`", "`true`"),
        ("if a\nlet x = 1\nend if", "let", "`then`", "`let`"),
        (
            "for p in teammates[]\nlet x = 1\nend for",
            "let",
            "`do`",
            "`let`",
        ),
        (
            "decision chase_ball",
            "chase_ball",
            "`:`",
            "identifier `chase_ball`",
        ),
    ] {
        let err = parse_err(src);
        assert_eq!(
            err.kind,
            DiagnosticKind::ExpectedToken {
                expected: expected.to_string(),
                found: found.to_string()
            },
            "for `{src}`"
        );
        assert_eq!(err.span, first_span(src, needle), "for `{src}`");
    }
}

#[test]
fn rejects_expressions_as_statements() {
    for (src, needle, found) in [
        ("1", "1", "integer `1`"),
        ("a + b", "a", "identifier `a`"),
        ("true", "true", "`true`"),
        ("(1)", "(", "`(`"),
    ] {
        let err = parse_err(src);
        assert_eq!(
            err.kind,
            DiagnosticKind::UnexpectedToken {
                expected: "statement".to_string(),
                found: found.to_string()
            },
            "for `{src}`"
        );
        assert_eq!(err.span, first_span(src, needle), "for `{src}`");
    }
}

fn example_files() -> Vec<(String, String)> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../context/football-script/examples");
    let mut files = std::fs::read_dir(&dir)
        .expect("examples directory must exist")
        .map(|entry| entry.expect("readable entry").path())
        .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("dsl"))
        .map(|path| {
            let name = path
                .file_name()
                .expect("file name")
                .to_string_lossy()
                .to_string();
            let source = std::fs::read_to_string(&path).expect("readable example");
            (name, source)
        })
        .collect::<Vec<_>>();
    files.sort();
    files
}

#[test]
fn parses_all_example_programs() {
    let files = example_files();
    assert!(!files.is_empty(), "expected at least one example .dsl file");
    for (name, source) in files {
        match parse(&source) {
            Ok(_) => {}
            Err(err) => panic!("example `{name}` must parse: {err}"),
        }
    }
}

fn whole_span(src: &str) -> Span {
    span_of(src, 0, src.len())
}

fn span_after(src: &str, anchor: &str, needle: &str) -> Span {
    let anchor_end = src.find(anchor).expect("anchor") + anchor.len();
    let start = anchor_end + src[anchor_end..].find(needle).expect("needle after anchor");
    span_of(src, start, start + needle.len())
}

#[test]
fn parses_all_comparison_operators() {
    assert_eq!(
        stripped(&parse_expr("a == b")),
        binary(BinOp::Eq, ident("a"), ident("b"))
    );
    assert_eq!(
        stripped(&parse_expr("a != b")),
        binary(BinOp::NotEq, ident("a"), ident("b"))
    );
    assert_eq!(
        stripped(&parse_expr("a < b")),
        binary(BinOp::Lt, ident("a"), ident("b"))
    );
    assert_eq!(
        stripped(&parse_expr("a <= b")),
        binary(BinOp::Le, ident("a"), ident("b"))
    );
    assert_eq!(
        stripped(&parse_expr("a > b")),
        binary(BinOp::Gt, ident("a"), ident("b"))
    );
    assert_eq!(
        stripped(&parse_expr("a >= b")),
        binary(BinOp::Ge, ident("a"), ident("b"))
    );
    assert_eq!(
        stripped(&parse_expr("a in b")),
        binary(BinOp::In, ident("a"), ident("b"))
    );
}

#[test]
fn parses_add_vs_comparison_precedence() {
    assert_eq!(
        stripped(&parse_expr("a + b < c + d")),
        binary(
            BinOp::Lt,
            binary(BinOp::Add, ident("a"), ident("b")),
            binary(BinOp::Add, ident("c"), ident("d"))
        )
    );
}

#[test]
fn parses_mixed_left_associativity() {
    assert_eq!(
        stripped(&parse_expr("a - b + c")),
        binary(
            BinOp::Add,
            binary(BinOp::Sub, ident("a"), ident("b")),
            ident("c")
        )
    );
    assert_eq!(
        stripped(&parse_expr("a + b - c")),
        binary(
            BinOp::Sub,
            binary(BinOp::Add, ident("a"), ident("b")),
            ident("c")
        )
    );
}

#[test]
fn parses_unary_around_binary_operators() {
    assert_eq!(
        stripped(&parse_expr("a * -b")),
        binary(BinOp::Mul, ident("a"), unary(UnaryOp::Neg, ident("b")))
    );
    assert_eq!(
        stripped(&parse_expr("-a + b")),
        binary(BinOp::Add, unary(UnaryOp::Neg, ident("a")), ident("b"))
    );
}

#[test]
fn parses_not_with_or_and_in() {
    assert_eq!(
        stripped(&parse_expr("not a or b")),
        binary(BinOp::Or, unary(UnaryOp::Not, ident("a")), ident("b"))
    );
    assert_eq!(
        stripped(&parse_expr("not x in r")),
        unary(UnaryOp::Not, binary(BinOp::In, ident("x"), ident("r")))
    );
}

#[test]
fn parses_expression_spanning_all_precedence_levels() {
    assert_eq!(
        stripped(&parse_expr("a == b or c != d and not e + f * -g <= h")),
        binary(
            BinOp::Or,
            binary(BinOp::Eq, ident("a"), ident("b")),
            binary(
                BinOp::And,
                binary(BinOp::NotEq, ident("c"), ident("d")),
                unary(
                    UnaryOp::Not,
                    binary(
                        BinOp::Le,
                        binary(
                            BinOp::Add,
                            ident("e"),
                            binary(BinOp::Mul, ident("f"), unary(UnaryOp::Neg, ident("g")))
                        ),
                        ident("h")
                    )
                )
            )
        )
    );
}

#[test]
fn parses_parenthesized_comparisons_inside_comparison() {
    assert_eq!(
        stripped(&parse_expr("(a < b) == (c > d)")),
        binary(
            BinOp::Eq,
            binary(BinOp::Lt, ident("a"), ident("b")),
            binary(BinOp::Gt, ident("c"), ident("d"))
        )
    );
}

fn decision_arg(src: &str) -> Option<Expr> {
    let program = parse_program(src);
    match &program.items[0] {
        TopLevelItem::Stmt(stmt) => match stmt.as_ref() {
            Stmt::Decision(d) => d.arg.clone(),
            other => panic!("expected decision, got {other:?}"),
        },
        other => panic!("expected decision, got {other:?}"),
    }
}

#[test]
fn parses_decision_arg_boundaries() {
    for follower in [
        "set y = 1",
        "if a then\nend if",
        "for p in teammates[]\ndo\nend for",
        "use b",
        "decision: stop",
        "block b\nend block",
    ] {
        let src = format!("decision: chase_ball\n{follower}");
        assert!(decision_arg(&src).is_none(), "arg must be none for `{src}`");
    }

    let program = parse_program(r#"decision: chase_ball because "press""#);
    match &program.items[0] {
        TopLevelItem::Stmt(stmt) => match stmt.as_ref() {
            Stmt::Decision(d) => {
                assert!(d.arg.is_none());
                assert!(d.reason.is_some());
            }
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }

    for src in [
        "if a then\ndecision: chase_ball\nelse\nlet x = 1\nend if",
        "if a then\ndecision: chase_ball\nend if",
    ] {
        let program = parse_program(src);
        match &program.items[0] {
            TopLevelItem::Stmt(stmt) => match stmt.as_ref() {
                Stmt::If(i) => match &i.if_branch.body[0] {
                    Stmt::Decision(d) => assert!(d.arg.is_none(), "for `{src}`"),
                    other => panic!("{other:?}"),
                },
                other => panic!("{other:?}"),
            },
            other => panic!("{other:?}"),
        }
    }
}

#[test]
fn parses_decision_with_complex_arg_and_reason() {
    let src = r#"decision: run_to position_ahead(pos = ball_position, dist = 5) because "a" + "b""#;
    let program = parse_program(src);
    match &program.items[0] {
        TopLevelItem::Stmt(stmt) => match stmt.as_ref() {
            Stmt::Decision(d) => {
                assert_eq!(d.action.node, "run_to");
                let arg = d.arg.as_ref().expect("arg");
                match &arg.kind {
                    ExprKind::Call(call) => {
                        assert_eq!(call.name.node, "position_ahead");
                        assert_eq!(call.args.len(), 2);
                        assert_eq!(call.args[0].name.node, "pos");
                        assert_eq!(call.args[1].name.node, "dist");
                    }
                    other => panic!("expected call arg, got {other:?}"),
                }
                assert_eq!(
                    stripped(d.reason.as_ref().unwrap()),
                    binary(BinOp::Add, str_lit("a"), str_lit("b"))
                );
            }
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

#[test]
fn parses_empty_programs_and_bodies() {
    assert!(parse_program("").items.is_empty());
    assert!(parse_program("# only comment").items.is_empty());

    match parse_single_stmt("if a then\nend if") {
        Stmt::If(i) => {
            assert!(i.if_branch.body.is_empty());
            assert!(i.else_if_branches.is_empty());
            assert!(i.else_body.is_empty());
        }
        other => panic!("{other:?}"),
    }

    match parse_single_stmt("if a then\nelse\nend if") {
        Stmt::If(i) => {
            assert!(i.if_branch.body.is_empty());
            assert!(i.else_if_branches.is_empty());
            assert!(i.else_body.is_empty());
        }
        other => panic!("{other:?}"),
    }

    match parse_single_stmt("for p in teammates[]\ndo\nend for") {
        Stmt::For(f) => assert!(f.body.is_empty()),
        other => panic!("{other:?}"),
    }
}

#[test]
fn parses_deeply_nested_constructs() {
    let src = "block outer\nfor p in teammates[...]\ndo\nif a then\ndecision: chase_ball\nelse if b then\nlet x = 1\nelse\nfor q in opponents[]\ndo\ndecision: run_to q\nend for\nend if\nend for\nend block";
    let program = parse_program(src);
    assert_eq!(program.items.len(), 1);
    match &program.items[0] {
        TopLevelItem::Block(block) => {
            assert_eq!(block.name.node, "outer");
            assert_eq!(block.body.len(), 1);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn parses_nested_calls_and_opponent_lists() {
    let expr = parse_expr("f(a = g(b = 1 + 2), c = region a1:b2)");
    match &expr.kind {
        ExprKind::Call(call) => {
            assert_eq!(call.name.node, "f");
            assert_eq!(call.args.len(), 2);
            assert_eq!(call.args[0].name.node, "a");
            match &call.args[0].value.kind {
                ExprKind::Call(inner) => {
                    assert_eq!(inner.name.node, "g");
                    assert_eq!(inner.args.len(), 1);
                }
                other => panic!("{other:?}"),
            }
            assert_eq!(call.args[1].name.node, "c");
        }
        other => panic!("{other:?}"),
    }

    assert_eq!(
        player_list_lit(&parse_expr("opponents[]")),
        (PlayerSide::Opponent, PlayerList::Explicit(vec![]))
    );
    assert_eq!(
        player_list_lit(&parse_expr("opponents[...]")),
        (PlayerSide::Opponent, PlayerList::All)
    );
}

#[test]
fn positive_ast_nodes_carry_exact_spans() {
    let src = "let x = 1 + 2";
    match parse_single_stmt(src) {
        Stmt::Let { name, value, span } => {
            assert_eq!(span, whole_span(src));
            assert_eq!(name.span, first_span(src, "x"));
            assert_eq!(value.span, first_span(src, "1 + 2"));
        }
        other => panic!("{other:?}"),
    }

    let src = "set y = true";
    match parse_single_stmt(src) {
        Stmt::Set { name, value, span } => {
            assert_eq!(span, whole_span(src));
            assert_eq!(name.span, first_span(src, "y"));
            assert_eq!(value.span, first_span(src, "true"));
        }
        other => panic!("{other:?}"),
    }

    let src = "use my_block";
    match parse_single_stmt(src) {
        Stmt::Use { name, span } => {
            assert_eq!(span, whole_span(src));
            assert_eq!(name.span, first_span(src, "my_block"));
        }
        other => panic!("{other:?}"),
    }

    let src = r#"decision: run_to target because "go""#;
    match parse_single_stmt(src) {
        Stmt::Decision(d) => {
            assert_eq!(d.span, whole_span(src));
            assert_eq!(d.action.span, first_span(src, "run_to"));
            assert_eq!(d.arg.as_ref().unwrap().span, first_span(src, "target"));
            assert_eq!(d.reason.as_ref().unwrap().span, first_span(src, r#""go""#));
        }
        other => panic!("{other:?}"),
    }

    let src = "if a then\nlet x = 1\nend if";
    match parse_single_stmt(src) {
        Stmt::If(i) => {
            assert_eq!(i.span, whole_span(src));
            assert_eq!(i.if_branch.condition.span, first_span(src, "a"));
        }
        other => panic!("{other:?}"),
    }

    let src = "for p in teammates[]\norder by distance_to_me asc\ndo\nlet x = 1\nend for";
    match parse_single_stmt(src) {
        Stmt::For(f) => {
            assert_eq!(f.span, whole_span(src));
            assert_eq!(f.var.span, first_span(src, "p"));
            assert_eq!(f.source.span, first_span(src, "teammates[]"));
            let order = f.order_by.as_ref().unwrap();
            assert_eq!(order.span, first_span(src, "order by distance_to_me asc"));
            assert_eq!(order.key.span, first_span(src, "distance_to_me"));
        }
        other => panic!("{other:?}"),
    }

    let src = "block my_block\nlet x = 1\nend block";
    match &parse_program(src).items[0] {
        TopLevelItem::Block(b) => assert_eq!(b.span, whole_span(src)),
        other => panic!("{other:?}"),
    }

    let src = "let x = (a + b) * -c";
    match parse_single_stmt(src) {
        Stmt::Let { value, .. } => {
            assert_eq!(value.span, first_span(src, "(a + b) * -c"));
            match &value.kind {
                ExprKind::Binary { left, right, .. } => {
                    assert_eq!(left.span, first_span(src, "(a + b)"));
                    assert_eq!(right.span, first_span(src, "-c"));
                }
                other => panic!("{other:?}"),
            }
        }
        other => panic!("{other:?}"),
    }

    let src = "let x = f(a = 1, b = 2)";
    match parse_single_stmt(src) {
        Stmt::Let { value, .. } => match &value.kind {
            ExprKind::Call(call) => {
                assert_eq!(call.span, first_span(src, "f(a = 1, b = 2)"));
                assert_eq!(call.name.span, first_span(src, "f"));
                assert_eq!(call.args[0].span, first_span(src, "a = 1"));
                assert_eq!(call.args[0].name.span, first_span(src, "a"));
                assert_eq!(call.args[1].span, first_span(src, "b = 2"));
            }
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }

    let src = "let x = region a1:b2";
    match parse_single_stmt(src) {
        Stmt::Let { value, .. } => match &value.kind {
            ExprKind::Domain(DomainLit::Region { span, .. }) => {
                assert_eq!(*span, first_span(src, "region a1:b2"));
            }
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

#[test]
fn rejects_mixed_comparison_chains() {
    for (src, needle) in [
        ("let y = a < b == c", "=="),
        ("let y = a <= b > c", ">"),
        ("let y = a != b >= c", ">="),
        ("let y = x in r == true", "=="),
        ("let y = a == b in r", "in"),
    ] {
        let err = parse_err(src);
        assert_eq!(
            err.kind,
            DiagnosticKind::ChainedComparisonNotAllowed,
            "for `{src}`"
        );
        assert_eq!(err.span, last_span(src, needle), "for `{src}`");
    }
}

fn parens_expr(n: usize) -> String {
    format!("let x = {}1{}", "(".repeat(n), ")".repeat(n))
}

fn not_expr(n: usize) -> String {
    format!("let x = {}a", "not ".repeat(n))
}

fn unary_expr(n: usize) -> String {
    format!("let x = {}1", "-".repeat(n))
}

fn call_expr(n: usize) -> String {
    format!("let x = {}1{}", "f(a = ".repeat(n), ")".repeat(n))
}

#[test]
fn rejects_nesting_exactly_beyond_limit() {
    let limit = 64usize;
    let generators: [fn(usize) -> String; 4] = [parens_expr, not_expr, unary_expr, call_expr];
    for gen in generators {
        assert!(parse(&gen(limit)).is_ok(), "depth {limit} must parse");
        let err = match parse(&gen(limit + 1)) {
            Err(err) => err,
            Ok(program) => panic!("depth {} must fail, got {program:?}", limit + 1),
        };
        assert_eq!(
            err.kind,
            DiagnosticKind::NestingTooDeep { max_depth: limit }
        );
    }
}

fn mixed_expr(ifs: usize, parens: usize) -> String {
    let mut src = "if true then\n".repeat(ifs);
    src.push_str("let x = ");
    src.push_str(&"(".repeat(parens));
    src.push('1');
    src.push_str(&")".repeat(parens));
    src.push('\n');
    src.push_str(&"end if\n".repeat(ifs));
    src
}

#[test]
fn rejects_mixed_nesting_beyond_limit() {
    assert!(
        parse(&mixed_expr(49, 15)).is_ok(),
        "49 if + 15 parens = 64 must parse"
    );
    let err = match parse(&mixed_expr(50, 15)) {
        Err(err) => err,
        Ok(program) => panic!("50 if + 15 parens = 65 must fail, got {program:?}"),
    };
    assert_eq!(err.kind, DiagnosticKind::NestingTooDeep { max_depth: 64 });
}

#[test]
fn rejects_malformed_call_arguments() {
    let src = "let y = foo(a = 1,)";
    let err = parse_err(src);
    assert_eq!(
        err.kind,
        DiagnosticKind::ExpectedToken {
            expected: "named argument".to_string(),
            found: "`)`".to_string(),
        }
    );
    assert_eq!(err.span, first_span(src, ")"));

    for (src, needle) in [
        ("let y = foo(, a = 1)", ","),
        ("let y = foo(a = 1, x)", "x"),
        ("let y = foo(if = 1)", "if"),
    ] {
        let err = parse_err(src);
        assert_eq!(
            err.kind,
            DiagnosticKind::PositionalArgumentNotAllowed,
            "for `{src}`"
        );
        assert_eq!(err.span, first_span(src, needle), "for `{src}`");
    }

    let src = "let y = foo(a = 1 b = 2)";
    let err = parse_err(src);
    assert_eq!(
        err.kind,
        DiagnosticKind::ExpectedToken {
            expected: "`)`".to_string(),
            found: "identifier `b`".to_string(),
        }
    );
    assert_eq!(err.span, first_span(src, "b"));

    let src = "let y = foo(a = )";
    let err = parse_err(src);
    assert_eq!(
        err.kind,
        DiagnosticKind::UnexpectedToken {
            expected: "expression".to_string(),
            found: "`)`".to_string(),
        }
    );
    assert_eq!(err.span, first_span(src, ")"));
}

#[test]
fn rejects_malformed_player_lists() {
    for (src, needle, expected, found) in [
        ("let y = teammates[1,]", "]", "integer literal", "`]`"),
        ("let y = teammates[, 1]", ",", "integer literal", "`,`"),
        ("let y = teammates[1 2]", "2", "`]`", "integer `2`"),
        ("let y = teammates[..., 1]", ",", "`]`", "`,`"),
        (
            "let y = teammates[1, ...]",
            "...",
            "integer literal",
            "`...`",
        ),
        (
            "let y = teammates[1.5]",
            "1.5",
            "integer literal",
            "number `1.5`",
        ),
        ("let y = teammates[-1]", "-", "integer literal", "`-`"),
    ] {
        let err = parse_err(src);
        assert_eq!(
            err.kind,
            DiagnosticKind::ExpectedToken {
                expected: expected.to_string(),
                found: found.to_string(),
            },
            "for `{src}`"
        );
        assert_eq!(err.span, first_span(src, needle), "for `{src}`");
    }

    let src = "let y = teammates[99999999999999999999]";
    let err = parse_err(src);
    assert_eq!(
        err.kind,
        DiagnosticKind::IntegerOverflow {
            raw: "99999999999999999999".to_string()
        }
    );
    assert_eq!(err.span, first_span(src, "99999999999999999999"));

    let src = "let y = opponents";
    let err = parse_err(src);
    assert_eq!(
        err.kind,
        DiagnosticKind::ExpectedToken {
            expected: "`[`".to_string(),
            found: "end of input".to_string(),
        }
    );
    assert_eq!(err.span, eof_span(src));

    let src = "let y = opponent 1.5";
    let err = parse_err(src);
    assert_eq!(
        err.kind,
        DiagnosticKind::ExpectedToken {
            expected: "integer literal".to_string(),
            found: "number `1.5`".to_string(),
        }
    );
    assert_eq!(err.span, first_span(src, "1.5"));

    let src = "let y = opponent 99999999999999999999";
    let err = parse_err(src);
    assert_eq!(
        err.kind,
        DiagnosticKind::IntegerOverflow {
            raw: "99999999999999999999".to_string()
        }
    );
    assert_eq!(err.span, first_span(src, "99999999999999999999"));
}

#[test]
fn rejects_malformed_regions() {
    for (src, needle, raw) in [
        ("let y = region A1:B", "B", "B"),
        ("let y = region A1:12", "12", "12"),
        (
            "let y = region A99999999999999999999",
            "A99999999999999999999",
            "A99999999999999999999",
        ),
        ("let y = region if", "if", "`if`"),
    ] {
        let err = parse_err(src);
        assert_eq!(
            err.kind,
            DiagnosticKind::InvalidGridCell {
                raw: raw.to_string()
            },
            "for `{src}`"
        );
        assert_eq!(err.span, first_span(src, needle), "for `{src}`");
    }

    let src = "let y = region A1:B2:C3";
    let err = parse_err(src);
    assert_eq!(
        err.kind,
        DiagnosticKind::UnexpectedToken {
            expected: "statement".to_string(),
            found: "`:`".to_string(),
        }
    );
    assert_eq!(err.span, last_span(src, ":"));
}

#[test]
fn rejects_malformed_statement_structure() {
    for src in [
        "if a then\nelse\nelse\nend if",
        "if a then\nelse\nelse if b then\nend if",
    ] {
        let err = parse_err(src);
        assert_eq!(
            err.kind,
            DiagnosticKind::UnexpectedToken {
                expected: "statement".to_string(),
                found: "`else`".to_string(),
            },
            "for `{src}`"
        );
        assert_eq!(err.span, last_span(src, "else"), "for `{src}`");
    }

    let src = "if x then\nelse if a\nlet y = 1\nend if";
    let err = parse_err(src);
    assert_eq!(
        err.kind,
        DiagnosticKind::ExpectedToken {
            expected: "`then`".to_string(),
            found: "`let`".to_string(),
        }
    );
    assert_eq!(err.span, first_span(src, "let"));

    let src = "else";
    let err = parse_err(src);
    assert_eq!(
        err.kind,
        DiagnosticKind::UnexpectedToken {
            expected: "statement".to_string(),
            found: "`else`".to_string(),
        }
    );
    assert_eq!(err.span, first_span(src, "else"));

    let src = "end if";
    let err = parse_err(src);
    assert_eq!(
        err.kind,
        DiagnosticKind::UnexpectedToken {
            expected: "statement".to_string(),
            found: "`end`".to_string(),
        }
    );
    assert_eq!(err.span, first_span(src, "end"));
}

#[test]
fn rejects_nested_blocks_in_blocks_and_fors() {
    let cases = [
        ("block a\nblock b\nend block\nend block", "block a\n"),
        (
            "for p in teammates[]\ndo\nblock b\nend block\nend for",
            "do\n",
        ),
    ];
    for (src, anchor) in cases {
        let err = parse_err(src);
        assert_eq!(err.kind, DiagnosticKind::BlockNotAllowedHere, "for `{src}`");
        assert_eq!(err.span, span_after(src, anchor, "block"), "for `{src}`");
    }
}

#[test]
fn rejects_malformed_for_clauses() {
    for (src, needle, expected, found) in [
        (
            "for p in teammates[]\norder\ndo\nend for",
            "do",
            "`by`",
            "`do`",
        ),
        (
            "for p in teammates[]\norder by\ndo\nend for",
            "do",
            "identifier",
            "`do`",
        ),
        (
            "for p in teammates[]\norder by distance_to_me asc desc\ndo\nend for",
            "desc",
            "`do`",
            "`desc`",
        ),
    ] {
        let err = parse_err(src);
        assert_eq!(
            err.kind,
            DiagnosticKind::ExpectedToken {
                expected: expected.to_string(),
                found: found.to_string(),
            },
            "for `{src}`"
        );
        assert_eq!(err.span, first_span(src, needle), "for `{src}`");
    }

    let src = "for p in teammates[]\nwhere\ndo\nend for";
    let err = parse_err(src);
    assert_eq!(
        err.kind,
        DiagnosticKind::UnexpectedToken {
            expected: "expression".to_string(),
            found: "`do`".to_string(),
        }
    );
    assert_eq!(err.span, first_span(src, "do"));

    let src = "for p in teammates[]\nwhere true\norder by distance_to_me\nwhere true\ndo\nend for";
    let err = parse_err(src);
    assert_eq!(
        err.kind,
        DiagnosticKind::DuplicateForClause {
            clause: "where".to_string()
        }
    );
    assert_eq!(err.span, last_span(src, "where"));
}

#[test]
fn rejects_truncated_statements_at_eof() {
    for src in ["let x =", "set x =", "decision: stop because"] {
        let err = parse_err(src);
        assert_eq!(
            err.kind,
            DiagnosticKind::UnexpectedToken {
                expected: "expression".to_string(),
                found: "end of input".to_string(),
            },
            "for `{src}`"
        );
        assert_eq!(err.span, eof_span(src), "for `{src}`");
    }

    for src in ["use", "decision:"] {
        let err = parse_err(src);
        assert_eq!(
            err.kind,
            DiagnosticKind::ExpectedToken {
                expected: "identifier".to_string(),
                found: "end of input".to_string(),
            },
            "for `{src}`"
        );
        assert_eq!(err.span, eof_span(src), "for `{src}`");
    }
}

#[test]
fn rejects_keywords_in_identifier_positions() {
    for (src, needle) in [
        ("set if = 1", "if"),
        ("for if in teammates[]\ndo\nend for", "if"),
        ("use if", "if"),
        ("decision: if", "if"),
        ("for p in teammates[]\norder by if\ndo\nend for", "if"),
    ] {
        let err = parse_err(src);
        assert_eq!(
            err.kind,
            DiagnosticKind::ExpectedToken {
                expected: "identifier".to_string(),
                found: "`if`".to_string(),
            },
            "for `{src}`"
        );
        assert_eq!(err.span, first_span(src, needle), "for `{src}`");
    }
}
