# Proposal

## Why

The engine's player speed and shot power constants were chosen arbitrarily and encode a football-specific rule (`shot_power / 5.0`) inside the sport-agnostic `ynwa-core`. The values produce physically implausible behaviour (a `speed_rate` of 10 runs at 3.6 km/h; a max shot is only 72 km/h) and collapse the "average" player to a jogging pass-strength level. We want ratings to keep their `10–100` scale, anchor the average (rating 50) to realistic *sustained* values (the model has no acceleration, so it must be cruise speed, not peak sprint), exaggerate the extremes for gameplay spread, and keep the "how hard can this player kick" calibration in the physics core while the Lua layer only expresses intent.

## What Changes

- **New run-speed calibration** in `ynwa-core`: replace the linear `(speed_rate / 100.0) * 10.0` with a linear mapping over `speed_rate ∈ 10–100` from `3.333 m/s (12 km/h)` at `10` to `11.111 m/s (40 km/h)` at `100` (rating 50 ≈ `6.79 m/s`, `24.4 km/h`). Applied by both `ActionSystem` and replay via the shared `calculate_velocity` helper.
- **New shot-power calibration** in `ynwa-core`: replace `kick_speed(shot_power) = shot_power / 5.0` with a concave, piecewise-linear curve over `shot_power ∈ 10–100` — `10 → 12.5 m/s (45 km/h)`, `50 → 27.778 m/s (100 km/h)`, `100 → 41.667 m/s (150 km/h)`.
- **Kick power carried in the decision** (**BREAKING**): `Decision::Kick` gains a `speed: f32` (m/s) field holding the *reference* speed the game layer wants. `ActionSystem` caps it to `kick_speed(shot_power)` (never exceeding the player's `shot_power`) and applies the player's accuracy distortion.
- **`shot_accuracy` now distorts speed via a downward-only spread** (**BREAKING**): the uniform `±25%` kick-speed jitter is replaced by an accuracy-scaled, one-sided (downward) spread — up to `5%` at `shot_accuracy = 100` and up to `25%` at `shot_accuracy = 10` — so a mishit can only weaken the kick and the peak never exceeds the player's `shot_power`. The `±45°…±5°` angular deviation is unchanged.
- **`POSSESSION_COOLDOWN` reduced from `1.0 s` to `0.2 s`** (**BREAKING**): the cooldown only needs to let the ball clear the ~2 m contest zone, and the shorter value lets short passes (≥ ~3.4 m at `PASS_SPEED = 17 m/s`) be received. A hard pass over a very short distance is accepted as unreceivable.
- **`GAME_DATA` schema update** (**BREAKING**): `physics` becomes `{max_kick_speed, max_player_speed, avg_player_speed, ball_friction}` sourced from `ynwa-core` constants (`max_kick_speed = kick_speed(100)` as the single source of truth for "maximum"; `avg_player_speed` is the rating-50 run speed); no player stat is exposed to Lua.
- **`stdlib.lua` kick actions** (**BREAKING**): `kick_to_position(pos, speed, reason?)` now takes the reference kick speed; `pass_to` strikes with a constant `PASS_SPEED = 17.0 m/s` and leads its target with the friction-aware `PASS_ESTIMATE_SPEED(d)` average (the strike speed is still capped by the player's `shot_power` in core); `kick_to_opponent_goal` strikes with `GAME_DATA.physics.max_kick_speed` (so the core resolves it to the player's maximum).
- **Ball friction retuned** in `ynwa-core`: `BALL_FRICTION_DECELERATION` raised from `2.0` to `3.5 m/s²` so the ball rolls out shorter and reads less like ice; `GAME_DATA.physics.ball_friction` and the Lua lead heuristics (`chase_ball`, `pass_to`) follow automatically.
- **Fixtures updated**: `pass_*` integration scenarios use `pass_to(2)`; `goal_kick_*` script-test scenarios pass an explicit speed; `kick_off_*`/`throw_in_*` restart scripts kick into play instead of at goal; raw-kick scenarios carry an explicit `speed`; replay/lockstep test helpers use a `20 m/s` reference speed; the ball-contest serialization test reflects the `0.2 s` cadence; physics/lead/line-crossing expectations are re-derived under friction `3.5`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `core-simulation`: Action System run-velocity calibration and kick mechanics (reference-speed cap, downward-only accuracy-scaled speed spread), and ball-possession cooldown.
- `scripting-and-protocols`: `GAME_DATA` JSON schema, `LuaDecision` kick schema, and `stdlib.lua` kick-action reference-speed selection.

## Impact

- `ynwa-core`: `physics_util.rs` (redefined `kick_speed`, new `kick_speed_spread`, `player_speed`, `BALL_FRICTION_DECELERATION = 3.5`), `game.rs` (`Decision`), `systems/movement.rs`, `systems/action.rs`, `systems/ball_possession.rs` (`POSSESSION_COOLDOWN`), `replay.rs`, `systems/decision/decision_parser.rs`, `systems/decision/mod.rs`, `systems/decision/scripted_decision_maker.rs`, plus their `*_tests.rs`/inline tests (`physics_tests.rs`, `replay_tests.rs`).
- `ynwa-scripts`: `preambles/stdlib.lua`.
- `ynwa-integration-testing`: `scenarios/pass_*`, `kick_off_*`, `throw_in_*`, `kick_off_after_goal_placement_*`, `corner_kick_*`, `decision_targets_kick_point_*`, `decision_symmetry_*`, and the friction-driven line-crossing scenarios (`corner`, `goal_kick`, `goal_into_*`, `goal_scored_*`, `*_awarded_*`, `throw_in*`).
- `ynwa-script-tests`: `scenarios/goal_kick_*`, `tests/stdlib_functions.rs`, `tests/team_orientation.rs`.
- `ynwa-football`: test `DecisionMaker` reference speeds and the ball-contest serialization test.

### Spec scenarios added or modified

- `core-simulation` — MODIFY "Action System Stop and Run Velocity Computation" (linear run-speed curve).
- `core-simulation` — MODIFY "Action System Kick Mechanics" (reference-speed cap, downward-only accuracy-scaled speed spread).
- `core-simulation` — MODIFY "Ball Possession Candidate Selection and Cooldown" (cooldown `1.0 s → 0.2 s`).
- `scripting-and-protocols` — MODIFY "Engine Config and `GAME_DATA` JSON Schema" (physics fields, no player stat exposed).
- `scripting-and-protocols` — MODIFY "`LuaDecision` Return Schema and Validation" (kick carries `speed`).
- `scripting-and-protocols` — MODIFY "Engine Preamble Layer Boundaries (Layers 1 and 2)" (stdlib kick-action signatures).
- `scripting-and-protocols` — ADD "Reference kick speed selection in `stdlib.lua`" (pass constant, shot maximum).
