use serde::Serialize;
use std::fmt;
use std::str::FromStr;

/// FootballScript value type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Type {
    Player,
    PlayerList,
    Area,
    Position,
    Number,
    Boolean,
    String,
}

impl Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Type::Player => "player",
            Type::PlayerList => "player_list",
            Type::Area => "area",
            Type::Position => "position",
            Type::Number => "number",
            Type::Boolean => "boolean",
            Type::String => "string",
        }
    }
}

impl FromStr for Type {
    type Err = UnknownType;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "player" => Ok(Type::Player),
            "player_list" => Ok(Type::PlayerList),
            "area" => Ok(Type::Area),
            "position" => Ok(Type::Position),
            "number" => Ok(Type::Number),
            "boolean" => Ok(Type::Boolean),
            "string" => Ok(Type::String),
            _ => Err(UnknownType {
                name: s.to_string(),
            }),
        }
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A type name that is not part of the FootballScript type system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownType {
    pub name: String,
}

impl fmt::Display for UnknownType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown FootballScript type `{}`", self.name)
    }
}

impl std::error::Error for UnknownType {}

const RESERVED_KEYWORDS: [&str; 28] = [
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
    "block",
    "use",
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

/// Returns `true` when `name` is a reserved FootballScript keyword.
pub fn is_keyword(name: &str) -> bool {
    RESERVED_KEYWORDS.contains(&name)
}

/// Returns `true` when `name` matches `[A-Za-z_][A-Za-z0-9_]*`.
pub fn is_valid_ident(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(first) if first.is_ascii_alphabetic() || first == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}
