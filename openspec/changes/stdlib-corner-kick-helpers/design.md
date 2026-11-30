# Design

## Context

With `GameStage::Restart(reason)` and `i_have_set_piece` (introduced in `set-piece-restart-stage`), a corner taker can run custom kick logic. Unlike throw-ins or free kicks, a corner kick naturally targets a fixed tactical grid region (e.g., inside the opponent penalty area). `stdlib.lua` already has internal `parse_notation`, `PASS_SPEED = 17.0`, `kick_to_position`, and `compose_reason`, and `GAME_DATA.field` provides `{width, length, columns, rows}`. See `proposal.md` for motivation and `specs/scripting-and-protocols/spec.md` for exact behavioral contracts.

## Goals / Non-Goals

**Goals:**
- Expose `stage_reason` in `context.game` and internal `stage_reason()` in `core.lua`.
- Expose `is_corner()` in `stdlib.lua` without leaking raw stage-reason strings to user scripts.
- Expose `kick_to_region(from, to, reason?)` in `stdlib.lua` targeting the metric center of `from:to` at `PASS_SPEED = 17.0` m/s.

**Non-Goals:**
- Predicates for other set-piece types (`is_throw_in`, `is_kick_off`, `is_goal_kick`) — deferred per YAGNI until a concrete tactical need arises.
- Configurable speed parameter on `kick_to_region` — fixed `PASS_SPEED` keeps the user API simple and consistent with `pass_to`.

## Decisions

1. **String-free `is_corner()` predicate over `stage_reason()`**
   - *Decision*: `ScriptedDecisionMaker::build_context` serializes `game.stage_reason` (`Some(r)` for `Setup(r)` and `Restart(r)`, `null` for `Play`). `core.lua` wraps it in internal `stage_reason()`, and `stdlib.lua` exposes only `is_corner()`.
   - *Rationale*: Keeps raw strings out of Layer 3–4 user scripts, aligns with future DSL predicates, and follows YAGNI by adding only the predicate currently needed.

2. **`kick_to_region(from, to, reason?)` resolves region center in `stdlib.lua`**
   - *Decision*: Reuse `parse_notation(from)` and `parse_notation(to)` with `cell_size = GAME_DATA.field.width / GAME_DATA.field.columns` to compute `center = { x = ((c1 - 1) + c2) * cell_size / 2, z = ((r1 - 1) + r2) * cell_size / 2 }`, then call `kick_to_position(center, PASS_SPEED, compose_reason(reason, "kick_to_region:" .. from .. "-" .. to))`.
   - *Rationale*: Reuses the existing `LuaDecision` kick schema (`{action = "kick", target = {x, z}, speed}`) without changing `ynwa-decisions` or `decision_parser.rs`. Because `DecisionSystem` automatically flips `Team::B` `Decision::Kick` targets into Display Orientation, `kick_to_region` is automatically symmetric for `Team::A` and `Team::B`.

## Risks / Trade-offs

- **Invalid grid notation**: Passing malformed cell strings to `kick_to_region` raises a descriptive Lua error from `parse_notation`, consistent with `is_in_region`.

## Test strategy

- **`ynwa-core` (`scripted_decision_maker` unit tests)**:
  - `build_context` serializes `game.stage_reason` as `"corner"` in `Setup("corner")` / `Restart("corner")` and `null` in `Play` (traces to *Per-Decision `context` JSON Schema and Semantics*).
- **`ynwa-script-tests` (`stdlib_functions.rs`, `team_orientation.rs`)**:
  - `is_corner()` returns `true` in `Restart("corner")` and `Setup("corner")`, and `false` in `Restart("throw in")`, `Restart("kick off")`, and `Play` (traces to *Corner predicate reflects `stage_reason`*).
  - `kick_to_region(from, to, reason?)` computes exact metric center, uses `speed = 17.0` m/s, and formats built-in and composed custom reasons (traces to *Kick to a tactical grid region at pass reference speed* and *Reference kick speed selection in `stdlib.lua`*).
  - Team A vs Team B symmetry test calling `kick_to_region("L36", "O39")` -> verifies Display Orientation targets are 180-degree reflections (traces to *Team B symmetry for `kick_to_region`*).

