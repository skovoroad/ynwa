# Proposal

## Why

Currently `DecisionSystem` and `ScriptedDecisionMaker` refuse to invoke Lua scripts during `GameStage::Setup(_)`, blocking floating set pieces (such as throw-ins and future free kicks) from delegating player positioning to Lua handlers. Adding non-breaking `Setup` script execution and `stdlib.lua` dispatch first decouples core/scripting infrastructure from the breaking `tactical.toml` and `ynwa-football` migration.

## What Changes

- Allow `DecisionSystem` (`ynwa-core`) to invoke `DecisionMaker` during `GameStage::Setup(_)` whenever `needs_decision == true` (when a sport manager leaves `current_decision = None`), clearing `needs_decision` afterward so scripts run at most once per `Setup` pass.
- Allow `ScriptedDecisionMaker` (`ynwa-core`) to execute during `GameStage::Setup(_)` and extend `context.game` JSON with `stage` (`"play"` | `"setup"`) and `restart_team` (`"A"` | `"B"` | `null`).
- Expose internal `is_setup_stage()` and `restart_team()` in `ynwa-scripts/preambles/core.lua`.
- Update `make_decision()` in `ynwa-scripts/preambles/stdlib.lua` so that when `is_setup_stage()` is `true`, it dispatches `"team_has_set_piece"` (`restart_team() == my_team_name()`) or `"opponent_has_set_piece"` in priority order `player_play[state]` -> `team_play[state]` -> built-in default (`run_to_attack_position` / `run_to_defence_position`).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `core-simulation`:
  - `Decision System Arrival Check and Setup Guard`: `DecisionSystem` now invokes `DecisionMaker` in `Setup(_)` when `needs_decision == true` (adds `Scripted setup decision invocation when manager leaves decision unset` scenario).
- `scripting-and-protocols`:
  - `Lua VM Lifecycle and Stage Gating`: `ScriptedDecisionMaker` now delegates in both `Play` and `Setup(_)`.
  - `Per-Decision context JSON Schema and Semantics`: `context.game` now includes `stage` and `restart_team` (modifies `Exact context fields, display_notation, and kick ownership retention` scenario).
  - `Engine Preamble Layer Boundaries (Layers 1 and 2)`: adds internal `is_setup_stage()` and `restart_team()` to `core.lua` and `Setup` dispatch to `stdlib.lua` (modifies `Layer 1 core.lua function catalog` and `Layer 2 stdlib.lua utilities, actions, and make_decision() dispatch`; adds `Setup stage dispatch and built-in set-piece defaults` scenario).

## Impact

- `ynwa-core`: `DecisionSystem` (`decision_system.rs`), `ScriptedDecisionMaker` (`scripted_decision_maker.rs`), and unit tests.
- `ynwa-scripts/preambles/`: `core.lua`, `stdlib.lua`.
- `ynwa-script-tests/tests/dispatch_tests.rs`.
- Non-breaking: `FootballGameManager` continues assigning all `Setup` decisions itself until `floating-throw-in-handlers` lands, so all existing teams and integration scenarios remain untouched.

