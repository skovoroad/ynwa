# Proposal

## Why

When a player carries the ball, `PhysicsSystem` snaps the ball to the owner's position and zeroes `ball_state.velocity`, even though the ball is moving at the carrier's velocity. Because `ball_state.velocity` reports zero, `ball_velocity()` in Lua is inaccurate for any possessed ball — most visibly breaking `chase_ball`, which falls into its stationary-ball branch and runs to the carrier's snapshot instead of leading them.

## What Changes

- **Core simulation (`ynwa-core`)**:
  - Update `PhysicsSystem` so a possessed ball inherits its owner's velocity (`ball_state.velocity = player_states[player_index].velocity`) instead of zeroing it.
  - Update `BallPossessionSystem` so when possession changes to a player (`Some(player_idx)`), `ball_state.velocity` is immediately synced to that player's velocity before `DecisionSystem` runs on the same tick (preventing scripts from observing a stale pre-capture flight velocity).
- **Stdlib (`ynwa-scripts`)**:
  - Update `chase_ball` in `ynwa-scripts/preambles/stdlib.lua` so the free-ball friction cap (`t_stop_half = 0.5 * ball_speed / BALL_FRICTION`) is applied only when the ball is free (`ball_owner() == nil`), while a possessed moving ball is led using `ball_velocity()` without friction deceleration (`t_est = min(distance / AVG_PLAYER_SPEED, MAX_LEAD_TIME)`).
- **Specs & Tests**:
  - Update `core-simulation` (`Physics System Kinematics and Ball Friction` and `Ball Possession Tackle Contest and Transition Side Effects` — adds a scenario for possessed-ball velocity synchronization on physics update and updates the possession-change transition scenario).
  - Update `scripting-and-protocols` (`Engine Preamble Layer Boundaries (Layers 1 and 2)` — updates the `Lead-targeted chase_ball` scenario to cover leading a possessed moving ball without the friction cap).
  - Update `ynwa-core` physics/possession tests, add `ynwa-script-tests` tests for `chase_ball` against a possessed moving ball and a stationary carrier, and add end-to-end `ynwa-integration-testing` scenarios (`chase_ball_carrier_team_a` / `chase_ball_carrier_team_b`) verifying perpendicular interception of a moving ball carrier and live/replay lockstep.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `core-simulation`:
  - `Physics System Kinematics and Ball Friction`: a possessed ball now matches its owner's velocity instead of zeroing `ball_state.velocity` (adds `Possessed ball inherits owner position and velocity` scenario).
  - `Ball Possession Tackle Contest and Transition Side Effects`: possession transition to a player now syncs `ball_state.velocity` to the winner's velocity so same-tick decisions see accurate ball velocity (updates `Deterministic tie-breaking and global wake-up on possession change` scenario).
- `scripting-and-protocols`:
  - `Engine Preamble Layer Boundaries (Layers 1 and 2)`: `Lead-targeted chase_ball` scenario now applies the friction stopping-time cap only when `ball_owner() == nil`, leading a possessed moving ball at constant velocity.

## Impact

- `ynwa-core/src/systems/physics.rs` and `ynwa-core/src/tests/physics_tests.rs`.
- `ynwa-core/src/systems/ball_possession.rs` and `ynwa-core/src/tests/ball_possession_tests.rs`.
- `ynwa-scripts/preambles/stdlib.lua` and `ynwa-script-tests/tests/stdlib_functions.rs`.
- `ynwa-scripts/preambles/core.lua` (`ball_owner()` normalizes the serialized null sentinel to `nil`).
- `ynwa-integration-testing/scenarios/chase_ball_carrier_team_a/` and `ynwa-integration-testing/scenarios/chase_ball_carrier_team_b/` (new end-to-end scenarios).
- No wire-protocol, replay-journal format, or `ynwa-football` rule changes (`ReplayDriver` runs `PhysicsSystem` at the end of every tick, preserving live/replay velocity lockstep).

