use serde::Deserialize;

/// TOML shape of `ynwa-scripts/stdlib.toml` before validation.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StdlibRegistryDto {
    pub globals: Vec<GlobalDto>,
    pub functions: Vec<FunctionDto>,
    pub actions: Vec<ActionDto>,
    pub order_by_keys: Vec<OrderByKeyDto>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GlobalDto {
    pub name: String,
    #[serde(rename = "type")]
    pub ty: String,
    pub lua_fn: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FunctionDto {
    pub name: String,
    pub params: Vec<ParamDto>,
    pub returns: String,
    pub lua_fn: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParamDto {
    pub name: String,
    pub types: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActionDto {
    pub name: String,
    pub arg_types: Option<Vec<String>>,
    pub lua_fn: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OrderByKeyDto {
    pub name: String,
    pub lua_iterator_asc: String,
    pub lua_iterator_desc: String,
}
