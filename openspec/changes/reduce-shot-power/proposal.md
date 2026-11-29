# Proposal

## Why

Shots read as too powerful for non-elite players: `kick_speed(shot_power)` currently maps rating 50 to `27.778` m/s (100 km/h) and rating 100 to `41.667` m/s (150 km/h). In a model with no acceleration phase, those launch speeds look like a laser. The rating scale and concave shape are fine; the absolute calibration is too hot.

## What Changes

- Retune the `kick_speed(shot_power)` anchors in `ynwa-core/src/physics_util.rs`:
  - `10 → 10.0` m/s (36 km/h), `50 → 20.0` m/s (72 km/h), `100 → 30.0` m/s (108 km/h);
  - keep the concave piecewise shape: `[10, 50]` slope `0.25`, `[50, 100]` slope `0.20`.
- Reduce `MAX_KICK_SPEED` from `41.667` to `30.0` (= `kick_speed(100)`); `GAME_DATA.physics.max_kick_speed` follows, so `kick_to_opponent_goal` shots are capped lower too.
- Update `ynwa-core/src/tests/physics_util_tests.rs` (`kick_speed` anchors and clamping expectations).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

None. This change is declared `skip_specs: true`: it is a numeric retuning of the existing `kick_speed` curve. The `core-simulation` spec describes kicks as capped by `kick_speed(shot_power)` without pinning absolute m/s anchors, so no requirement text changes.

## Impact

- `ynwa-core/src/physics_util.rs` (`kick_speed` anchors/slopes, `MAX_KICK_SPEED`, doc comment).
- `ynwa-core/src/tests/physics_util_tests.rs` (anchors and clamping).
- Indirect: `GAME_DATA.physics.max_kick_speed`, `stdlib.lua` `kick_to_opponent_goal`, and the pass cap `min(PASS_SPEED, kick_speed(shot_power))` for low-`shot_power` players.
