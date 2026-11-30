# Proposal

## Why

Player scripts currently have no user-facing way to run to an opaque position or derive a target position offset from an existing position (such as the ball, a teammate, or an opponent) without touching raw `.x`/`.z` coordinates. Adding directional position offset helpers and `run_to_position` to `stdlib.lua` enables relative positioning in regular play and lays the foundation for scripted floating set pieces while preserving opaque-position authoring rules for the future DSL.

## What Changes

- Add `run_to_position(pos, reason?)` to `ynwa-scripts/preambles/stdlib.lua` as a public action that runs to an opaque position clamped within `[0, field.width] x [0, field.length]` (margin `0.0`).
- Add four directional position-derivation queries to `ynwa-scripts/preambles/stdlib.lua` operating in Team Orientation (`+Z` ahead, `-Z` behind, `-X` left, `+X` right), each returning an opaque position clamped within `[0, field.width] x [0, field.length]`:
  - `position_ahead(pos, distance)`
  - `position_behind(pos, distance)`
  - `position_left(pos, distance)`
  - `position_right(pos, distance)`
- Add deterministic integration tests in `ynwa-script-tests/tests/stdlib_functions.rs` and Team A / Team B symmetry coverage in `ynwa-script-tests/tests/team_orientation.rs`.

## Capabilities

### New Capabilities
<!-- None -->

### Modified Capabilities
- `scripting-and-protocols`: Extend the `Engine Preamble Layer Boundaries (Layers 1 and 2)` requirement (`stdlib.lua` public API catalog) with `run_to_position`, `position_ahead`, `position_behind`, `position_left`, and `position_right`, and add acceptance scenarios:
  - `Run to an opaque position with field clamping and reason composition`
  - `Directional position offsets in team orientation with field clamping`
  - `Team B symmetry for directional position offsets and run_to_position`

## Impact

- `ynwa-scripts/preambles/stdlib.lua`: new public query and action functions; reuses existing internal `clamp_to_field` and `compose_reason`.
- `ynwa-script-tests/tests/stdlib_functions.rs` and `ynwa-script-tests/tests/team_orientation.rs`: new tests for clamping, reason composition, and Team A/B perspective symmetry.
- `openspec/specs/scripting-and-protocols/spec.md`: updated via delta spec upon archive.
- No changes to Rust simulation crates (`ynwa-core`, `ynwa-football`, `ynwa-decisions`) or team TOML files.

