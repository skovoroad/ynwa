## MODIFIED Requirements

### Requirement: Declarative Standard-Library Symbol Registry (`stdlib.toml`)

`ynwa-fs-compiler` SHALL load and validate `ynwa-scripts/stdlib.toml` into an immutable, strongly typed `StdlibRegistry` covering `globals`, `functions`, `actions`, and `order_by_keys`. Overloaded parameters and action arguments SHALL be non-empty sets of FootballScript `Type` values. `StdlibRegistry` MUST provide `from_toml(&str)`, `builtin()`, lookup/iteration APIs, cross-section `contains_name(&str)`, and deterministic `serde::Serialize` output.

#### Scenario: Builtin registry loads and covers the agreed stdlib catalog
- **WHEN** `StdlibRegistry::builtin()` is called
- **THEN** it succeeds and contains exactly the symbols declared in `ynwa-scripts/stdlib.toml` — including globals `basic_position`, `attack_position`, and `defence_position` (type `position`) and 0-argument action `shoot_to_goal`, while omitting retired actions `run_to_start_position`, `run_to_attack_position`, `run_to_defence_position`, `kick_to_opponent_goal`, `pass_ahead_to`, `pass_behind_to`, `pass_left_to`, and `pass_right_to` — together with their `lua_fn` / `lua_iterator_*` mappings

#### Scenario: Registry lookup and reserved-name queries
- **WHEN** a caller queries `StdlibRegistry` by symbol name
- **THEN** `global(name)`, `function(name)`, `action(name)`, and `order_by_key(name)` return the matching typed entry (or `None` when absent), and `contains_name(name)` returns `true` for any name declared in any of the four sections and `false` otherwise

#### Scenario: Registry rejects malformed or inconsistent definitions
- **WHEN** `StdlibRegistry::from_toml` receives TOML containing an unknown type name, an invalid or empty identifier, a FootballScript reserved keyword used as a symbol name, duplicate symbol names within or across sections, duplicate parameter names in a function, an empty or duplicate type list for a parameter or single-argument action, or an empty Lua target name (`lua_fn`, `lua_iterator_asc`, `lua_iterator_desc`)
- **THEN** `from_toml` returns a descriptive `Err(...)` and never produces a partially valid `StdlibRegistry`

#### Scenario: Registry serializes cleanly for external tooling
- **WHEN** `StdlibRegistry::builtin()` is serialized to JSON via `serde_json`
- **THEN** serialization succeeds deterministically and preserves all four sections, symbol names, parameter names/order, allowed type lists, return types, and Lua target mappings
