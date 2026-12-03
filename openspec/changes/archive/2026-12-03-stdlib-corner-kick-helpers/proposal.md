# Proposal

## Why

On a corner kick, a natural tactical instruction is "if this is a corner, kick into target region X" (for example, into the opponent penalty area), unlike free kicks or throw-ins where target regions depend on the ball's location. Scripts currently have no way to detect which set piece is being played (corner, throw-in, goal kick, or kick-off) and no `kick_to_region` action to kick into a tactical grid region without manual coordinates or kick speeds. A bare "corner" answer is also not enough by itself: the taker must know whether it is the left or the right corner to choose the mirrored target region, and non-takers whose scripts run during a floating set piece want to know what is being played.

## What Changes

- Extend `context.game` in `ScriptedDecisionMaker` (`ynwa-core`) with `stage_reason` (`String | null`: the `reason` carried by `GameStage::Setup(reason)` or `GameStage::Restart(reason)`, or `null` in `GameStage::Play`).
- Add internal `stage_reason()` in `ynwa-scripts/preambles/core.lua`.
- Add public set-piece predicates in `ynwa-scripts/preambles/stdlib.lua` — `is_corner()`, `is_throw_in()`, `is_goal_kick()`, and `is_kick_off()` — each `true` iff `stage_reason()` equals its reason. This gives the taker and every non-taker whose script runs during a floating set piece one uniform way to learn what is being played.
- Add public half-pitch side predicates `is_in_left_half(pos)` and `is_in_right_half(pos)` in `ynwa-scripts/preambles/stdlib.lua` (in Team Orientation: `pos.x < field.width / 2` vs `pos.x > field.width / 2`), so scripts distinguish a left from a right corner by composing `is_corner()` with `is_in_left_half(ball_position())` instead of via a corner-specific helper.
- Add public action `kick_to_region(from, to, reason?)` in `ynwa-scripts/preambles/stdlib.lua` that kicks toward the center of grid region `from:to` (in Team Orientation) at `PASS_SPEED` (`17.0` m/s) with `compose_reason(reason, "kick_to_region:" .. from .. "-" .. to)`.
- Add deterministic tests in `ynwa-core` and `ynwa-script-tests` (`stdlib_functions.rs`, `team_orientation.rs`).

## Capabilities

### New Capabilities
<!-- None -->

### Modified Capabilities
- `scripting-and-protocols`: Extend `Per-Decision context JSON Schema and Semantics` (`game.stage_reason`), `Engine Preamble Layer Boundaries (Layers 1 and 2)` (`stage_reason()` in `core.lua`; `is_corner()`, `is_throw_in()`, `is_goal_kick()`, `is_kick_off()`, `is_in_left_half(pos)`, `is_in_right_half(pos)`, and `kick_to_region(from, to, reason?)` in `stdlib.lua`), and `Reference kick speed selection in stdlib.lua` (`kick_to_region` uses `PASS_SPEED = 17.0` m/s):
  - Modifies: `Exact context fields, display_notation, and kick ownership retention`, `Layer 1 core.lua function catalog`, `Layer 2 stdlib.lua utilities, actions, and make_decision() dispatch`
  - Adds scenarios: `Set-piece predicates reflect stage_reason`, `Half-pitch side predicates in team orientation`, `Corner side via ball position is symmetric for both teams`, `Kick to a tactical grid region at pass reference speed`, `Team B symmetry for kick_to_region`

## Impact

- `ynwa-core`: `ScriptedDecisionMaker::build_context` (`scripted_decision_maker.rs`) and unit tests.
- `ynwa-scripts/preambles/`: `core.lua`, `stdlib.lua`.
- `ynwa-script-tests`: `tests/stdlib_functions.rs` and `tests/team_orientation.rs`.
- `context/user-docs/`: `scripting_player.md` — document the new set-piece and half-pitch predicates plus `kick_to_region` in the user-facing API reference.
- Depends on `set-piece-restart-stage` for `GameStage::Restart("corner")` (though `stage_reason` and the set-piece predicates also work in `Setup(...)`).

