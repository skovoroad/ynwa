use crate::types::{is_keyword, is_valid_ident, Type, UnknownType};
use std::str::FromStr;

const RESERVED_KEYWORDS: [&str; 26] = [
    "let",
    "set",
    "if",
    "then",
    "else",
    "end",
    "for",
    "in",
    "order",
    "by",
    "asc",
    "desc",
    "where",
    "do",
    "decision",
    "because",
    "and",
    "or",
    "not",
    "true",
    "false",
    "teammate",
    "opponent",
    "teammates",
    "opponents",
    "region",
];

#[test]
fn parses_every_type_name() {
    let cases = [
        ("player", Type::Player),
        ("player_list", Type::PlayerList),
        ("area", Type::Area),
        ("position", Type::Position),
        ("number", Type::Number),
        ("boolean", Type::Boolean),
        ("string", Type::String),
    ];

    for (name, expected) in cases {
        assert_eq!(Type::from_str(name), Ok(expected), "parsing `{name}`");
        assert_eq!(expected.as_str(), name, "rendering {expected:?}");
    }
}

#[test]
fn rejects_unknown_type_names() {
    for name in [
        "",
        "Player",
        "PLAYER",
        "player_list ",
        "players",
        "playerlist",
        "bool",
        "int",
        "area ",
        "тест",
    ] {
        assert_eq!(
            Type::from_str(name),
            Err(UnknownType {
                name: name.to_string()
            }),
            "parsing `{name}`"
        );
    }
}

#[test]
fn serializes_types_in_snake_case() {
    let cases = [
        (Type::Player, "\"player\""),
        (Type::PlayerList, "\"player_list\""),
        (Type::Area, "\"area\""),
        (Type::Position, "\"position\""),
        (Type::Number, "\"number\""),
        (Type::Boolean, "\"boolean\""),
        (Type::String, "\"string\""),
    ];

    for (ty, expected) in cases {
        assert_eq!(serde_json::to_string(&ty).unwrap(), expected);
    }
}

#[test]
fn recognizes_all_reserved_keywords() {
    for keyword in RESERVED_KEYWORDS {
        assert!(is_keyword(keyword), "`{keyword}` must be reserved");
    }
}

#[test]
fn non_keywords_are_not_reserved() {
    for name in [
        "distance",
        "my_position",
        "run_to",
        "let_",
        "_set",
        "if_",
        "Player",
        "REGION",
        "teammate_",
        "block",
        "use",
        "",
    ] {
        assert!(!is_keyword(name), "`{name}` must not be reserved");
    }
}

#[test]
fn validates_identifiers() {
    let cases = [
        ("a", true),
        ("_", true),
        ("A1_b9", true),
        ("my_position", true),
        ("Teammate", true),
        ("", false),
        ("1a", false),
        ("a1b", true),
        ("a-b", false),
        ("a b", false),
        ("a.b", false),
        ("a\n", false),
        ("тест", false),
        (" a", false),
    ];

    for (name, expected) in cases {
        assert_eq!(is_valid_ident(name), expected, "validating `{name}`");
    }
}
