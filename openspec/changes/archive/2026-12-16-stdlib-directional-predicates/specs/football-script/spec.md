## MODIFIED Requirements

### Requirement: Declarative Standard-Library Symbol Registry (`stdlib.toml`)

`ynwa-fs-compiler` SHALL load and validate the declarative standard-library symbol registry from `ynwa-scripts/stdlib.toml` into an immutable, strongly typed `StdlibRegistry` model covering four sections: `globals`, `functions`, `actions`, and `order_by_keys`. Overloaded parameters and action arguments SHALL be represented as non-empty sets of allowed FootballScript `Type` values (`player`, `player_list`, `area`, `position`, `number`, `boolean`, `string`). `StdlibRegistry` MUST provide both `from_toml(&str)` parsing and a `builtin()` constructor backed by `ynwa-scripts/stdlib.toml`, expose lookup and iteration APIs for all four sections plus a cross-section `contains_name(&str)` check, and support deterministic `serde::Serialize` output for downstream tooling.

#### Scenario: Builtin registry loads and covers the agreed stdlib catalog
- **WHEN** `StdlibRegistry::builtin()` is called
- **THEN** it succeeds and contains exactly the symbols declared in `ynwa-scripts/stdlib.toml` — every global, function (with parameter names, positional order, allowed parameter type lists, and return type), action (with arity and allowed argument type lists), and `order by` key (with ascending and descending Lua iterator names) — together with their `lua_fn` / `lua_iterator_*` mappings
- **AND** `is_ahead`, `is_behind`, `is_left`, and `is_right` each declare two parameters in order `pos` and `of`, both accepting `["player", "position"]`, returning `boolean`
- **AND** retired globals `is_ball_ahead` and `is_ball_behind` are absent from the registry
- **AND** both `ball_position` and `ball` are present as `position` globals mapped to `lua_fn = "ball_position"`

#### Scenario: Registry lookup and reserved-name queries
- **WHEN** a caller queries `StdlibRegistry` by symbol name
- **THEN** `global(name)`, `function(name)`, `action(name)`, and `order_by_key(name)` return the matching typed entry (or `None` when absent), and `contains_name(name)` returns `true` for any name declared in any of the four sections and `false` otherwise

#### Scenario: Registry rejects malformed or inconsistent definitions
- **WHEN** `StdlibRegistry::from_toml` receives TOML containing an unknown type name, an invalid or empty identifier, a FootballScript reserved keyword used as a symbol name, duplicate symbol names within or across sections, duplicate parameter names in a function, an empty or duplicate type list for a parameter or single-argument action, or an empty Lua target name (`lua_fn`, `lua_iterator_asc`, `lua_iterator_desc`)
- **THEN** `from_toml` returns a descriptive `Err(...)` and never produces a partially valid `StdlibRegistry`

#### Scenario: Registry serializes cleanly for external tooling
- **WHEN** `StdlibRegistry::builtin()` is serialized to JSON via `serde_json`
- **THEN** serialization succeeds deterministically and preserves all four sections, symbol names, parameter names/order, allowed type lists, return types, and Lua target mappings

