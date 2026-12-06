# Proposal

## Why

In FootballScript (`context/football-script/dsl-spec.md`, section 3.2), logically inconsistent in-game decisions — such as passing to oneself, passing to an opponent, kicking without possessing the ball, or issuing an action invalid in the current stage — are intentionally **not** language/compile-time errors and should not abort a match with an unhandled Lua runtime error. Today `stdlib.lua` raises hard Lua `error(...)` in some of these cases (e.g. unknown or invalid pass targets) while others are handled inconsistently or left to the engine.

This proposal captures the problem at a high level for future design discussion before implementation.

## What Changes

- Define a unified runtime policy across `stdlib.lua` (and, where applicable, the simulation/decision layer) for inconsistent player decisions rather than fixing only `pass_to` in isolation.
- Open design questions to resolve before writing specs/design:
  - Full taxonomy of inconsistent decisions (e.g., `pass*_to` targeting an opponent or self; kick actions called when the player does not possess the ball; missing tactical regions like `start`/`attack`/`defence`; stage/action mismatches).
  - Whether every inconsistent decision degrades gracefully to `stop("<diagnostic reason>")` or whether any cases should still fail fast.
  - Responsibility boundary between `stdlib.lua` checks and engine-level (`ActionSystem` / `DecisionSystem`) checks.
  - Diagnostic message format so users can easily spot and debug inconsistent tactics in replays and UI.

## Capabilities

### New Capabilities

### Modified Capabilities
- `scripting-and-protocols`:
  - Modify `Engine Preamble Layer Boundaries (Layers 1 and 2)` — replace hard-error scenarios for inconsistent `stdlib.lua` action calls with the agreed graceful-fallback scenarios (exact scenarios to be finalized during design discussion).

## Impact

- `ynwa-scripts/preambles/stdlib.lua` (and potentially `ynwa-core` / `ynwa-football` depending on the chosen boundary)
- `ynwa-script-tests`
- `openspec/specs/scripting-and-protocols/spec.md`

