# Design

## Context

`chase_ball` lives in `ynwa-scripts/preambles/stdlib.lua` (Layer 2), over the `core.lua` wrappers. It currently leads the ball only when `ball_velocity()` is non-zero; when it is zero it returns `ball_position()`. Because `PhysicsSystem` moves a possessed ball with its owner and zeroes `ball_state.velocity`, a ball carried by a running player has `ball_velocity() == 0` while its position still moves. See proposal.md - Why.

The relevant `core.lua` surface already exposes everything needed: `ball_owner()` (the owner's global index), `get_teammates()` (includes me) and `get_opponents()`, each entry carrying `index`, `number`, `position`, and `velocity`.

## Goals / Non-Goals

**Goals:**
- Make `chase_ball` aim at the future position of the ball when an opponent is carrying it, so a chaser can actually intercept a running ball carrier.
- Preserve the existing in-flight-ball lead and the stationary-ball fallback.

**Non-Goals:**
- Changing how `PhysicsSystem` represents a possessed ball's velocity (the zero-velocity field is an engine contract; Layer 2 compensates for it).
- A "press the ball carrier" tactical action distinct from `chase_ball`.
- Changing `pass_to`, `kick_to_position`, or any other stdlib action.

## Decisions

### 1. Resolve the owner's velocity from `ball_owner()` plus the team lists

Add an internal `local` helper in the `stdlib.lua` internal section:

```lua
local function ball_owner_velocity()
    local owner = ball_owner()
    if owner == nil then return nil end
    for _, p in ipairs(get_teammates()) do
        if p.index == owner then return p.velocity end
    end
    for _, p in ipairs(get_opponents()) do
        if p.index == owner then return p.velocity end
    end
    return nil
end
```

Rationale: `ball_owner()` returns the global index, and both `get_teammates()` and `get_opponents()` carry that `index` with a team-oriented `velocity`. This avoids round-tripping through squad numbers (`ball_owner_number()` + `get_teammate_by_number`/`get_opponent_by_number`), which would also require guessing which team the owner is on.

Alternative considered: look the owner up by squad number. Rejected — index lookup is unambiguous and directly available.

### 2. Lead a moving carrier with the owner's velocity, without a friction term

In `chase_ball`, replace the single `ball_speed > 0` branch with three cases:

1. Ball free and moving (`ball_speed > 0`): existing lead `ball_pos + ball_vel * t_est` with `t_est = min(distance/AVG_PLAYER_SPEED, 0.5 * ball_speed / BALL_FRICTION, MAX_LEAD_TIME)`.
2. Ball possessed and owner moving (`owner_vel` speed `> 0`): lead `ball_pos + owner_vel * t_est` with `t_est = min(distance/AVG_PLAYER_SPEED, MAX_LEAD_TIME)` — no `t_stop_half`, because the owner runs at constant speed rather than decelerating.
3. Otherwise: `ball_position()`.

The lead target is clamped to the field in all moving cases, exactly as today.

Rationale: the ball moves 1:1 with its owner, so the owner's velocity is the ball's effective velocity while possessed.

Alternative considered: expose the owner's velocity through a new `core.lua` function. Rejected — it would expand the Layer 1 API for a single Layer 2 need, and the data is already available.

### 3. Keep the change Lua-only

No Rust or serialization changes. The fix is entirely in `stdlib.lua` plus a script test.

## Risks / Trade-offs

- [Owner is the caller] `chase_ball` is dispatched from `ball_is_free`/`team_has_ball`/`opponent_has_ball`, never `i_have_ball`, so `ball_owner()` should not be the caller in practice. If a script calls `chase_ball` while owning the ball, leading by the owner's velocity is harmless (it leads the ball's own path). → No extra guard.
- [Owner not found in the lists] This should not happen (every player is in exactly one of the two lists); the helper returns `nil` and the stationary fallback keeps the old behavior. → Safe degradation.
- [Carrier changes direction before the chaser arrives] Same limitation as any linear lead; `MAX_LEAD_TIME` bounds the extrapolation. → Accepted, matches existing lead heuristics.

## Migration Plan

None. Behavior is additive for the possessed-ball case; in-flight and stationary cases are unchanged.

## Test strategy

| Test (in `ynwa-script-tests/tests/stdlib_functions.rs`) | Boundary / edge case | Traces to |
|---|---|---|
| `chase_ball` leads a moving opponent who possesses the ball | carrier velocity non-zero → lead target ahead of `ball_position()`, no friction cap | `Lead-targeted chase_ball` (possessed + moving branch) |
| `chase_ball` targets a stationary ball carrier | possessed, owner velocity zero → `ball_position()` | `Lead-targeted chase_ball` (stationary fallback) |
| existing `chase_ball` lead tests (moving free ball, diagonal velocity, stopping-distance cap, clamp) | free in-flight ball | `Lead-targeted chase_ball` (free + moving branch) |

Test helpers should reuse the existing `run_chase_ball`/`run_caller` infrastructure, adding a helper that places the ball as possessed by a moving opponent and sets the opponent's velocity.
