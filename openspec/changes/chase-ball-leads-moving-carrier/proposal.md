# Proposal

## Why

`chase_ball` in `stdlib.lua` leads only an in-flight ball. When an opponent is carrying the ball, the engine zeroes the ball's velocity field (`PhysicsSystem` moves a possessed ball with its owner and sets its velocity to zero), so `chase_ball` falls into the "stationary ball" branch and targets the ball's current position — the carrier's snapshot. A chasing player therefore keeps running to where the ball *was* and never intercepts a moving ball carrier.

## What Changes

- Modify `chase_ball` in `ynwa-scripts/preambles/stdlib.lua` to distinguish three cases:
  - ball in flight (`ball_velocity != 0`) — keep the existing lead point using `ball_velocity`;
  - ball possessed by a **moving** player — lead the ball using the **owner's** velocity (the ball moves with the carrier);
  - ball genuinely stationary — keep targeting `ball_position()`.
- Add an internal `stdlib.lua` helper that resolves the ball owner's velocity from `ball_owner()` and the `get_teammates()`/`get_opponents()` lists.
- Update the `Lead-targeted chase_ball` scenario in the `scripting-and-protocols` spec to cover the possessed-ball case.
- Add a `ynwa-script-tests` test proving `chase_ball` leads a moving ball carrier (and still falls back to the snapshot for a stationary carrier/free ball).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `scripting-and-protocols`: `Engine Preamble Layer Boundaries (Layers 1 and 2)` — the `Lead-targeted chase_ball` scenario now leads a moving ball carrier instead of aiming at the carrier's snapshot.

## Impact

- `ynwa-scripts/preambles/stdlib.lua` (`chase_ball` + an internal owner-velocity helper).
- `ynwa-script-tests/tests/stdlib_functions.rs` (new/updated `chase_ball` lead tests).
- No `ynwa-core`, football rules, or serialization changes.
