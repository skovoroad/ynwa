# FootballScript Specification

## Purpose

Defines the FootballScript compiler crate (`ynwa-fs-compiler`) and its declarative standard-library symbol registry (`ynwa-scripts/stdlib.toml`), which serves as the single source of truth for built-in globals, functions, `decision:` actions, and `order by` keys across the compiler, Lua contract tests, and external editor tooling.

## ADDED Requirements

### Requirement: Declarative Standard-Library Symbol Registry (`stdlib.toml`)

`ynwa-fs-compiler` SHALL load and validate the declarative standard-library symbol registry from `ynwa-scripts/stdlib.toml` into an immutable, strongly typed `StdlibRegistry` model covering four sections: `globals`, `functions`, `actions`, and `order_by_keys`. Overloaded parameters and action arguments SHALL be represented as non-empty sets of allowed FootballScript `Type` values (`player`, `player_list`, `area`, `position`, `number`, `boolean`, `string`). `StdlibRegistry` MUST provide both `from_toml(&str)` parsing and a `builtin()` constructor backed by `ynwa-scripts/stdlib.toml`, expose lookup and iteration APIs for all four sections plus a cross-section `contains_name(&str)` check, and support deterministic `serde::Serialize` output for downstream tooling.

#### Scenario: Builtin registry loads and covers the agreed stdlib catalog
- **WHEN** `StdlibRegistry::builtin()` is called
- **THEN** it succeeds and contains the complete agreed FootballScript stdlib catalog:
  - 14 globals (`my_position`, `ball_position`, `opponent_penalty_area`, `own_penalty_area`, `left_half`, `right_half`, `own_half`, `opponent_half`, `is_ball_ahead`, `is_ball_behind`, `is_corner`, `is_throw_in`, `is_goal_kick`, `is_kick_off`)
  - 13 functions (`distance`, `is_free`, `is_ahead`, `is_behind`, `is_left`, `is_right`, `count_opponents_around`, `count_teammates_around`, `position_ahead`, `position_behind`, `position_left`, `position_right`, `is_among_closest_to_ball`) with exact parameter names, positional order, allowed parameter type lists, return types, and Lua function names
  - 16 actions (9 zero-argument: `chase_ball`, `kick_to_opponent_goal`, `run_to_start_position`, `run_to_attack_position`, `run_to_defence_position`, `stop`, `default_goalkeeper_with_ball`, `default_goalkeeper_cover_position`, `default_set_piece_kick`; 7 single-argument: `pass_to`, `pass_ahead_to`, `pass_behind_to`, `pass_left_to`, `pass_right_to`, `run_to`, `kick_to`) with allowed argument type lists and Lua function names
  - 4 `order by` keys (`distance_to_me`, `distance_to_ball`, `distance_to_opponent_goal`, `distance_to_own_goal`) with ascending and descending Lua iterator names

#### Scenario: Registry lookup and reserved-name queries
- **WHEN** a caller queries `StdlibRegistry` by symbol name
- **THEN** `global(name)`, `function(name)`, `action(name)`, and `order_by_key(name)` return the matching typed entry (or `None` when absent), and `contains_name(name)` returns `true` for any name declared in any of the four sections and `false` otherwise

#### Scenario: Registry rejects malformed or inconsistent definitions
- **WHEN** `StdlibRegistry::from_toml` receives TOML containing an unknown type name, an invalid or empty identifier, a FootballScript reserved keyword used as a symbol name, duplicate symbol names within or across sections, duplicate parameter names in a function, an empty or duplicate type list for a parameter or single-argument action, or an empty Lua target name (`lua_fn`, `lua_iterator_asc`, `lua_iterator_desc`)
- **THEN** `from_toml` returns a descriptive `Err(...)` and never produces a partially valid `StdlibRegistry`

#### Scenario: Registry serializes cleanly for external tooling
- **WHEN** `StdlibRegistry::builtin()` is serialized to JSON via `serde_json`
- **THEN** serialization succeeds deterministically and preserves all four sections, symbol names, parameter names/order, allowed type lists, return types, and Lua target mappings
