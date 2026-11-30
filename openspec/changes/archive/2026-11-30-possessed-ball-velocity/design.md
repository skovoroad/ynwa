# Design

## Context

In the live-match pipeline (`FootballGameManager -> PlayerReactionSystem -> BallPossessionSystem -> DecisionSystem -> ActionSystem -> PhysicsSystem`), `PhysicsSystem` currently zeroes `ball_state.velocity` whenever `ball_state.possessed_by` is `Some(owner)`. See proposal.md - Why.

A codebase audit shows no production consumer relies on `ball_state.velocity == 0` for a possessed ball: `PhysicsSystem` reads `ball_state.velocity` only in its free-ball `else` branch, `ynwa-football` and `ynwa-player` do not read it, and `ScriptedDecisionMaker` forwards it verbatim to `context.ball.velocity` (`ball_velocity()` in `core.lua`).

## Goals / Non-Goals

**Goals:**
- Keep `ball_state.velocity` physically accurate whenever a player possesses the ball, including on the same tick that possession changes.
- Let `chase_ball` lead a moving ball carrier directly via `ball_velocity()` without applying free-ball friction deceleration.

**Non-Goals:**
- Adding a derived `effective_ball_velocity()` helper or hidden normalization in `ScriptedDecisionMaker` (keep `ball_state.velocity` as the single source of truth).
- Changing `ReplayDriver`, journal event schemas, or `ynwa-football` rules.
- Changing `pass_to`, `kick_to_position`, or any other stdlib action.

## Decisions

### 1. Copy owner velocity to `ball_state.velocity` in `PhysicsSystem`

In `ynwa-core/src/systems/physics.rs`, replace `ball_state.velocity = Velocity3D::default()` with:

```rust
ball_state.velocity = game.state.player_states[player_index].velocity;
```

Rationale: the ball moves 1:1 with its owner, so `ball_state.velocity` now reflects its actual kinematic velocity at the end of every tick. Free-ball friction remains strictly in the `else` branch (`possessed_by == None`).

Alternative considered: keep `ball_state.velocity == 0` in core and work around it in `stdlib.lua` by looking up the owner's velocity in `get_teammates()`/`get_opponents()`. Rejected — it leaves `ball_state.velocity` and `ball_velocity()` misleading for all future consumers and adds unnecessary lookup boilerplate in Lua.

### 2. Sync `ball_state.velocity` immediately on possession change in `BallPossessionSystem`

In `ynwa-core/src/systems/ball_possession.rs`, when `new_possession != game.state.ball_state.possessed_by` and `let Some(player_idx) = new_possession`, set:

```rust
game.state.ball_state.velocity = game.state.player_states[player_idx].velocity;
```

Rationale: `BallPossessionSystem` runs before `DecisionSystem` in the same tick and sets `needs_decision = true` on **all** players. Without syncing `ball_state.velocity` on pickup, a player catching a 20 m/s pass would trigger same-tick `chase_ball()` decisions that see `ball_owner() ~= nil` (no friction cap) combined with the stale 20 m/s pre-capture ball velocity.

Replay lockstep check: `ReplayDriver` does not run `DecisionSystem`, and `PhysicsSystem` runs at the end of every replay tick, writing `player_states[owner].velocity` to `ball_state.velocity` (or `KickOutcome` overwrites it if the carrier kicks on the same tick). Live and replay states therefore remain identical at tick boundaries without changing `ReplayDriver`.

Alternative considered: compute an `effective_ball_velocity()` in `ScriptedDecisionMaker`. Rejected — it introduces a second source of truth and masks inconsistent `GameState` values instead of keeping `ball_state.velocity` accurate.

### 3. Gate only the friction stopping-time cap on `ball_owner() == nil` in `chase_ball`

In `ynwa-scripts/preambles/stdlib.lua`, `chase_ball` continues to read `ball_velocity()` for all moving balls, and applies `t_stop_half` only when `ball_owner() == nil`:

```lua
if ball_speed > 0 then
    local t_est = math.min(distance(my_position(), ball_pos) / AVG_PLAYER_SPEED, MAX_LEAD_TIME)
    if ball_owner() == nil then
        local t_stop_half = 0.5 * ball_speed / BALL_FRICTION
        t_est = math.min(t_est, t_stop_half)
    end
    target = clamp_to_field({
        x = ball_pos.x + ball_vel.x * t_est,
        z = ball_pos.z + ball_vel.z * t_est,
    }, 0.0)
end
```

Rationale: a free ball decelerates under `BALL_FRICTION`, whereas a ball carrier runs at constant speed. Gating only the friction term avoids any owner-lookup helper in `stdlib.lua` and keeps stationary-ball behavior (`ball_speed == 0` -> `ball_position()`) unchanged.

### 4. Normalize the Lua `null` sentinel in `ball_owner()`

`ScriptedDecisionMaker` serializes `ball_state.possessed_by` with mlua's default options, so `Option::None` becomes a null light-userdata rather than Lua `nil`. Consequently `ball_owner() == nil` was never true for a free ball (existing callers masked it: `ball_owner_number()` returns `nil` after failing to find the sentinel among players, and `am_i_ball_owner()` simply compares unequal). `core.lua` now returns `nil` unless the index is a number, restoring the documented Layer 1 contract and making the free-ball gate in `chase_ball` behave as specified.

## Risks / Trade-offs

- [Manual test state setup] A unit test that sets `ball_state.possessed_by = Some(i)` and `player_states[i].velocity` without running `PhysicsSystem`/`BallPossessionSystem` must also set `ball_state.velocity` if it invokes `ScriptedDecisionMaker` directly. → Acceptable; tests in `ynwa-script-tests` already construct `ball_state` explicitly via `set_ball`, and core invariants are tested in `ynwa-core`.
- [Carrier changes direction before chaser arrives] Same limitation as any linear lead; `MAX_LEAD_TIME` bounds the extrapolation. → Accepted, matches existing lead heuristics.
- [Existing physics unit test] `test_ball_moves_with_player_when_possessed` in `ynwa-core/src/tests/physics_tests.rs` currently asserts `ball_state.velocity == 0`. → Updated to assert `ball_state.velocity == player_states[0].velocity`.

## Migration Plan

None. Existing integration scenarios only assert `final_state.ball.velocity` on free/stationary kickoff placement scenarios.

## Test strategy

| Test | Boundary / edge case | Traces to |
|---|---|---|
| `ynwa-core/src/tests/physics_tests.rs`: `test_ball_moves_with_player_when_possessed` | possessed ball starts with different velocity than moving owner → after tick, `ball.position == owner.position` and `ball.velocity == owner.velocity` (not zero, no friction) | `core-simulation` / `Possessed ball inherits owner position and velocity` |
| `ynwa-core/src/tests/ball_possession_tests.rs`: possession pickup syncs ball velocity | moving player claims a fast-moving free ball → immediately after `BallPossessionSystem::update` (before `PhysicsSystem`), `ball_state.velocity == winner.velocity` | `core-simulation` / `Deterministic tie-breaking and global wake-up on possession change` |
| `ynwa-script-tests/tests/stdlib_functions.rs`: `chase_ball` leads a possessed moving ball without friction cap | `possessed_by = Some(owner)` and slow `ball_velocity` where `0.5 * ball_speed / BALL_FRICTION < dist / AVG_PLAYER_SPEED` → lead uses `min(dist / AVG_PLAYER_SPEED, MAX_LEAD_TIME)` without `t_stop_half` truncation | `scripting-and-protocols` / `Lead-targeted chase_ball` |
| `ynwa-script-tests/tests/stdlib_functions.rs`: `chase_ball` targets a stationary ball carrier | `possessed_by = Some(owner)` and `ball_velocity == (0, 0)` → target equals `ball_position()` | `scripting-and-protocols` / `Lead-targeted chase_ball` |
| `ynwa-integration-testing/scenarios/chase_ball_carrier_team_a` & `_team_b` | end-to-end multi-layer scenario (`ActionSystem -> PhysicsSystem -> ScriptedDecisionMaker -> chase_ball -> BallPossessionSystem` + `replay.rs` lockstep): carrier runs along Z (`speed_rate = 50`, `tackle_rate = 10`); chaser (`speed_rate = 50`, `tackle_rate = 100`) waits one decision cycle so carrier velocity is synced, then calls `chase_ball()` on a perpendicular X path at `dx = v * MAX_LEAD_TIME` and intercepts (`PossessionChange`) before timeout; mirrored for Team B | `core-simulation` / `Possessed ball inherits owner position and velocity`, `scripting-and-protocols` / `Lead-targeted chase_ball` |
| Existing `chase_ball` free-ball lead tests & `ynwa-integration-testing` replay lockstep suite | free moving ball keeps `t_stop_half` cap; live vs replay `ball_state.velocity` stays in lockstep across all scenarios | `scripting-and-protocols` / `Lead-targeted chase_ball`, `core-simulation` |

