use crate::diagnostics::{DiagnosticKind, Position, Span};
use crate::lexer::{tokenize, Token, TokenKind};
use crate::types::is_keyword;

fn kinds(src: &str) -> Vec<TokenKind> {
    tokenize(src)
        .expect("tokenize must succeed")
        .into_iter()
        .map(|token| token.kind)
        .collect()
}

fn diagnostic(src: &str) -> crate::diagnostics::Diagnostic {
    match tokenize(src) {
        Ok(tokens) => panic!("expected lexical error, got tokens: {tokens:?}"),
        Err(err) => err,
    }
}

fn span((offset, line, col): (usize, u32, u32), (off2, line2, col2): (usize, u32, u32)) -> Span {
    Span::new(
        Position::new(offset, line, col),
        Position::new(off2, line2, col2),
    )
}

const KEYWORD_CASES: [(&str, TokenKind); 26] = [
    ("let", TokenKind::Let),
    ("set", TokenKind::Set),
    ("if", TokenKind::If),
    ("then", TokenKind::Then),
    ("else", TokenKind::Else),
    ("end", TokenKind::End),
    ("for", TokenKind::For),
    ("in", TokenKind::In),
    ("order", TokenKind::Order),
    ("by", TokenKind::By),
    ("asc", TokenKind::Asc),
    ("desc", TokenKind::Desc),
    ("where", TokenKind::Where),
    ("do", TokenKind::Do),
    ("decision", TokenKind::Decision),
    ("because", TokenKind::Because),
    ("and", TokenKind::And),
    ("or", TokenKind::Or),
    ("not", TokenKind::Not),
    ("true", TokenKind::True),
    ("false", TokenKind::False),
    ("teammate", TokenKind::Teammate),
    ("opponent", TokenKind::Opponent),
    ("teammates", TokenKind::Teammates),
    ("opponents", TokenKind::Opponents),
    ("region", TokenKind::Region),
];

#[test]
fn tokenizes_every_reserved_keyword() {
    for (keyword, expected) in KEYWORD_CASES {
        assert!(is_keyword(keyword), "`{keyword}` must be reserved");
        assert_eq!(
            kinds(keyword),
            vec![expected, TokenKind::Eof],
            "for `{keyword}`"
        );
    }
}

#[test]
fn exported_keywords_are_sorted_unique_and_match_every_keyword_token() {
    let exported = crate::lexer::KEYWORDS;
    assert_eq!(exported.len(), 26);
    assert!(
        exported.windows(2).all(|pair| pair[0] < pair[1]),
        "KEYWORDS must be sorted and duplicate-free: {exported:?}"
    );

    let mut expected: Vec<&str> = KEYWORD_CASES.iter().map(|(keyword, _)| *keyword).collect();
    expected.sort_unstable();
    assert_eq!(exported, expected.as_slice());

    for (keyword, kind) in KEYWORD_CASES {
        assert_eq!(kind.keyword_name(), Some(keyword));
        assert!(
            exported.contains(&keyword),
            "KEYWORDS is missing `{keyword}`"
        );
        let tokens = tokenize(keyword).expect("keyword must lex");
        assert_eq!(tokens.len(), 2, "for `{keyword}`");
        assert_eq!(tokens[0].kind, kind, "for `{keyword}`");
        assert_eq!(
            tokens[0].kind.keyword_name(),
            Some(keyword),
            "for `{keyword}`"
        );
    }
}

#[test]
fn tokenizes_removed_keywords_as_ordinary_identifiers() {
    for name in ["block", "use"] {
        assert!(!is_keyword(name), "`{name}` must not be reserved");
        assert_eq!(
            kinds(name),
            vec![TokenKind::Ident(name.to_string()), TokenKind::Eof],
            "for `{name}`"
        );
    }
}

#[test]
fn tokenizes_identifiers() {
    for name in ["a", "_", "A1_b9", "my_position", "Teammate", "foo1", "x9"] {
        assert_eq!(
            kinds(name),
            vec![TokenKind::Ident(name.to_string()), TokenKind::Eof],
            "for `{name}`"
        );
    }
}

#[test]
fn tokenizes_integer_literals() {
    for (src, value) in [("0", "0"), ("07", "07"), ("42", "42"), ("123456", "123456")] {
        assert_eq!(
            kinds(src),
            vec![TokenKind::IntLit(value.to_string()), TokenKind::Eof],
            "for `{src}`"
        );
    }
}

#[test]
fn tokenizes_decimal_literals() {
    for (src, value) in [
        ("10.5", "10.5"),
        ("0.25", "0.25"),
        (".5", ".5"),
        ("10.", "10."),
        ("3.14", "3.14"),
    ] {
        assert_eq!(
            kinds(src),
            vec![TokenKind::FloatLit(value.to_string()), TokenKind::Eof],
            "for `{src}`"
        );
    }
}

#[test]
fn tokenizes_unescaped_strings() {
    for (src, value) in [
        (r#""""#, ""),
        (r#""hello""#, "hello"),
        (r#""with spaces""#, "with spaces"),
        (r#""back\slash""#, "back\\slash"),
        (r#""utf-8 привет""#, "utf-8 привет"),
    ] {
        assert_eq!(
            kinds(src),
            vec![TokenKind::StringLit(value.to_string()), TokenKind::Eof],
            "for `{src}`"
        );
    }
}

#[test]
fn skips_comments() {
    assert_eq!(
        kinds("# full line comment\nx"),
        vec![TokenKind::Ident("x".into()), TokenKind::Eof]
    );
    assert_eq!(
        kinds("x # inline\ny"),
        vec![
            TokenKind::Ident("x".into()),
            TokenKind::Ident("y".into()),
            TokenKind::Eof
        ]
    );
    assert_eq!(
        kinds("# comment without trailing newline"),
        vec![TokenKind::Eof]
    );
    assert_eq!(
        kinds("x#no space before comment"),
        vec![TokenKind::Ident("x".into()), TokenKind::Eof]
    );
}

#[test]
fn tracks_one_based_line_and_col_across_newline_styles() {
    let tokens = tokenize("let\nx = 1\r\ny").unwrap();
    let expected = vec![
        Token {
            kind: TokenKind::Let,
            span: span((0, 1, 1), (3, 1, 4)),
        },
        Token {
            kind: TokenKind::Ident("x".into()),
            span: span((4, 2, 1), (5, 2, 2)),
        },
        Token {
            kind: TokenKind::Assign,
            span: span((6, 2, 3), (7, 2, 4)),
        },
        Token {
            kind: TokenKind::IntLit("1".into()),
            span: span((8, 2, 5), (9, 2, 6)),
        },
        Token {
            kind: TokenKind::Ident("y".into()),
            span: span((11, 3, 1), (12, 3, 2)),
        },
        Token {
            kind: TokenKind::Eof,
            span: span((12, 3, 2), (12, 3, 2)),
        },
    ];
    assert_eq!(tokens, expected);
}

#[test]
fn counts_a_tab_as_a_single_column() {
    let tokens = tokenize("a\tb").unwrap();
    assert_eq!(tokens[0].span, span((0, 1, 1), (1, 1, 2)), "identifier `a`");
    assert_eq!(tokens[1].span, span((2, 1, 3), (3, 1, 4)), "identifier `b`");
}

#[test]
fn tokenizes_operators_and_punctuation() {
    let cases = [
        ("+", TokenKind::Plus),
        ("-", TokenKind::Minus),
        ("*", TokenKind::Star),
        ("=", TokenKind::Assign),
        ("==", TokenKind::Eq),
        ("!=", TokenKind::NotEq),
        ("<", TokenKind::Lt),
        ("<=", TokenKind::Le),
        (">", TokenKind::Gt),
        (">=", TokenKind::Ge),
        (":", TokenKind::Colon),
        (",", TokenKind::Comma),
        ("(", TokenKind::LParen),
        (")", TokenKind::RParen),
        ("[", TokenKind::LBracket),
        ("]", TokenKind::RBracket),
        ("...", TokenKind::Ellipsis),
    ];
    for (src, kind) in cases {
        assert_eq!(kinds(src), vec![kind, TokenKind::Eof], "for `{src}`");
    }
}

#[test]
fn rejects_scientific_notation() {
    let cases = [
        ("1e5", (0, 1, 1), (3, 1, 4)),
        ("1E-3", (0, 1, 1), (4, 1, 5)),
        ("2.5e1", (0, 1, 1), (5, 1, 6)),
    ];
    for (src, start, end) in cases {
        let err = diagnostic(src);
        assert_eq!(
            err.kind,
            DiagnosticKind::ScientificNotationNotSupported,
            "for `{src}`"
        );
        assert_eq!(err.span, span(start, end), "for `{src}`");
    }
}

#[test]
fn rejects_division() {
    let err = diagnostic("/");
    assert_eq!(err.kind, DiagnosticKind::DivisionNotSupported);
    assert_eq!(err.span, span((0, 1, 1), (1, 1, 2)));
}

#[test]
fn rejects_unterminated_string() {
    let err = diagnostic(r#""abc"#);
    assert_eq!(err.kind, DiagnosticKind::UnterminatedString);
    assert_eq!(err.span, span((0, 1, 1), (4, 1, 5)));
}

#[test]
fn rejects_newline_inside_string() {
    let err = diagnostic("\"ab\ncd\"");
    assert_eq!(err.kind, DiagnosticKind::NewlineInString);
    assert_eq!(err.span, span((0, 1, 1), (3, 1, 4)));
}

#[test]
fn rejects_stray_punctuation() {
    let cases = [
        (
            "!",
            DiagnosticKind::UnexpectedCharacter { ch: '!' },
            span((0, 1, 1), (1, 1, 2)),
        ),
        (
            ".",
            DiagnosticKind::UnexpectedCharacter { ch: '.' },
            span((0, 1, 1), (1, 1, 2)),
        ),
        (
            "..",
            DiagnosticKind::InvalidToken {
                found: "..".to_string(),
            },
            span((0, 1, 1), (2, 1, 3)),
        ),
        (
            "@",
            DiagnosticKind::UnexpectedCharacter { ch: '@' },
            span((0, 1, 1), (1, 1, 2)),
        ),
        (
            ";",
            DiagnosticKind::UnexpectedCharacter { ch: ';' },
            span((0, 1, 1), (1, 1, 2)),
        ),
    ];
    for (src, kind, sp) in cases {
        let err = diagnostic(src);
        assert_eq!(err.kind, kind, "for `{src}`");
        assert_eq!(err.span, sp, "for `{src}`");
    }
}

#[test]
fn fails_fast_on_first_error() {
    let err = diagnostic("1e5 @ 2e3");
    assert_eq!(err.kind, DiagnosticKind::ScientificNotationNotSupported);
}

#[test]
fn backslash_does_not_escape_closing_quote() {
    // Source: "trailing\" -> content is `trailing\` because `\` is an ordinary char.
    assert_eq!(
        kinds("\"trailing\\\""),
        vec![
            TokenKind::StringLit("trailing\\".to_string()),
            TokenKind::Eof
        ]
    );
}

#[test]
fn hash_inside_string_is_not_a_comment() {
    assert_eq!(
        kinds(r#""a # b""#),
        vec![TokenKind::StringLit("a # b".to_string()), TokenKind::Eof]
    );
}

#[test]
fn rejects_cr_and_crlf_inside_strings() {
    for src in ["\"a\rb\"", "\"a\r\nb\""] {
        let err = diagnostic(src);
        assert_eq!(err.kind, DiagnosticKind::NewlineInString, "for `{src:?}`");
    }
}

#[test]
fn tracks_bytes_for_offsets_and_chars_for_columns() {
    // "привет" is 6 chars / 12 bytes; the following token starts at byte 15, col 10.
    let tokens = tokenize("\"привет\" x").unwrap();
    assert_eq!(tokens[1].kind, TokenKind::Ident("x".into()));
    assert_eq!(tokens[1].span.start.offset, 15);
    assert_eq!(tokens[1].span.start.line, 1);
    assert_eq!(tokens[1].span.start.col, 10);

    let err = diagnostic("\"привет\" @");
    assert_eq!(err.kind, DiagnosticKind::UnexpectedCharacter { ch: '@' });
    assert_eq!(err.span.start.offset, 15);
    assert_eq!(err.span.start.line, 1);
    assert_eq!(err.span.start.col, 10);
}

#[test]
fn tokenizes_number_edge_forms() {
    for (src, kind) in [
        ("0.", TokenKind::FloatLit("0.".into())),
        (".0", TokenKind::FloatLit(".0".into())),
        ("000", TokenKind::IntLit("000".into())),
    ] {
        assert_eq!(kinds(src), vec![kind, TokenKind::Eof], "for `{src}`");
    }
}

#[test]
fn rejects_scientific_notation_edge_forms() {
    for src in [".5e2", "10.e2", "1e+5", "1e"] {
        let err = diagnostic(src);
        assert_eq!(
            err.kind,
            DiagnosticKind::ScientificNotationNotSupported,
            "for `{src}`"
        );
    }
}

#[test]
fn tokenizes_number_followed_by_dots() {
    assert_eq!(
        kinds("1..."),
        vec![
            TokenKind::IntLit("1".into()),
            TokenKind::Ellipsis,
            TokenKind::Eof
        ]
    );
    let err = diagnostic("1..2");
    assert_eq!(
        err.kind,
        DiagnosticKind::InvalidToken {
            found: "..".to_string()
        }
    );
    assert_eq!(err.span, span((1, 1, 2), (3, 1, 4)));
}

#[test]
fn tokenizes_compact_sequences() {
    assert_eq!(
        kinds("a+b-c*d"),
        vec![
            TokenKind::Ident("a".into()),
            TokenKind::Plus,
            TokenKind::Ident("b".into()),
            TokenKind::Minus,
            TokenKind::Ident("c".into()),
            TokenKind::Star,
            TokenKind::Ident("d".into()),
            TokenKind::Eof,
        ]
    );
    assert_eq!(
        kinds("a==b!=c<=d>=e<f>g"),
        vec![
            TokenKind::Ident("a".into()),
            TokenKind::Eq,
            TokenKind::Ident("b".into()),
            TokenKind::NotEq,
            TokenKind::Ident("c".into()),
            TokenKind::Le,
            TokenKind::Ident("d".into()),
            TokenKind::Ge,
            TokenKind::Ident("e".into()),
            TokenKind::Lt,
            TokenKind::Ident("f".into()),
            TokenKind::Gt,
            TokenKind::Ident("g".into()),
            TokenKind::Eof,
        ]
    );
    assert_eq!(
        kinds("teammates[1,2]"),
        vec![
            TokenKind::Teammates,
            TokenKind::LBracket,
            TokenKind::IntLit("1".into()),
            TokenKind::Comma,
            TokenKind::IntLit("2".into()),
            TokenKind::RBracket,
            TokenKind::Eof,
        ]
    );
    assert_eq!(
        kinds("teammates[...]"),
        vec![
            TokenKind::Teammates,
            TokenKind::LBracket,
            TokenKind::Ellipsis,
            TokenKind::RBracket,
            TokenKind::Eof,
        ]
    );
    assert_eq!(
        kinds("region A1:B2"),
        vec![
            TokenKind::Region,
            TokenKind::Ident("A1".into()),
            TokenKind::Colon,
            TokenKind::Ident("B2".into()),
            TokenKind::Eof,
        ]
    );
    assert_eq!(
        kinds("decision:stop"),
        vec![
            TokenKind::Decision,
            TokenKind::Colon,
            TokenKind::Ident("stop".into()),
            TokenKind::Eof,
        ]
    );
    assert_eq!(
        kinds("foo(a=1,b=2)"),
        vec![
            TokenKind::Ident("foo".into()),
            TokenKind::LParen,
            TokenKind::Ident("a".into()),
            TokenKind::Assign,
            TokenKind::IntLit("1".into()),
            TokenKind::Comma,
            TokenKind::Ident("b".into()),
            TokenKind::Assign,
            TokenKind::IntLit("2".into()),
            TokenKind::RParen,
            TokenKind::Eof,
        ]
    );
}

#[test]
fn keywords_are_case_sensitive() {
    for name in ["If", "LET", "True", "FALSE", "AND", "Region"] {
        assert_eq!(
            kinds(name),
            vec![TokenKind::Ident(name.to_string()), TokenKind::Eof],
            "for `{name}`"
        );
    }
}

#[test]
fn skips_crlf_comments_and_empty_comment_at_eof() {
    assert_eq!(
        kinds("# comment\r\nx"),
        vec![TokenKind::Ident("x".into()), TokenKind::Eof]
    );
    assert_eq!(kinds("#"), vec![TokenKind::Eof]);
}
