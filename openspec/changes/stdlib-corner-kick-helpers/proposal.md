# Proposal

## Why

On a corner kick, a natural tactical instruction is "if this is a corner, kick into target region X" (for example, into the opponent penalty area), unlike free kicks or throw-ins where target regions depend on the ball's location. Scripts currently have no way to detect whether the active set piece is a corner and no `kick_to_region` action to kick into a tactical grid region without manual coordinates or kick speeds.

## What Changes

- Extend `context.game` in `ScriptedDecisionMaker` (`ynwa-core`) with `stage_reason` (`String | null`: the `reason` carried by `GameStage::Setup(reason)` or `GameStage::Restart(reason)`, or `null` in `GameStage::Play`).
- Add internal `stage_reason()` in `ynwa-scripts/preambles/core.lua`.
- Add public predicate `is_corner()` in `ynwa-scripts/preambles/stdlib.lua` (returns `true` iff `stage_reason() == "corner"`).
- Add public action `kick_to_region(from, to, reason?)` in `ynwa-scripts/preambles/stdlib.lua` that kicks toward the center of grid region `from:to` (in Team Orientation) at `PASS_SPEED` (`17.0` m/s) with `compose_reason(reason, "kick_to_region:" .. from .. "-" .. to)`.
- Add deterministic tests in `ynwa-core` and `ynwa-script-tests` (`stdlib_functions.rs`, `team_orientation.rs`).

## Capabilities

### New Capabilities
<!-- None -->

### Modified Capabilities
- `scripting-and-protocols`: Extend `Per-Decision context JSON Schema and Semantics` (`game.stage_reason`), `Engine Preamble Layer Boundaries (Layers 1 and 2)` (`stage_reason()` in `core.lua`; `is_corner()` and `kick_to_region(from, to, reason?)` in `stdlib.lua`), and `Reference kick speed selection in stdlib.lua` (`kick_to_region` uses `PASS_SPEED = 17.0` m/s):
  - Modifies: `Exact context fields, display_notation, and kick ownership retention`, `Layer 1 core.lua function catalog`, `Layer 2 stdlib.lua utilities, actions, and make_decision() dispatch`
  - Adds scenarios: `Corner predicate reflects stage_reason`, `Kick to a tactical grid region at pass reference speed`, `Team B symmetry for kick_to_region`

## Impact

- `ynwa-core`: `ScriptedDecisionMaker::build_context` (`scripted_decision_maker.rs`) and unit tests.
- `ynwa-scripts/preambles/`: `core.lua`, `stdlib.lua`.
- `ynwa-script-tests`: `tests/stdlib_functions.rs` and `tests/team_orientation.rs`.
- Depends on `set-piece-restart-stage` for `GameStage::Restart("corner")` (though `stage_reason` and `is_corner()` also work in `Setup("corner")`).

