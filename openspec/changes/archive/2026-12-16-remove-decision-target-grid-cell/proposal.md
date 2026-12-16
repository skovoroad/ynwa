# Proposal

## Why

Neither FootballScript nor `stdlib.lua` ever emits `target_type = "cell"` (`DecisionTarget::GridCell`) — even single-cell FootballScript literals (`region M20`) lower to a 1×1 `DecisionTarget::Region`, and `ActionSystem` already converts `DecisionTarget::GridCell(cell)` into `Region::new(cell, cell)` anyway. Keeping `DecisionTarget::GridCell` and Lua `target_type = "cell"` adds dead branches across `ynwa-core`, `ynwa-decisions`, `ynwa-player`, and `ynwa-integration-testing` with zero runtime callers.

## What Changes

- **BREAKING** Remove `DecisionTarget::GridCell` from `ynwa-core::game::DecisionTarget` (leaving `Point` and `Region`).
- **BREAKING** Remove `target_type = "cell"` from Lua decision parsing (`ynwa-core::systems::decision::decision_parser` / `ynwa-decisions`) so `target_type = "cell"` is rejected as an unknown `target_type`.
- Update `PlaceholderDecisionMaker` in `ynwa-core` to emit a single-cell `DecisionTarget::Region(Region::new(cell, cell))` instead of `DecisionTarget::GridCell(cell)`.
- Remove dead `DecisionTarget::GridCell` match arms from `ynwa-core` (`movement.rs`, `decision/mod.rs`, `decision/util.rs`), `ynwa-player/src/ui.rs`, and `ynwa-integration-testing` (`compare.rs`, `dto.rs`).
- Keep `GridCell` itself intact as the grid coordinate primitive used by `Region` and `tactical.toml`.

## Capabilities

### New Capabilities

### Modified Capabilities
- `core-simulation`: Remove `GridCell` from `Decision::Run(target)` variants in `ActionSystem` and update `PlaceholderDecisionMaker` to target a single-cell `Region`.
  - Modifies scenarios: *Run velocity resolution for static targets* and *Rate-limited script error isolation and default stub*.
- `scripting-and-protocols`: Remove `target_type = "cell"` from `LuaDecision` return schema and reject it as an unknown `target_type`.
  - Modifies scenarios: *Valid Lua decision variants* and *Removed `"ball"` target_type rejected* (now also rejects `"cell"`).
- `integration-testing`: Remove `{ kind = "cell", cell = "..." }` from `[[expect.journal]]` `decision_assigned.target` matchers.
  - Modifies scenario: *Per-`type` optional and required fields in `[[expect.journal]]`*.

## Impact

- Affected crates: `ynwa-core`, `ynwa-decisions`, `ynwa-player`, `ynwa-football` (tests), `ynwa-integration-testing`.
- Intended sequence: execute after `migrate-integration-tests-to-fs` (which removes `decision_targets_run_cell_*`).

