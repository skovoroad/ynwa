# Design

## Context

The Lua standard library (`ynwa-scripts/preambles/core.lua` and `ynwa-scripts/preambles/stdlib.lua`) now matches the FootballScript target model (`context/football-script/dsl-spec.md`): all overloaded operations (`distance`, `count_*_around`, `position_*`, `run_to`, `kick_to`) dispatch at runtime inside a single Lua function, all 16 actions accept an optional trailing `reason`, and all 4 `order by` keys map to `<asc>`/`<desc>` Lua iterators.

This change establishes the first building block of the FootballScript compiler: the declarative symbol registry (`ynwa-scripts/stdlib.toml`) and a new standalone crate `ynwa-fs-compiler` whose `registry` module parses, validates, and exposes it.

## Goals / Non-Goals

**Goals:**
- Define a simple, flat, human-readable TOML schema at `ynwa-scripts/stdlib.toml` covering `globals`, `functions`, `actions`, and `order_by_keys`.
- Create `ynwa-fs-compiler` as a zero-YNWA-dependency crate containing FootballScript `Type`, reserved keywords, and the `registry` module (`dto.rs` -> validated `StdlibRegistry`).
- Guarantee `ynwa-scripts/stdlib.toml` and `ynwa-scripts/preambles/{core,stdlib}.lua` cannot drift via a contract test in `ynwa-script-tests`.
- Document the concrete `stdlib.toml` schema in `context/football-script/` so compiler phases and future editor tooling share one reference.

**Non-Goals:**
- Lexer, parser, AST, typechecker, or Lua code generator (subsequent changes in `ynwa-fs-compiler`).
- UI-specific metadata fields (`description`, `category`, snippet templates) in `stdlib.toml` — deferred until an editor consumes them (no backward compatibility constraint).
- Declaring language lowering primitives (`teammate`, `opponent`, `teammates`, `opponents`, `region`, `each`, `is_in_area`, `eq_*`) inside the 4 user-facing registry tables; those are fixed language-lowering targets owned by the code generator.

## Decisions

### 1. Registry lives as a module inside `ynwa-fs-compiler` (not a separate micro-crate)
- **Rationale:** Every Rust consumer (the compiler itself, `ynwa-script-tests`, future WASM/LSP/UI backend) needs both the registry and the compiler, and `ynwa-fs-compiler` has zero dependencies on `ynwa-core`, `ynwa-football`, or `mlua`. Keeping `types`, `keywords`, and `registry` in one crate avoids duplicating `Type` and reserved keywords across crates.
- **Reversibility:** `registry` has a clean boundary and can be extracted into its own crate later if a non-compiler Rust consumer ever appears.

### 2. Data file placement and loading
- `ynwa-scripts/stdlib.toml` lives alongside `ynwa-scripts/preambles/{core,stdlib}.lua` so edits to `stdlib.lua` and its symbol table stay co-located.
- `StdlibRegistry::from_toml(src: &str) -> Result<StdlibRegistry, RegistryError>` is the primary parsing/validation entry point.
- `StdlibRegistry::builtin() -> StdlibRegistry` embeds `include_str!("../../ynwa-scripts/stdlib.toml")` and unwraps via `from_toml` (verified by unit and contract tests), so callers never depend on the working directory.

### 3. Overload representation: parameter type-union lists, no `lua_template`
- Because `stdlib.lua` already handles `player | position` and `position | area` polymorphism inside a single Lua function, each function parameter carries `types: Vec<Type>` (ordered `params` array doubles as Lua positional argument order), and each action carries `arg: ActionArg`:
  ```rust
  pub enum ActionArg {
      None,
      One(Vec<Type>),
  }
  ```
- Every `GlobalSymbol`, `FunctionSymbol`, and `ActionSymbol` maps directly to a `lua_fn: String`; every `OrderByKey` maps to `lua_iterator_asc: String` and `lua_iterator_desc: String`.
- This eliminates runtime invalid states (e.g., an action with `Some(vec![])` cannot be constructed) and keeps `stdlib.toml` trivial to read directly from non-Rust scripts if ever needed.

### 4. Separation of DTO and domain model
- `ynwa-fs-compiler/src/types.rs`: `pub enum Type { Player, PlayerList, Area, Position, Number, Boolean, String }` (with `FromStr` / `Serialize` in `snake_case`) and `is_keyword(&str) -> bool` covering all 28 reserved keywords from `context/football-script/dsl-spec.md` section 1.1.
- `ynwa-fs-compiler/src/registry/dto.rs`: `#[derive(Deserialize)]` structs (`StdlibRegistryDto`, `GlobalDto`, `FunctionDto`, `ParamDto`, `ActionDto`, `OrderByKeyDto`) with `#[serde(deny_unknown_fields)]` so typos in `stdlib.toml` fail fast.
- `ynwa-fs-compiler/src/registry/mod.rs`: validated `StdlibRegistry` (`#[derive(Debug, Clone, PartialEq, Eq, Serialize)]`) storing deterministic `BTreeMap<String, ...>` (or ordered `Vec` + index) for stable JSON serialization, plus `RegistryError` enum with clear per-kind variants.
- Note on naming: avoid the `Def` suffix (reserved for engine entity definitions per project convention); use `GlobalSymbol`, `FunctionSymbol`, `ParamSpec`, `ActionSymbol`, `ActionArg`, `OrderByKey`.

### 5. Validation invariants enforced by `StdlibRegistry::from_toml`
- Valid TOML syntax and no unknown fields (`deny_unknown_fields`).
- Every symbol name and parameter name matches `[A-Za-z_][A-Za-z0-9_]*` (non-empty) and is not a FootballScript reserved keyword.
- Symbol names are globally unique across all 4 sections (`globals`, `functions`, `actions`, `order_by_keys`), matching `dsl-spec.md` section 2.3.
- Parameter names are unique within a function.
- Every `types` / `arg_types` list is non-empty, contains only valid `Type` names, and has no duplicate types.
- Every `lua_fn`, `lua_iterator_asc`, and `lua_iterator_desc` is a valid non-empty Lua identifier (`[A-Za-z_][A-Za-z0-9_]*`) and is not one of the 22 Lua 5.4 reserved words.

### 6. Documentation update in `context/football-script/`
- Update `context/football-script/dsl-spec.md` section 6 to point to `ynwa-scripts/stdlib.toml` and replace the open-question note about overload representation / `lua_template` with the settled TOML schema (4 sections, parameter type-union lists, `lua_fn` / `lua_iterator_*` fields, and validation rules).

## Risks / Trade-offs

- **TOML path coupling via `include_str!("../../ynwa-scripts/stdlib.toml")`:** ties `ynwa-fs-compiler` to the workspace layout. Acceptable because `ynwa-fs-compiler` is an internal workspace crate, and `from_toml(&str)` remains available for external/custom inputs.
- **No `lua_template` in v1:** if a future stdlib function ever needs distinct Lua functions per overload, the schema can be evolved cleanly without backward compatibility shims.

## Test strategy

All unit tests live in co-located `*_tests.rs` files (`#[cfg(test)] #[path = "..."] mod tests;`) in `ynwa-fs-compiler`, and contract tests live in `ynwa-script-tests`:

1. **`ynwa-fs-compiler/src/types_tests.rs`** (traces to `football-script` / `Registry rejects malformed or inconsistent definitions`):
   - Parameterized parsing of all 7 `Type` names and rejection of unknown/wrong-case type names.
   - Keyword recognition for all 28 reserved keywords vs valid user/stdlib identifiers.
2. **`ynwa-fs-compiler/src/registry/registry_tests.rs`**:
   - *Builtin catalog test* (traces to `Builtin registry loads and covers the agreed stdlib catalog`): loads `StdlibRegistry::builtin()`, asserts exact counts (14 globals, 13 functions, 16 actions, 4 order_by_keys) and key overloaded entries (`distance`, `run_to`, `kick_to`, `pass_to`, `chase_ball`, `distance_to_me`).
   - *Lookup and reserved-name tests* (traces to `Registry lookup and reserved-name queries`): tests `global`, `function`, `action`, `order_by_key`, `contains_name` for present and absent names across all 4 sections.
   - *Parameterized validation error tests* (traces to `Registry rejects malformed or inconsistent definitions`): unknown TOML field, invalid TOML syntax, unknown type name, empty/invalid identifier, reserved keyword as symbol name, duplicate name within same section, duplicate name across different sections (e.g., global vs function), duplicate parameter name in a function, empty `types` list, duplicate type in `types`, empty `arg_types` list, duplicate type in `arg_types`, empty/invalid `lua_fn` or `lua_iterator_*`.
   - *Serialization round-trip / determinism test* (traces to `Registry serializes cleanly for external tooling`): serializes `StdlibRegistry::builtin()` via `serde_json::to_value` and verifies all 4 sections and representative entries.
3. **`ynwa-script-tests/tests/stdlib_registry.rs`** (traces to `scripting-and-protocols` / `Declarative stdlib registry stays in sync with Lua preambles`):
   - Loads real `core.lua` and `stdlib.lua` into a Lua VM using existing `ynwa-script-tests` harness, iterates over every `lua_fn` (globals, functions, actions) and every `lua_iterator_asc` / `lua_iterator_desc` (order_by_keys) from `StdlibRegistry::builtin()`, and asserts `type(<name>) == "function"` in the VM.

