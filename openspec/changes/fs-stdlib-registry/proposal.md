# Proposal

## Why

The Lua standard library (`core.lua` and `stdlib.lua`) is now aligned with the FootballScript specification (`context/football-script/dsl-spec.md`), so compiler development can begin. Before building the lexer, parser, typechecker, and Lua code generator, we need a declarative symbol registry (`ynwa-scripts/stdlib.toml`) and its validated Rust model as the single source of truth shared across the compiler, contract tests, and future editor tooling (autocomplete, syntax highlighting, diagnostics).

## What Changes

- Create the declarative standard-library symbol registry at `ynwa-scripts/stdlib.toml` covering all 4 sections defined in `context/football-script/dsl-spec.md` section 6: `globals` (14 entries), `functions` (13 entries), `actions` (16 entries), and `order_by_keys` (4 entries), using parameter type-union lists (`types` / `arg_types`) for overloaded built-ins.
- Introduce a new workspace crate `ynwa-fs-compiler` (with zero dependencies on other YNWA crates) containing:
  - core FootballScript type (`Type`) and reserved keyword definitions;
  - the `registry` module with TOML input DTOs (`dto.rs`), validated domain model (`StdlibRegistry`), lookup/iteration APIs, `serde::Serialize` support for downstream tooling, and both `from_toml(&str)` and `builtin()` loaders.
- Add a contract test in `ynwa-script-tests` that loads `StdlibRegistry::builtin()` alongside the real `core.lua` and `stdlib.lua` in a Lua VM and verifies that every declared `lua_fn`, `lua_iterator_asc`, and `lua_iterator_desc` exists as a callable Lua function.
- Update working documentation in `context/football-script/` (`dsl-spec.md` section 6 and/or a dedicated schema reference) to document the concrete `stdlib.toml` schema and overload representation.

## Capabilities

### New Capabilities
- `football-script`: FootballScript compiler crate (`ynwa-fs-compiler`) and declarative standard-library symbol registry (`ynwa-scripts/stdlib.toml`).
  - Adds scenarios:
    - `Builtin registry loads and covers the agreed stdlib catalog`
    - `Registry lookup and reserved-name queries`
    - `Registry rejects malformed or inconsistent definitions`
    - `Registry serializes cleanly for external tooling`

### Modified Capabilities
- `architecture`:
  - Modifies `Acyclic Workspace Crate Dependency Graph` to add `ynwa-fs-compiler` (zero YNWA crate dependencies) and allow `ynwa-script-tests` to depend on `ynwa-fs-compiler` (scenario: `Prohibiting reverse dependencies across layers` remains enforced, adds scenario `Standalone FootballScript compiler crate`).
- `scripting-and-protocols`:
  - Modifies `Standard Library Test Coverage` to add scenario `Declarative stdlib registry stays in sync with Lua preambles` verifying every Lua target in `ynwa-scripts/stdlib.toml` is a callable function in `core.lua` + `stdlib.lua`.

## Impact

- New crate: `ynwa-fs-compiler/` added to root `Cargo.toml` workspace members.
- New data file: `ynwa-scripts/stdlib.toml`.
- Modified crate: `ynwa-script-tests` (`Cargo.toml` adds `ynwa-fs-compiler` dependency; new contract test).
- Updated docs: `context/football-script/dsl-spec.md` (and/or schema doc in `context/football-script/`).
- Updated OpenSpec specs: `openspec/specs/football-script/spec.md` (new), `openspec/specs/architecture/spec.md`, `openspec/specs/scripting-and-protocols/spec.md`.

