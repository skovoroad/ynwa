mod dto;

use crate::types::{is_keyword, is_valid_ident, Type};
use dto::{ActionDto, FunctionDto, GlobalDto, OrderByKeyDto, StdlibRegistryDto};
use serde::Serialize;
use std::collections::{BTreeMap, HashSet};
use std::fmt;
use std::str::FromStr;

/// Validated standard-library symbol registry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StdlibRegistry {
    globals: BTreeMap<String, GlobalSymbol>,
    functions: BTreeMap<String, FunctionSymbol>,
    actions: BTreeMap<String, ActionSymbol>,
    order_by_keys: BTreeMap<String, OrderByKey>,
}

/// Built-in global variable, lowered to a zero-argument Lua function call.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GlobalSymbol {
    #[serde(rename = "type")]
    pub ty: Type,
    pub lua_fn: String,
}

/// Built-in function parameter with the set of accepted argument types.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ParamSpec {
    pub name: String,
    pub types: Vec<Type>,
}

/// Built-in function, lowered to a Lua function with positional parameters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FunctionSymbol {
    pub params: Vec<ParamSpec>,
    #[serde(rename = "returns")]
    pub return_type: Type,
    pub lua_fn: String,
}

/// Accepted argument of a `decision:` action.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionArg {
    None,
    One(Vec<Type>),
}

/// Built-in `decision:` action.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ActionSymbol {
    pub arg: ActionArg,
    pub lua_fn: String,
}

/// Built-in `order by` key with its ascending and descending Lua iterators.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OrderByKey {
    pub lua_iterator_asc: String,
    pub lua_iterator_desc: String,
}

/// Reasons a standard-library registry source can be rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistryError {
    Parse(String),
    UnknownType { symbol: String, type_name: String },
    InvalidIdentifier { name: String },
    ReservedKeyword { name: String },
    DuplicateSymbol { name: String },
    DuplicateParameter { function: String, param: String },
    EmptyTypeList { symbol: String },
    DuplicateType { symbol: String, type_name: String },
    InvalidLuaTarget { symbol: String, target: String },
}

impl fmt::Display for RegistryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RegistryError::Parse(message) => write!(f, "invalid registry TOML: {message}"),
            RegistryError::UnknownType { symbol, type_name } => {
                write!(f, "`{symbol}` uses unknown type `{type_name}`")
            }
            RegistryError::InvalidIdentifier { name } => {
                write!(f, "`{name}` is not a valid identifier")
            }
            RegistryError::ReservedKeyword { name } => {
                write!(f, "`{name}` is a reserved FootballScript keyword")
            }
            RegistryError::DuplicateSymbol { name } => {
                write!(f, "symbol `{name}` is declared more than once")
            }
            RegistryError::DuplicateParameter { function, param } => {
                write!(
                    f,
                    "function `{function}` declares parameter `{param}` more than once"
                )
            }
            RegistryError::EmptyTypeList { symbol } => {
                write!(f, "`{symbol}` has an empty type list")
            }
            RegistryError::DuplicateType { symbol, type_name } => {
                write!(f, "`{symbol}` lists type `{type_name}` more than once")
            }
            RegistryError::InvalidLuaTarget { symbol, target } => {
                write!(f, "`{symbol}` has invalid Lua target `{target}`")
            }
        }
    }
}

impl std::error::Error for RegistryError {}

impl StdlibRegistry {
    /// Parses and validates a registry source, rejecting the first inconsistency found.
    pub fn from_toml(src: &str) -> Result<Self, RegistryError> {
        let dto: StdlibRegistryDto =
            toml::from_str(src).map_err(|err| RegistryError::Parse(err.to_string()))?;
        let mut names = SymbolNames::default();

        let mut globals = BTreeMap::new();
        for global in dto.globals {
            let (name, symbol) = convert_global(global, &mut names)?;
            globals.insert(name, symbol);
        }

        let mut functions = BTreeMap::new();
        for function in dto.functions {
            let (name, symbol) = convert_function(function, &mut names)?;
            functions.insert(name, symbol);
        }

        let mut actions = BTreeMap::new();
        for action in dto.actions {
            let (name, symbol) = convert_action(action, &mut names)?;
            actions.insert(name, symbol);
        }

        let mut order_by_keys = BTreeMap::new();
        for order_by_key in dto.order_by_keys {
            let (name, symbol) = convert_order_by_key(order_by_key, &mut names)?;
            order_by_keys.insert(name, symbol);
        }

        Ok(Self {
            globals,
            functions,
            actions,
            order_by_keys,
        })
    }

    /// Registry embedded from `ynwa-scripts/stdlib.toml`.
    pub fn builtin() -> Self {
        Self::from_toml(include_str!("../../../ynwa-scripts/stdlib.toml"))
            .expect("built-in stdlib registry must be valid")
    }

    pub fn global(&self, name: &str) -> Option<&GlobalSymbol> {
        self.globals.get(name)
    }

    pub fn function(&self, name: &str) -> Option<&FunctionSymbol> {
        self.functions.get(name)
    }

    pub fn action(&self, name: &str) -> Option<&ActionSymbol> {
        self.actions.get(name)
    }

    pub fn order_by_key(&self, name: &str) -> Option<&OrderByKey> {
        self.order_by_keys.get(name)
    }

    pub fn contains_name(&self, name: &str) -> bool {
        self.globals.contains_key(name)
            || self.functions.contains_key(name)
            || self.actions.contains_key(name)
            || self.order_by_keys.contains_key(name)
    }

    pub fn globals(&self) -> impl Iterator<Item = (&str, &GlobalSymbol)> {
        self.globals
            .iter()
            .map(|(name, symbol)| (name.as_str(), symbol))
    }

    pub fn functions(&self) -> impl Iterator<Item = (&str, &FunctionSymbol)> {
        self.functions
            .iter()
            .map(|(name, symbol)| (name.as_str(), symbol))
    }

    pub fn actions(&self) -> impl Iterator<Item = (&str, &ActionSymbol)> {
        self.actions
            .iter()
            .map(|(name, symbol)| (name.as_str(), symbol))
    }

    pub fn order_by_keys(&self) -> impl Iterator<Item = (&str, &OrderByKey)> {
        self.order_by_keys
            .iter()
            .map(|(name, symbol)| (name.as_str(), symbol))
    }
}

/// Symbol names claimed so far, enforcing validity and cross-section uniqueness.
#[derive(Default)]
struct SymbolNames {
    seen: HashSet<String>,
}

impl SymbolNames {
    fn claim(&mut self, name: &str) -> Result<String, RegistryError> {
        if !is_valid_ident(name) {
            return Err(RegistryError::InvalidIdentifier {
                name: name.to_string(),
            });
        }
        if is_keyword(name) {
            return Err(RegistryError::ReservedKeyword {
                name: name.to_string(),
            });
        }
        if !self.seen.insert(name.to_string()) {
            return Err(RegistryError::DuplicateSymbol {
                name: name.to_string(),
            });
        }
        Ok(name.to_string())
    }
}

fn convert_global(
    dto: GlobalDto,
    names: &mut SymbolNames,
) -> Result<(String, GlobalSymbol), RegistryError> {
    let name = names.claim(&dto.name)?;
    let ty = parse_type(&name, &dto.ty)?;
    let lua_fn = parse_lua_target(&name, &dto.lua_fn)?;
    Ok((name, GlobalSymbol { ty, lua_fn }))
}

fn convert_function(
    dto: FunctionDto,
    names: &mut SymbolNames,
) -> Result<(String, FunctionSymbol), RegistryError> {
    let name = names.claim(&dto.name)?;
    let return_type = parse_type(&name, &dto.returns)?;
    let lua_fn = parse_lua_target(&name, &dto.lua_fn)?;

    let mut param_names = HashSet::new();
    let mut params = Vec::with_capacity(dto.params.len());
    for param in dto.params {
        if !is_valid_ident(&param.name) {
            return Err(RegistryError::InvalidIdentifier { name: param.name });
        }
        if is_keyword(&param.name) {
            return Err(RegistryError::ReservedKeyword { name: param.name });
        }
        if !param_names.insert(param.name.clone()) {
            return Err(RegistryError::DuplicateParameter {
                function: name.clone(),
                param: param.name,
            });
        }
        let types = parse_types(&format!("{name}.{}", param.name), &param.types)?;
        params.push(ParamSpec {
            name: param.name,
            types,
        });
    }

    Ok((
        name,
        FunctionSymbol {
            params,
            return_type,
            lua_fn,
        },
    ))
}

fn convert_action(
    dto: ActionDto,
    names: &mut SymbolNames,
) -> Result<(String, ActionSymbol), RegistryError> {
    let name = names.claim(&dto.name)?;
    let lua_fn = parse_lua_target(&name, &dto.lua_fn)?;
    let arg = match dto.arg_types {
        None => ActionArg::None,
        Some(arg_types) => ActionArg::One(parse_types(&name, &arg_types)?),
    };
    Ok((name, ActionSymbol { arg, lua_fn }))
}

fn convert_order_by_key(
    dto: OrderByKeyDto,
    names: &mut SymbolNames,
) -> Result<(String, OrderByKey), RegistryError> {
    let name = names.claim(&dto.name)?;
    let lua_iterator_asc =
        parse_lua_target(&format!("{name}.lua_iterator_asc"), &dto.lua_iterator_asc)?;
    let lua_iterator_desc =
        parse_lua_target(&format!("{name}.lua_iterator_desc"), &dto.lua_iterator_desc)?;
    Ok((
        name,
        OrderByKey {
            lua_iterator_asc,
            lua_iterator_desc,
        },
    ))
}

fn parse_type(symbol: &str, name: &str) -> Result<Type, RegistryError> {
    Type::from_str(name).map_err(|err| RegistryError::UnknownType {
        symbol: symbol.to_string(),
        type_name: err.name,
    })
}

fn parse_types(symbol: &str, names: &[String]) -> Result<Vec<Type>, RegistryError> {
    if names.is_empty() {
        return Err(RegistryError::EmptyTypeList {
            symbol: symbol.to_string(),
        });
    }

    let mut types = Vec::with_capacity(names.len());
    for type_name in names {
        let ty = parse_type(symbol, type_name)?;
        if types.contains(&ty) {
            return Err(RegistryError::DuplicateType {
                symbol: symbol.to_string(),
                type_name: type_name.clone(),
            });
        }
        types.push(ty);
    }
    Ok(types)
}

/// Lua 5.4 reserved words that cannot name a callable Lua symbol.
const LUA_KEYWORDS: [&str; 22] = [
    "and", "break", "do", "else", "elseif", "end", "false", "for", "function", "goto", "if", "in",
    "local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while",
];

fn parse_lua_target(symbol: &str, target: &str) -> Result<String, RegistryError> {
    if !is_valid_ident(target) || LUA_KEYWORDS.contains(&target) {
        return Err(RegistryError::InvalidLuaTarget {
            symbol: symbol.to_string(),
            target: target.to_string(),
        });
    }
    Ok(target.to_string())
}

#[cfg(test)]
#[path = "registry_tests.rs"]
mod tests;
