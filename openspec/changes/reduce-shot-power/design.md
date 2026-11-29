# Design

## Context

`ynwa-core/src/physics_util.rs` currently defines the shot-power calibration as a concave piecewise function:

- `[10, 50]`: `12.5 + (r - 10) * 0.38194`
- `[50, 100]`: `27.778 + (r - 50) * 0.27778`

with `MAX_KICK_SPEED = 41.667` (= `kick_speed(100)`). `GAME_DATA.physics.max_kick_speed` and `stdlib.lua`'s `kick_to_opponent_goal` read that maximum, and `ActionSystem` caps every kick at `min(speed, kick_speed(shot_power))`. See proposal.md - Why.

The `core-simulation` spec describes kicks as capped by `kick_speed(shot_power)` without pinning absolute m/s anchors, so this retuning needs no spec delta.

## Goals / Non-Goals

**Goals:**
- Lower shot speed across the whole `10..100` rating range while keeping the concave shape and the rating scale.
- Anchor rating 50 to a more grounded sustained speed (72 km/h) and the max to 108 km/h.

**Non-Goals:**
- Ball friction/rollout (the user already adjusted `BALL_FRICTION_DECELERATION` separately).
- Player run speed, angular kick deviation, or the downward accuracy spread.
- Changing `PASS_SPEED` or the pass-lead heuristic.

## Decisions

### 1. Retune the `kick_speed` anchors to 10 / 20 / 30 m/s

Replace the anchors and slopes:

| range | old | new |
|---|---|---|
| `[10, 50]` | `12.5 + (r-10) * 0.38194` | `10.0 + (r-10) * 0.25` |
| `[50, 100]` | `27.778 + (r-50) * 0.27778` | `20.0 + (r-50) * 0.20` |

Resulting anchors: `10 → 10.0` (36 km/h), `50 → 20.0` (72 km/h), `100 → 30.0` (108 km/h). The shape stays concave (first slope `0.25` > second `0.20`), preserving diminishing returns at high ratings.

Alternative considered: a single `KICK_SPEED_SCALE ≈ 0.72` multiplier over the existing curve. Rejected — it produces non-round anchors and keeps the "two numbers to change" indirection; explicit anchors are easier to reason about and test.

### 2. `MAX_KICK_SPEED` stays derived as `kick_speed(100)`

Set `MAX_KICK_SPEED = 30.0`. It remains the single source of truth for `GAME_DATA.physics.max_kick_speed`, so `kick_to_opponent_goal` shots are capped at 30 m/s without any Lua change.

## Risks / Trade-offs

- [Passes by low-`shot_power` players get weaker] `pass_to` kicks at `PASS_SPEED = 17` capped by `kick_speed(shot_power)`. With the new curve, `shot_power` below ~38 caps a pass below 17 (e.g. 30 → 15). → Accepted as intended cap semantics; revisit `PASS_SPEED` only if this reads badly in play.
- [Goal shots from set pieces change] Scenarios using `kick_to_opponent_goal` (`goal_kick_kick_goal_*`, `stdlib_kick_to_goal`) now shoot at 30 m/s instead of 41.667, so their timing/goal expectations may need re-derivation. → Verify during implementation; re-derive any failing expectations.
- [Test helpers at 20 m/s unaffected] `ynwa-football` replay/lockstep helpers kick with a reference speed of 20 m/s; `min(20, kick_speed(100)) = 20` is unchanged. → No helper change.

## Test strategy

| Test (in `ynwa-core/src/tests/physics_util_tests.rs`) | Boundary / edge case | Traces to |
|---|---|---|
| `test_kick_speed_anchors` | `10 → 10.0`, `50 → 20.0`, `100 → 30.0` m/s | `core-simulation` "Action System Kick Mechanics" (capped speed via `kick_speed`) |
| `test_kick_speed_clamps_to_rating_scale` | `0 → 10.0`, `200 → 30.0` | same requirement (clamp to `10..=100`) |
| `MAX_KICK_SPEED == kick_speed(100)` (assert in a test) | single source of truth | `scripting-and-protocols` "Physics constants in `GAME_DATA.physics`" |

Existing `kick_speed_spread` and `max_kick_deviation` tests are unaffected and stay green.
