# Design

## Context

With `GameStage::Restart(reason)` and `i_have_set_piece` (introduced in `set-piece-restart-stage`), a corner taker can run custom kick logic. Unlike throw-ins or free kicks, a corner kick naturally targets a fixed tactical grid region (e.g., inside the opponent penalty area). `stdlib.lua` already has internal `parse_notation`, `PASS_SPEED = 17.0`, `kick_to_position`, and `compose_reason`, and `GAME_DATA.field` provides `{width, length, columns, rows}`. See `proposal.md` for motivation and `specs/scripting-and-protocols/spec.md` for exact behavioral contracts.

## Goals / Non-Goals

**Goals:**
- Expose `stage_reason` in `context.game` and internal `stage_reason()` in `core.lua`.
- Expose a uniform set-piece predicate family in `stdlib.lua` — `is_corner()`, `is_throw_in()`, `is_goal_kick()`, `is_kick_off()` — without leaking raw stage-reason strings to user scripts.
- Expose generic half-pitch side predicates `is_in_left_half(pos)` / `is_in_right_half(pos)` so side decisions compose with any position rather than being corner-specific.
- Expose `kick_to_region(from, to, reason?)` in `stdlib.lua` targeting the metric center of `from:to` at `PASS_SPEED = 17.0` m/s.

**Non-Goals:**
- Exposing `restart_position` in `context.game` — `ball_position()` already is the restart spot during `Setup`/`Restart` (the engine re-places the ball there every `Setup` tick), so a first-class field adds schema and Layer 1 churn with no present benefit.
- Raw string exposure of `stage_reason` to user scripts — predicates keep Layer 3–4 string-free and DSL-aligned; a new set-piece reason only needs one new predicate.
- Half-pitch predicates for own/opponent half (`is_in_own_half` / `is_in_opponent_half`) — deferred per YAGNI; left/right is the side the corner use case needs today.
- Predicates for not-yet-implemented reasons (`is_free_kick`, `is_penalty`) — one-line additions when the engine emits those reasons.
- Configurable speed parameter on `kick_to_region` — fixed `PASS_SPEED` keeps the user API simple and consistent with `pass_to`.

## Decisions

1. **String-free set-piece predicate family over `stage_reason()`**
   - *Decision*: `ScriptedDecisionMaker::build_context` serializes `game.stage_reason` (`Some(r)` for `Setup(r)` and `Restart(r)`, `null` for `Play`). `core.lua` wraps it in internal `stage_reason()`, and `stdlib.lua` exposes one predicate per currently-emitted reason: `is_corner()`, `is_throw_in()`, `is_goal_kick()`, `is_kick_off()`.
   - *Rationale*: One uniform mechanism for "what set piece is being played", usable by the taker and by every non-taker whose script runs during a floating set piece. Raw strings stay out of Layer 3–4 user scripts, aligning with future DSL predicates; a future reason (`free kick`, ...) needs only one new predicate.

2. **Half-pitch side predicates instead of corner-specific helpers**
   - *Decision*: Add `is_in_left_half(pos)` (`pos.x < field.width / 2`) and `is_in_right_half(pos)` (`pos.x > field.width / 2`) over team-orientation positions. Corner side is derived by composition: `is_corner() and is_in_left_half(ball_position())`.
   - *Rationale*: Side is a property of a position, not of corners, so this generalizes to free kicks and throw-ins while keeping the API small. Because `ball_position()` is already in team orientation, the same physical corner reads as "left" for `Team::A` and "right" for `Team::B`, matching `resolve_set_piece_key`.

3. **No `restart_position` in `context.game`**
   - *Decision*: Do not add a `restart_position` field or a `restart_position()` Layer 1 wrapper; scripts use `ball_position()` as the restart spot.
   - *Rationale*: During `Setup`/`Restart` the engine places the ball at the restart spot every `Setup` tick (`restart_position.unwrap_or(ball.initial_position)`), so `ball_position()` already equals the spot (including the center for `kick off`). A first-class field adds schema and wrapper churn with no present benefit; revisit if a future set piece lets the ball diverge from the spot.

4. **`kick_to_region(from, to, reason?)` resolves region center in `stdlib.lua`**
   - *Decision*: Reuse `parse_notation(from)` and `parse_notation(to)` with the same per-axis cell sizes as `is_in_region` (`cell_w = GAME_DATA.field.width / GAME_DATA.field.columns`, `cell_h = GAME_DATA.field.length / GAME_DATA.field.rows`) to compute `center = { x = ((c1 - 1) + c2) * cell_w / 2, z = ((r1 - 1) + r2) * cell_h / 2 }`, then call `kick_to_position(center, PASS_SPEED, compose_reason(reason, "kick_to_region:" .. from .. "-" .. to))`.
   - *Rationale*: Reuses the existing `LuaDecision` kick schema (`{action = "kick", target = {x, z}, speed}`) without changing `ynwa-decisions` or `decision_parser.rs`. Because `DecisionSystem` automatically flips `Team::B` `Decision::Kick` targets into Display Orientation, `kick_to_region` is automatically symmetric for `Team::A` and `Team::B`. Mirroring `is_in_region`'s per-axis cell sizes keeps the target inside the same box that predicate reports; the engine validates square cells (`FieldBuilder`), so both axes share one physical cell size in every accepted config.

## Risks / Trade-offs

- **Invalid grid notation**: Passing malformed cell strings to `kick_to_region` raises a descriptive Lua error from `parse_notation`, consistent with `is_in_region`.
- **`ball_position()` as the restart spot**: correct today because the engine re-places the ball at the restart spot every `Setup` tick and the `Restart` kick happens before the ball moves. If a future set piece lets the taker reposition or dribble the ball before kicking, revisit this and consider a first-class `restart_position`.
- **Predicate per reason**: a new engine reason requires a new stdlib predicate; until it is added, scripts can only distinguish the new reason by the absence of all known predicates. This is accepted to keep raw strings out of user scripts.

## Test strategy

- **`ynwa-core` (`scripted_decision_maker` unit tests)**:
  - `build_context` serializes `game.stage_reason` as `"corner"` in `Setup("corner")` / `Restart("corner")` and `null` in `Play` (traces to *Per-Decision `context` JSON Schema and Semantics*).
- **`ynwa-script-tests` (`stdlib_functions.rs`, `team_orientation.rs`)**:
  - `is_corner()` / `is_throw_in()` / `is_goal_kick()` / `is_kick_off()` each return `true` only for their own reason and `false` for the others and for `Play` (traces to *Set-piece predicates reflect `stage_reason`*).
  - `is_in_left_half(pos)` / `is_in_right_half(pos)` return `true` exactly on the corresponding side of `field.width / 2` (traces to *Half-pitch side predicates in team orientation*).
  - Corner-side composition: a `Team::A` and a `Team::B` taker see the same physical corner as opposite sides (traces to *Corner side via ball position is symmetric for both teams*).
  - `kick_to_region(from, to, reason?)` computes exact metric center, uses `speed = 17.0` m/s, and formats built-in and composed custom reasons (traces to *Kick to a tactical grid region at pass reference speed* and *Reference kick speed selection in `stdlib.lua`*).
  - Team A vs Team B symmetry test calling `kick_to_region("L36", "O39")` -> verifies Display Orientation targets are 180-degree reflections (traces to *Team B symmetry for `kick_to_region`*).

