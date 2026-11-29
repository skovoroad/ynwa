# Design

## Context

The simulation lives in `ynwa-core` (sport-agnostic physics/systems) plus football rules and Lua decision scripts. Player run speed is computed in `systems/movement.rs` (`calculate_velocity`) from `speed_rate`, shared with `replay.rs` so replay reproduces identical velocities. Kick speed and deviation are computed in `systems/action.rs` from `shot_power`/`shot_accuracy` via `physics_util::kick_speed`/`max_kick_deviation`, and `kick_speed(100)` feeds `GAME_DATA.physics.max_kick_speed` in `scripted_decision_maker.rs`. Ball possession uses a `1.0` s `POSSESSION_COOLDOWN` in `systems/ball_possession.rs`. The Lua `Decision` JSON flows through `decision_parser::parse_decision` into the domain `Decision` enum (`Decision::Kick(Point3D)` today). See proposal.md for motivation.

## Goals / Non-Goals

**Goals:**
- A tunable rating→physical-value mapping for run speed (linear) and shot power (concave), both in `ynwa-core`, keeping the `10–100` rating scale and anchoring rating 50 to realistic *sustained* (cruise) speed.
- The kick's actual speed is computed in the core (capped by `shot_power`, distorted downward by `shot_accuracy`), while `stdlib.lua` only selects a reference speed by intent.
- A possession cooldown short enough to allow short-pass reception without reintroducing tackle bounce.
- A higher ball friction (`BALL_FRICTION_DECELERATION = 3.5 m/s²`) so the ball rolls out shorter.

**Non-Goals:**
- Making `kick_to_position` a `local` helper. It stays public because the `goal_kick_*` script-test scenarios and `pass_*` integration scenarios call it directly, and there is no public set-piece kick primitive yet.
- Changing `tackle_rate`/`reaction_rate` semantics, the `±50%` tackle-contest randomness, or the angular deviation formula.
- Making pass speed scale with `shot_power` (it is capped, not scaled), or exposing any player stat to Lua.
- A two-phase ball model (air drag + roll); the ball's long rollout is accepted and deferred.

## Decisions

### 1. Run-speed calibration lives in `ynwa-core` as a linear function

`player_speed(speed_rate)` (in `physics_util.rs`) clamps to `10..=100` and interpolates linearly from `3.333` m/s (12 km/h) at `10` to `11.111` m/s (40 km/h) at `100` (slope `0.08642` m/s per rating; rating 50 → `6.79` m/s, `24.4` km/h). A linear shape fixes the previous concave skew: it removes the sharp drop below 50 and gives a meaningful `[50, 100]` spread (+64% speed) without making mid-rated players sprint. `calculate_velocity` calls it instead of `(speed_rate / 100.0) * 10.0`; `replay.rs` reuses `calculate_velocity`, so replay stays in sync. Constants `MAX_SPEED_METERS_PER_SECOND = 11.111` and `AVG_SPEED_METERS_PER_SECOND = player_speed(50) = 6.79` are introduced (for `GAME_DATA.physics.max_player_speed`/`avg_player_speed`).

**Alternative:** a concave curve anchored on peak sprint (32 km/h at 50). Rejected — the model has no acceleration, so `speed_rate` is a *sustained* velocity, and anchoring 50 to peak sprint overstates the effective speed.

### 2. Shot-power calibration lives in `ynwa-core` (not Lua)

`kick_speed(shot_power)` (in `physics_util.rs`) clamps to `10..=100` and interpolates concavely:
- `[10, 50]`: `12.5 + (r - 10) * 0.38194`
- `[50, 100]`: `27.778 + (r - 50) * 0.27778`

Anchors: `10 → 12.5 m/s (45 km/h)`, `50 → 27.778 m/s (100 km/h)`, `100 → 41.667 m/s (150 km/h)`. `MAX_KICK_SPEED = kick_speed(100)` (= `41.667`) is the single source of truth exposed as `GAME_DATA.physics.max_kick_speed`.

### 3. `Decision::Kick` carries a reference `speed`; the core resolves the actual speed

`Decision::Kick { target: Point3D, speed: f32 }` (struct variant). `speed` is the *reference* speed the game layer wants (m/s). `decision_parser` requires a finite positive `speed`. `ActionSystem` computes:

```
capped = decision.speed.min(kick_speed(shot_power))
speed  = capped * (1.0 - kick_speed_spread(shot_accuracy) * u),  u ∈ [0, 1]   // downward-only
dir    = max_kick_deviation(shot_accuracy)                                   // angular, unchanged
```

`convert_decision_to_display_orientation` flips `target` and leaves `speed` (a scalar) untouched. `replay.rs`'s `Decision::Kick(_)` no-op arm becomes `Decision::Kick { .. }`.

**Alternative:** an explicit `KickPower::{Max, Speed(f32)}` enum so "max" reads without the `min` idiom. Rejected — a single numeric field keeps the parser simple, and `min(speed, kick_speed(shot_power))` gives the player's maximum exactly when `speed >= max_kick_speed`.

### 4. `shot_accuracy` distorts speed downward-only (variant C)

`kick_speed_spread(shot_accuracy)` (in `physics_util.rs`) returns a fraction linearly interpolated from `0.05` at `shot_accuracy = 100` to `0.25` at `shot_accuracy = 10`: `0.05 + (100 - accuracy) * 0.20 / 90`. The spread is applied **downward-only** (`capped * (1 - spread * u)`, `u ∈ [0, 1]`), so a mishit can only weaken the kick and the peak never exceeds `kick_speed(shot_power)`. This replaces the uniform `±25%` with an accuracy-scaled spread and satisfies the "never exceeds `shot_power`" requirement.

At `temperature = 0.0` the speed is deterministic (equals `capped`). For `temperature > 0.0`, the downward factor scales with `temperature` like the existing `randomize`. This needs a downward-only randomization — either a new `RngManager::randomize_below(base, pct)` (`base * (1 - temperature * next() * pct)`) or an inline computation.

**Alternative:** a symmetric `randomize(capped, spread)` (the prior draft) — rejected because the upper tail (`capped * 1.25`) exceeds the declared 150 km/h ceiling and violates "не превышать shot_power".

### 5. `POSSESSION_COOLDOWN` reduced to `0.2 s`

`POSSESSION_COOLDOWN` changes from `1.0` s to `0.2` s. The cooldown exists to stop bounce in the ≤2 m contest zone, which the ball clears in `~0.12–0.16 s` at pass/shot speeds; `0.2 s` is a safe round value. This drops the minimum receivable pass distance from `~16 m` to `~3.4 m` at `PASS_SPEED = 17 m/s`, so short passes can be received, while a hard pass over a very short distance is accepted as unreceivable. The tackle case (ball not moving) is a known trade-off: a stationary two-player contest now changes hands every `0.2 s` instead of every `1.0 s`. This is accepted and encoded in the ball-contest serialization test (expectation `15 → 65` changes) rather than splitting the cooldown.

### 6. `GAME_DATA` schema changes

`physics` becomes `{max_kick_speed, max_player_speed, avg_player_speed, ball_friction}` sourced from core constants (`max_kick_speed = kick_speed(100)`, `max_player_speed = 11.111`, `avg_player_speed = 6.79`, `ball_friction = BALL_FRICTION_DECELERATION = 3.5`). No player stat is exposed to Lua.

### 7. `stdlib.lua` kick actions

- `kick_to_position(pos, speed, reason?)` builds `{action="kick", target={x=pos.x, z=pos.z}, speed=speed, reason=...}` (stays public).
- `pass_to(number, reason?)` computes the lead point with `t_est = min(distance / PASS_ESTIMATE_SPEED(distance), MAX_LEAD_TIME)` and delegates to `kick_to_position(target, PASS_SPEED, ...)`, with `local PASS_SPEED = 17.0`. `PASS_ESTIMATE_SPEED(d) = (PASS_SPEED + sqrt(max(PASS_SPEED² − 2·BALL_FRICTION·d, 0))) / 2` is a rough friction-aware average ball speed over `d` meters; it is intentionally imperfect, matching real-world pass inaccuracy.
- `kick_to_opponent_goal(reason?)` delegates to `kick_to_position(goal_center, GAME_DATA.physics.max_kick_speed, ...)`.
- `AVG_PLAYER_SPEED = GAME_DATA.physics.avg_player_speed`; `AVG_PASS_SPEED` is replaced by the explicit `PASS_SPEED` constant and the `PASS_ESTIMATE_SPEED` helper. No `shot_speed` helper in Lua.

### 8. Fixtures and scenario expectations

`pass_{intercepted,received}_*` player scripts switch from `kick_to_position(teammate_position(2), "pass_to_#2")` to `pass_to(2)`. `goal_kick_*` scripts pass an explicit speed to `kick_to_position`. `kick_off_*`/`throw_in_*` restart scripts kick into play instead of at goal (a full-power goal kick now scores). Raw-kick scenarios carry an explicit `speed`, and the replay/lockstep `DecisionMaker`s use a `20 m/s` reference speed. The `pass_received_*` and line-crossing scenario expectations are re-derived under `PASS_SPEED = 17`, `POSSESSION_COOLDOWN = 0.2` and `BALL_FRICTION_DECELERATION = 3.5`.

### 9. Ball friction retuned to `3.5 m/s²`

`BALL_FRICTION_DECELERATION` is raised from `2.0` to `3.5 m/s²`. At `2.0` a `17 m/s` pass rolls out ~72 m, which reads like ice; at `3.5` the same pass rolls ~41 m. `GAME_DATA.physics.ball_friction` and the Lua lead heuristics (`chase_ball`'s stopping-time cap and `pass_to`'s `PASS_ESTIMATE_SPEED`) read this constant, so no other production code changes. Scenario inputs (initial ball velocities for the line-crossing scenarios) and lead expectations are re-derived accordingly.

## Test strategy

| Test | Boundary / edge case | Traces to |
|---|---|---|
| `physics_util_tests.rs` — `player_speed` | `10 → 3.333`, `100 → 11.111`, linear midpoint `50 → 6.79`; clamping below `10`/above `100` | `core-simulation` "Action System Stop and Run Velocity Computation" |
| `physics_util_tests.rs` — `kick_speed` | `10`/`50`/`100` anchors `12.5`/`27.778`/`41.667`; clamping | `core-simulation` "Action System Kick Mechanics" |
| `physics_util_tests.rs` — `kick_speed_spread` | `100 → 0.05`, `10 → 0.25`, midpoint `55 → 0.15` | `core-simulation` "Action System Kick Mechanics" |
| `movement_tests.rs` — `calculate_velocity` | magnitude equals `player_speed(speed_rate)`; `< 0.5 m` stop | "Action System Stop and Run Velocity Computation" |
| `action_tests.rs` — kick | caps `decision.speed` to `kick_speed(shot_power)`; downward-only spread never exceeds the cap; angle deviation unchanged | "Action System Kick Mechanics" |
| `ball_possession_tests.rs` — cooldown | possession allowed after `0.2 s`; cooldown prevents an immediate re-flip in a contest | "Ball Possession Candidate Selection and Cooldown" |
| `decision_parser` tests | `kick` with `speed` → `Kick { target, speed }`; missing/`NaN`/`<=0` `speed` → error | `scripting-and-protocols` "`LuaDecision` Return Schema and Validation" |
| `scripted_decision_maker` tests | `GAME_DATA.physics` has `max_kick_speed`/`max_player_speed`/`avg_player_speed`/`ball_friction`; no player stat exposed | `scripting-and-protocols` "Engine Config and `GAME_DATA` JSON Schema" |
| stdlib script tests (`ynwa-script-tests`) | `pass_to` returns `speed=17.0`; `kick_to_opponent_goal` returns `speed=GAME_DATA.physics.max_kick_speed`; `kick_to_position(pos, speed, reason)` shape | `scripting-and-protocols` "Reference kick speed selection in `stdlib.lua`" and "Engine Preamble Layer Boundaries" |
| integration scenarios | `pass_received_*` reception still occurs after the `0.2 s` cooldown | `core-simulation` / `scripting-and-protocols` |

## Risks / Trade-offs

- [Higher shot speeds and accuracy-scaled spread change integration timings and pass arrival] → Re-derive `pass_received_*` expectations; `PASS_FIELD_MARGIN` and `MAX_LEAD_TIME` bound lead targets.
- [Reducing the cooldown to `0.2 s` makes a stationary contest change hands ~5×/s] → Accepted and encoded in the ball-contest serialization test (expectation `15 → 65`); the within-cooldown no-flip is still covered by `ball_possession_tests.rs`.
- [Low-accuracy players' passes have wider speed variance, degrading lead timing] → Accepted: `shot_accuracy` reflects passing unreliability; the spread is bounded to `±25%` downward.
- [Fast kicks roll far out of bounds] → Out-of-bounds triggers a set-piece restart (no simulation stall), but frequent restarts are a known balancing cost; a two-phase ball model is deferred.
- [Raw user scripts could hand-craft a `kick` without `speed`] → The parser rejects it; only `stdlib` (and updated fixtures) emit kicks.
- [`kick_to_position` remains public despite the "should be local" note] → Recorded as a non-goal; revisit with a public set-piece primitive.
