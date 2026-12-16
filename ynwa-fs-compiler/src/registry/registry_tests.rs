use super::*;

type ErrorMatcher = fn(&RegistryError) -> bool;

fn valid_registry_toml() -> String {
    r#"
[[globals]]
name = "my_position"
type = "position"
lua_fn = "my_position"

[[globals]]
name = "is_corner"
type = "boolean"
lua_fn = "is_corner"

[[functions]]
name = "distance"
returns = "number"
lua_fn = "distance"
params = [
    { name = "from", types = ["player", "position"] },
    { name = "to", types = ["player", "position"] },
]

[[actions]]
name = "stop"
lua_fn = "stop"

[[actions]]
name = "run_to"
arg_types = ["position", "area"]
lua_fn = "run_to"

[[order_by_keys]]
name = "distance_to_me"
lua_iterator_asc = "order_by_distance_to_me_asc"
lua_iterator_desc = "order_by_distance_to_me_desc"
"#
    .to_string()
}

fn minimal_registry_toml() -> String {
    r#"
[[globals]]
name = "my_position"
type = "position"
lua_fn = "my_position"

[[functions]]
name = "is_free"
returns = "boolean"
lua_fn = "is_free"
params = [{ name = "player", types = ["player"] }]

[[actions]]
name = "stop"
lua_fn = "stop"

[[order_by_keys]]
name = "distance_to_me"
lua_iterator_asc = "order_by_distance_to_me_asc"
lua_iterator_desc = "order_by_distance_to_me_desc"
"#
    .to_string()
}

/// Takes a valid single-section source and replaces `needle` with `replacement`.
fn with_replacement(needle: &str, replacement: &str) -> String {
    let source = minimal_registry_toml();
    assert!(source.contains(needle), "fixture is missing `{needle}`");
    source.replacen(needle, replacement, 1)
}

/// Removes `needle` from the valid single-section source.
fn without(needle: &str) -> String {
    let source = minimal_registry_toml();
    assert!(source.contains(needle), "fixture is missing `{needle}`");
    source.replacen(needle, "", 1)
}

#[test]
fn parses_valid_registry() {
    let registry = StdlibRegistry::from_toml(&valid_registry_toml()).expect("valid registry");

    assert_eq!(registry.globals.len(), 2);
    assert_eq!(registry.functions.len(), 1);
    assert_eq!(registry.actions.len(), 2);
    assert_eq!(registry.order_by_keys.len(), 1);
}

#[test]
fn parses_globals() {
    let registry = StdlibRegistry::from_toml(&valid_registry_toml()).expect("valid registry");

    assert_eq!(
        registry.global("my_position"),
        Some(&GlobalSymbol {
            ty: Type::Position,
            lua_fn: "my_position".to_string(),
        })
    );
    assert_eq!(
        registry.global("is_corner"),
        Some(&GlobalSymbol {
            ty: Type::Boolean,
            lua_fn: "is_corner".to_string(),
        })
    );
    assert_eq!(registry.global("ball_position"), None);
}

#[test]
fn parses_function_parameters_in_order() {
    let registry = StdlibRegistry::from_toml(&valid_registry_toml()).expect("valid registry");

    assert_eq!(
        registry.function("distance"),
        Some(&FunctionSymbol {
            params: vec![
                ParamSpec {
                    name: "from".to_string(),
                    types: vec![Type::Player, Type::Position],
                },
                ParamSpec {
                    name: "to".to_string(),
                    types: vec![Type::Player, Type::Position],
                },
            ],
            return_type: Type::Number,
            lua_fn: "distance".to_string(),
        })
    );
    assert_eq!(registry.function("is_ahead"), None);
}

#[test]
fn parses_action_arity() {
    let registry = StdlibRegistry::from_toml(&valid_registry_toml()).expect("valid registry");

    assert_eq!(
        registry.action("stop"),
        Some(&ActionSymbol {
            arg: ActionArg::None,
            lua_fn: "stop".to_string(),
        })
    );
    assert_eq!(
        registry.action("run_to"),
        Some(&ActionSymbol {
            arg: ActionArg::One(vec![Type::Position, Type::Area]),
            lua_fn: "run_to".to_string(),
        })
    );
    assert_eq!(registry.action("chase_ball"), None);
}

#[test]
fn parses_order_by_keys() {
    let registry = StdlibRegistry::from_toml(&valid_registry_toml()).expect("valid registry");

    assert_eq!(
        registry.order_by_key("distance_to_me"),
        Some(&OrderByKey {
            lua_iterator_asc: "order_by_distance_to_me_asc".to_string(),
            lua_iterator_desc: "order_by_distance_to_me_desc".to_string(),
        })
    );
    assert_eq!(registry.order_by_key("distance_to_ball"), None);
}

#[test]
fn contains_name_spans_all_sections() {
    let registry = StdlibRegistry::from_toml(&valid_registry_toml()).expect("valid registry");

    let cases = [
        ("my_position", true),
        ("is_corner", true),
        ("distance", true),
        ("stop", true),
        ("run_to", true),
        ("distance_to_me", true),
        ("ball_position", false),
        ("is_ahead", false),
        ("chase_ball", false),
        ("distance_to_ball", false),
        ("", false),
    ];

    for (name, expected) in cases {
        assert_eq!(
            registry.contains_name(name),
            expected,
            "contains_name({name:?})"
        );
    }
}

#[test]
fn iterates_every_section_in_name_order() {
    let registry = StdlibRegistry::from_toml(&valid_registry_toml()).expect("valid registry");

    let globals: Vec<&str> = registry.globals().map(|(name, _)| name).collect();
    assert_eq!(globals, ["is_corner", "my_position"]);

    let functions: Vec<&str> = registry.functions().map(|(name, _)| name).collect();
    assert_eq!(functions, ["distance"]);

    let actions: Vec<&str> = registry.actions().map(|(name, _)| name).collect();
    assert_eq!(actions, ["run_to", "stop"]);

    let order_by_keys: Vec<&str> = registry.order_by_keys().map(|(name, _)| name).collect();
    assert_eq!(order_by_keys, ["distance_to_me"]);
}

#[test]
fn rejects_malformed_definitions() {
    let cases: [(&str, String, ErrorMatcher); 37] = [
        (
            "unknown field",
            with_replacement(
                "lua_fn = \"my_position\"\n",
                "lua_fn = \"my_position\"\nlua_expr = \"my_position\"\n",
            ),
            |err| matches!(err, RegistryError::Parse(_)),
        ),
        (
            "invalid TOML syntax",
            "[[globals]\n".to_string(),
            |err| matches!(err, RegistryError::Parse(_)),
        ),
        (
            "unknown type",
            with_replacement("type = \"position\"", "type = \"players\""),
            |err| matches!(err, RegistryError::UnknownType { .. }),
        ),
        (
            "invalid identifier",
            with_replacement("name = \"my_position\"", "name = \"1my_position\""),
            |err| matches!(err, RegistryError::InvalidIdentifier { .. }),
        ),
        (
            "empty identifier",
            with_replacement("name = \"my_position\"", "name = \"\""),
            |err| matches!(err, RegistryError::InvalidIdentifier { .. }),
        ),
        (
            "reserved keyword as global name",
            with_replacement("name = \"my_position\"", "name = \"region\""),
            |err| matches!(err, RegistryError::ReservedKeyword { .. }),
        ),
        (
            "reserved keyword as parameter name",
            with_replacement("name = \"player\"", "name = \"in\""),
            |err| matches!(err, RegistryError::ReservedKeyword { .. }),
        ),
        (
            "reserved keyword as order by key",
            with_replacement("name = \"distance_to_me\"", "name = \"order\""),
            |err| matches!(err, RegistryError::ReservedKeyword { .. }),
        ),
        (
            "duplicate global names",
            format!(
                "{}\n[[globals]]\nname = \"my_position\"\ntype = \"position\"\nlua_fn = \"my_position\"\n",
                minimal_registry_toml()
            ),
            |err| matches!(err, RegistryError::DuplicateSymbol { .. }),
        ),
        (
            "duplicate name across sections",
            with_replacement("name = \"is_free\"", "name = \"my_position\""),
            |err| matches!(err, RegistryError::DuplicateSymbol { .. }),
        ),
        (
            "duplicate parameter names",
            with_replacement(
                "types = [\"player\"]",
                "types = [\"player\"] }, { name = \"player\", types = [\"position\"]",
            ),
            |err| matches!(err, RegistryError::DuplicateParameter { .. }),
        ),
        (
            "empty parameter type list",
            with_replacement("types = [\"player\"]", "types = []"),
            |err| matches!(err, RegistryError::EmptyTypeList { .. }),
        ),
        (
            "duplicate parameter types",
            with_replacement("types = [\"player\"]", "types = [\"player\", \"player\"]"),
            |err| matches!(err, RegistryError::DuplicateType { .. }),
        ),
        (
            "empty action argument type list",
            with_replacement(
                "[[actions]]\nname = \"stop\"\nlua_fn = \"stop\"",
                "[[actions]]\nname = \"run_to\"\narg_types = []\nlua_fn = \"stop\"",
            ),
            |err| matches!(err, RegistryError::EmptyTypeList { .. }),
        ),
        (
            "empty lua_fn",
            with_replacement("lua_fn = \"stop\"", "lua_fn = \"\""),
            |err| matches!(err, RegistryError::InvalidLuaTarget { .. }),
        ),
        (
            "invalid lua_fn",
            with_replacement("lua_fn = \"is_free\"", "lua_fn = \"1is_free\""),
            |err| matches!(err, RegistryError::InvalidLuaTarget { .. }),
        ),
        (
            "invalid lua iterator",
            with_replacement(
                "lua_iterator_desc = \"order_by_distance_to_me_desc\"",
                "lua_iterator_desc = \"order_by_distance_to_me-desc\"",
            ),
            |err| matches!(err, RegistryError::InvalidLuaTarget { .. }),
        ),
        (
            "unknown field in function",
            with_replacement(
                "returns = \"boolean\"",
                "returns = \"boolean\"\nextra = 1",
            ),
            |err| matches!(err, RegistryError::Parse(_)),
        ),
        (
            "unknown field in parameter",
            with_replacement(
                "types = [\"player\"] }",
                "types = [\"player\"], extra = 1 }",
            ),
            |err| matches!(err, RegistryError::Parse(_)),
        ),
        (
            "unknown field in action",
            with_replacement("lua_fn = \"stop\"", "lua_fn = \"stop\"\nextra = 1"),
            |err| matches!(err, RegistryError::Parse(_)),
        ),
        (
            "unknown field in order by key",
            with_replacement(
                "lua_iterator_desc = \"order_by_distance_to_me_desc\"",
                "lua_iterator_desc = \"order_by_distance_to_me_desc\"\nextra = 1",
            ),
            |err| matches!(err, RegistryError::Parse(_)),
        ),
        (
            "missing function return type",
            without("returns = \"boolean\"\n"),
            |err| matches!(err, RegistryError::Parse(_)),
        ),
        (
            "missing function parameters",
            without("params = [{ name = \"player\", types = [\"player\"] }]\n"),
            |err| matches!(err, RegistryError::Parse(_)),
        ),
        (
            "missing actions section",
            without("[[actions]]\nname = \"stop\"\nlua_fn = \"stop\"\n"),
            |err| matches!(err, RegistryError::Parse(_)),
        ),
        (
            "missing globals section",
            without(
                "[[globals]]\nname = \"my_position\"\ntype = \"position\"\nlua_fn = \"my_position\"\n",
            ),
            |err| matches!(err, RegistryError::Parse(_)),
        ),
        (
            "empty source",
            String::new(),
            |err| matches!(err, RegistryError::Parse(_)),
        ),
        (
            "invalid parameter identifier",
            with_replacement("name = \"player\"", "name = \"1player\""),
            |err| matches!(err, RegistryError::InvalidIdentifier { .. }),
        ),
        (
            "unknown type in parameter list",
            with_replacement("types = [\"player\"]", "types = [\"players\"]"),
            |err| matches!(err, RegistryError::UnknownType { .. }),
        ),
        (
            "duplicate action argument types",
            with_replacement(
                "[[actions]]\nname = \"stop\"\nlua_fn = \"stop\"",
                "[[actions]]\nname = \"run_to\"\narg_types = [\"player\", \"player\"]\nlua_fn = \"stop\"",
            ),
            |err| matches!(err, RegistryError::DuplicateType { .. }),
        ),
        (
            "empty ascending iterator",
            with_replacement(
                "lua_iterator_asc = \"order_by_distance_to_me_asc\"",
                "lua_iterator_asc = \"\"",
            ),
            |err| matches!(err, RegistryError::InvalidLuaTarget { .. }),
        ),
        (
            "lua keyword as global lua_fn",
            with_replacement("lua_fn = \"my_position\"", "lua_fn = \"end\""),
            |err| matches!(err, RegistryError::InvalidLuaTarget { .. }),
        ),
        (
            "lua keyword as function lua_fn",
            with_replacement("lua_fn = \"is_free\"", "lua_fn = \"function\""),
            |err| matches!(err, RegistryError::InvalidLuaTarget { .. }),
        ),
        (
            "lua keyword as action lua_fn",
            with_replacement("lua_fn = \"stop\"", "lua_fn = \"local\""),
            |err| matches!(err, RegistryError::InvalidLuaTarget { .. }),
        ),
        (
            "lua keyword as ascending iterator",
            with_replacement(
                "lua_iterator_asc = \"order_by_distance_to_me_asc\"",
                "lua_iterator_asc = \"for\"",
            ),
            |err| matches!(err, RegistryError::InvalidLuaTarget { .. }),
        ),
        (
            "lua keyword as descending iterator",
            with_replacement(
                "lua_iterator_desc = \"order_by_distance_to_me_desc\"",
                "lua_iterator_desc = \"while\"",
            ),
            |err| matches!(err, RegistryError::InvalidLuaTarget { .. }),
        ),
        (
            "space-prefixed symbol name",
            with_replacement("name = \"my_position\"", "name = \" my_position\""),
            |err| matches!(err, RegistryError::InvalidIdentifier { .. }),
        ),
        (
            "space-suffixed symbol name",
            with_replacement("name = \"my_position\"", "name = \"my_position \""),
            |err| matches!(err, RegistryError::InvalidIdentifier { .. }),
        ),
    ];

    for (description, source, matches_error) in cases {
        match StdlibRegistry::from_toml(&source) {
            Ok(_) => panic!("`{description}` must be rejected"),
            Err(err) => assert!(
                matches_error(&err),
                "`{description}` produced unexpected error: {err:?}"
            ),
        }
    }
}

#[test]
fn accepts_empty_sections() {
    let registry = StdlibRegistry::from_toml(
        "globals = []\nfunctions = []\nactions = []\norder_by_keys = []\n",
    )
    .expect("registry with empty sections is valid");

    assert_eq!(registry.globals().count(), 0);
    assert_eq!(registry.functions().count(), 0);
    assert_eq!(registry.actions().count(), 0);
    assert_eq!(registry.order_by_keys().count(), 0);
    assert!(!registry.contains_name("distance"));
}

#[test]
fn accepts_lua_targets_sharing_a_prefix_with_a_keyword() {
    let source = with_replacement("lua_fn = \"is_free\"", "lua_fn = \"end_\"");

    let registry = StdlibRegistry::from_toml(&source).expect("`end_` is not a Lua keyword");

    assert_eq!(registry.function("is_free").unwrap().lua_fn, "end_");
}

#[test]
fn serializes_registry_deterministically() {
    let registry = StdlibRegistry::from_toml(&valid_registry_toml()).expect("valid registry");

    let value = serde_json::to_value(&registry).expect("serializable registry");

    assert_eq!(value["globals"]["my_position"]["type"], "position");
    assert_eq!(value["globals"]["my_position"]["lua_fn"], "my_position");
    assert_eq!(value["functions"]["distance"]["returns"], "number");
    assert_eq!(value["functions"]["distance"]["lua_fn"], "distance");
    assert_eq!(
        value["functions"]["distance"]["params"],
        serde_json::json!([
            {"name": "from", "types": ["player", "position"]},
            {"name": "to", "types": ["player", "position"]},
        ])
    );
    assert_eq!(value["actions"]["stop"]["arg"], "none");
    assert_eq!(
        value["actions"]["run_to"]["arg"],
        serde_json::json!({"one": ["position", "area"]})
    );
    assert_eq!(
        value["order_by_keys"]["distance_to_me"],
        serde_json::json!({
            "lua_iterator_asc": "order_by_distance_to_me_asc",
            "lua_iterator_desc": "order_by_distance_to_me_desc",
        })
    );
    assert_eq!(
        value,
        serde_json::to_value(&registry).expect("serializable registry")
    );
}

const BUILTIN_GLOBALS: [(&str, Type, &str); 16] = [
    ("my_position", Type::Position, "my_position"),
    ("ball_position", Type::Position, "ball_position"),
    ("ball", Type::Position, "ball_position"),
    ("basic_position", Type::Position, "basic_position"),
    ("attack_position", Type::Position, "attack_position"),
    ("defence_position", Type::Position, "defence_position"),
    ("opponent_penalty_area", Type::Area, "opponent_penalty_area"),
    ("own_penalty_area", Type::Area, "own_penalty_area"),
    ("left_half", Type::Area, "left_half"),
    ("right_half", Type::Area, "right_half"),
    ("own_half", Type::Area, "own_half"),
    ("opponent_half", Type::Area, "opponent_half"),
    ("is_corner", Type::Boolean, "is_corner"),
    ("is_throw_in", Type::Boolean, "is_throw_in"),
    ("is_goal_kick", Type::Boolean, "is_goal_kick"),
    ("is_kick_off", Type::Boolean, "is_kick_off"),
];

const PLAYER_OR_POSITION: &[Type] = &[Type::Player, Type::Position];

type ExpectedParam = (&'static str, &'static [Type]);
type ExpectedFunction = (&'static str, &'static [ExpectedParam], Type);

const BUILTIN_FUNCTIONS: [ExpectedFunction; 13] = [
    (
        "distance",
        &[("from", PLAYER_OR_POSITION), ("to", PLAYER_OR_POSITION)],
        Type::Number,
    ),
    ("is_free", &[("player", &[Type::Player])], Type::Boolean),
    (
        "is_ahead",
        &[("pos", PLAYER_OR_POSITION), ("of", PLAYER_OR_POSITION)],
        Type::Boolean,
    ),
    (
        "is_behind",
        &[("pos", PLAYER_OR_POSITION), ("of", PLAYER_OR_POSITION)],
        Type::Boolean,
    ),
    (
        "is_left",
        &[("pos", PLAYER_OR_POSITION), ("of", PLAYER_OR_POSITION)],
        Type::Boolean,
    ),
    (
        "is_right",
        &[("pos", PLAYER_OR_POSITION), ("of", PLAYER_OR_POSITION)],
        Type::Boolean,
    ),
    (
        "count_opponents_around",
        &[("pos", PLAYER_OR_POSITION), ("radius", &[Type::Number])],
        Type::Number,
    ),
    (
        "count_teammates_around",
        &[("pos", PLAYER_OR_POSITION), ("radius", &[Type::Number])],
        Type::Number,
    ),
    (
        "position_ahead",
        &[("pos", PLAYER_OR_POSITION), ("dist", &[Type::Number])],
        Type::Position,
    ),
    (
        "position_behind",
        &[("pos", PLAYER_OR_POSITION), ("dist", &[Type::Number])],
        Type::Position,
    ),
    (
        "position_left",
        &[("pos", PLAYER_OR_POSITION), ("dist", &[Type::Number])],
        Type::Position,
    ),
    (
        "position_right",
        &[("pos", PLAYER_OR_POSITION), ("dist", &[Type::Number])],
        Type::Position,
    ),
    (
        "is_among_closest_to_ball",
        &[("count", &[Type::Number])],
        Type::Boolean,
    ),
];

const BUILTIN_ZERO_ARG_ACTIONS: [&str; 6] = [
    "chase_ball",
    "shoot_to_goal",
    "stop",
    "default_goalkeeper_with_ball",
    "default_goalkeeper_cover_position",
    "default_set_piece_kick",
];

const RETIRED_ACTIONS: [&str; 8] = [
    "run_to_start_position",
    "run_to_attack_position",
    "run_to_defence_position",
    "kick_to_opponent_goal",
    "pass_ahead_to",
    "pass_behind_to",
    "pass_left_to",
    "pass_right_to",
];

const BUILTIN_ONE_ARG_ACTIONS: [ExpectedParam; 3] = [
    ("pass_to", &[Type::Player]),
    ("run_to", &[Type::Position, Type::Area]),
    ("kick_to", &[Type::Position, Type::Area]),
];

const BUILTIN_ORDER_BY_KEYS: [&str; 4] = [
    "distance_to_me",
    "distance_to_ball",
    "distance_to_opponent_goal",
    "distance_to_own_goal",
];

#[test]
fn builtin_covers_agreed_globals() {
    let registry = StdlibRegistry::builtin();

    assert_eq!(registry.globals.len(), BUILTIN_GLOBALS.len());
    for (name, ty, lua_fn) in BUILTIN_GLOBALS {
        let symbol = registry
            .global(name)
            .unwrap_or_else(|| panic!("missing global `{name}`"));
        assert_eq!(
            symbol,
            &GlobalSymbol {
                ty,
                lua_fn: lua_fn.to_string(),
            }
        );
    }
    for name in ["is_ball_ahead", "is_ball_behind"] {
        assert!(registry.global(name).is_none(), "`{name}` must be retired");
        assert!(
            !registry.contains_name(name),
            "`{name}` must not be reserved"
        );
    }
}

#[test]
fn builtin_covers_agreed_functions() {
    let registry = StdlibRegistry::builtin();

    assert_eq!(registry.functions.len(), BUILTIN_FUNCTIONS.len());
    for (name, params, return_type) in BUILTIN_FUNCTIONS {
        let expected_params: Vec<ParamSpec> = params
            .iter()
            .map(|(param, types)| ParamSpec {
                name: param.to_string(),
                types: types.to_vec(),
            })
            .collect();
        let symbol = registry
            .function(name)
            .unwrap_or_else(|| panic!("missing function `{name}`"));
        assert_eq!(symbol.params, expected_params, "parameters of `{name}`");
        assert_eq!(symbol.return_type, return_type, "return type of `{name}`");
        assert_eq!(symbol.lua_fn, name, "lua_fn of `{name}`");
    }
}

#[test]
fn builtin_covers_agreed_actions() {
    let registry = StdlibRegistry::builtin();

    assert_eq!(registry.actions.len(), 9);
    for name in BUILTIN_ZERO_ARG_ACTIONS {
        let symbol = registry
            .action(name)
            .unwrap_or_else(|| panic!("missing action `{name}`"));
        assert_eq!(
            symbol,
            &ActionSymbol {
                arg: ActionArg::None,
                lua_fn: name.to_string(),
            }
        );
    }
    for (name, arg_types) in BUILTIN_ONE_ARG_ACTIONS {
        let symbol = registry
            .action(name)
            .unwrap_or_else(|| panic!("missing action `{name}`"));
        assert_eq!(
            symbol,
            &ActionSymbol {
                arg: ActionArg::One(arg_types.to_vec()),
                lua_fn: name.to_string(),
            }
        );
    }
    for name in RETIRED_ACTIONS {
        assert!(registry.action(name).is_none(), "`{name}` must be retired");
        assert!(
            !registry.contains_name(name),
            "`{name}` must not be reserved"
        );
    }
}

#[test]
fn builtin_covers_agreed_order_by_keys() {
    let registry = StdlibRegistry::builtin();

    assert_eq!(registry.order_by_keys.len(), BUILTIN_ORDER_BY_KEYS.len());
    for name in BUILTIN_ORDER_BY_KEYS {
        let symbol = registry
            .order_by_key(name)
            .unwrap_or_else(|| panic!("missing order by key `{name}`"));
        assert_eq!(
            symbol,
            &OrderByKey {
                lua_iterator_asc: format!("order_by_{name}_asc"),
                lua_iterator_desc: format!("order_by_{name}_desc"),
            }
        );
    }
}

#[test]
fn builtin_reserves_every_catalog_name() {
    let registry = StdlibRegistry::builtin();

    assert_eq!(registry.globals.len(), 16);
    assert_eq!(registry.functions.len(), 13);
    assert_eq!(registry.actions.len(), 9);
    assert_eq!(registry.order_by_keys.len(), 4);

    for (name, _, _) in BUILTIN_GLOBALS {
        assert!(registry.contains_name(name), "`{name}` must be reserved");
    }
    for (name, _, _) in BUILTIN_FUNCTIONS {
        assert!(registry.contains_name(name), "`{name}` must be reserved");
    }
    for name in BUILTIN_ZERO_ARG_ACTIONS {
        assert!(registry.contains_name(name), "`{name}` must be reserved");
    }
    for (name, _) in BUILTIN_ONE_ARG_ACTIONS {
        assert!(registry.contains_name(name), "`{name}` must be reserved");
    }
    for name in BUILTIN_ORDER_BY_KEYS {
        assert!(registry.contains_name(name), "`{name}` must be reserved");
    }
}

#[test]
fn builtin_serializes_all_sections() {
    let registry = StdlibRegistry::builtin();

    let value = serde_json::to_value(&registry).expect("serializable builtin registry");
    assert_eq!(value["globals"].as_object().unwrap().len(), 16);
    assert_eq!(value["functions"].as_object().unwrap().len(), 13);
    assert_eq!(value["actions"].as_object().unwrap().len(), 9);
    assert_eq!(value["order_by_keys"].as_object().unwrap().len(), 4);

    assert_eq!(value["globals"]["left_half"]["type"], "area");
    assert_eq!(value["globals"]["basic_position"]["type"], "position");
    assert_eq!(value["globals"]["ball"]["type"], "position");
    assert_eq!(value["globals"]["ball"]["lua_fn"], "ball_position");
    assert_eq!(value["actions"]["shoot_to_goal"]["arg"], "none");
    assert_eq!(value["globals"]["is_kick_off"]["lua_fn"], "is_kick_off");
    assert_eq!(
        value["functions"]["distance"]["params"],
        serde_json::json!([
            {"name": "from", "types": ["player", "position"]},
            {"name": "to", "types": ["player", "position"]},
        ])
    );
    assert_eq!(value["functions"]["position_left"]["returns"], "position");
    assert_eq!(
        value["actions"]["pass_to"]["arg"],
        serde_json::json!({"one": ["player"]})
    );
    assert_eq!(value["actions"]["chase_ball"]["arg"], "none");
    assert_eq!(
        value["order_by_keys"]["distance_to_own_goal"]["lua_iterator_desc"],
        "order_by_distance_to_own_goal_desc"
    );
    assert_eq!(
        value,
        serde_json::to_value(&registry).expect("serializable builtin registry")
    );
}
