# Design

## Context

`ynwa-scripts/preambles/stdlib.lua` computes approximate lead targets in two places:
1. `pass_to_with_velocity` (used by `pass_to` and `pass_ahead_to_internal`).
2. `chase_ball` (for both free decelerating balls and possessed balls carried at constant velocity).

Both currently use a single-step time estimate computed from the distance to the target's *initial* position, capped at `MAX_LEAD_TIME = 1.5` s. In `pass_to`, `pass_estimate_speed(d)` assumes ideal `PASS_SPEED = 17.0` m/s even though `ActionSystem::launch_kick` applies downward-only speed variation (`randomize_below`). In `chase_ball`, free-ball motion is extrapolated linearly (`ball_pos + ball_vel * t_est`) with `t_est` capped at half the stopping time (`0.5 * ball_speed / BALL_FRICTION`).

This produces a systematic undershoot: passes land behind running teammates, chasers arrive after a moving ball/carrier has already crossed the target point, and receivers chasing an incoming ball can retreat backward when `ball_pos + ball_vel * t_est` overshoots behind them.

## Goals / Non-Goals

**Goals:**
- Keep lead calculations simple, intuitive, and self-contained inside `ynwa-scripts/preambles/stdlib.lua` (Layer 2).
- Bias residual lead error forward: passes tend to land slightly ahead of running teammates, and chasers tend to arrive ahead of moving balls/carriers.
- Fix the incoming-ball retreat artifact in `chase_ball` while preserving exact stopping-point bounds for free balls and zero-lead behavior for stationary targets.
- Preserve full differentiation between players with different `shot_accuracy` and `speed_rate` attributes (no changes to `ActionSystem` RNG or `core.lua` protocol).

**Non-Goals:**
- Exact analytical intercept solvers (quadratic/quartic roots).
- Exposing `speed_rate` or `shot_accuracy` to `core.lua` / `stdlib.lua`.
- Changing `PASS_SPEED` (`17.0` m/s), `PASS_FIELD_MARGIN` (`1.0` m), or engine physics/kinematics in `ynwa-core`.

## Decisions

### 1. Two-step fixed-point refinement + explicit forward bias in `pass_to_with_velocity`

Constants in `stdlib.lua`:
- `PASS_SPEED = 17.0` (unchanged; emitted kick speed)
- `PASS_ESTIMATE_V0 = 0.9 * PASS_SPEED` (`15.3` m/s; accounts for typical downward `randomize_below` speed spread)
- `PASS_LEAD_BIAS = 1.15` (shifts residual error slightly ahead of the running teammate)
- `MAX_PASS_LEAD_TIME = 2.2` s (prevents truncating medium-range 20–30 m passes)

Formula:
```lua
local function estimate_pass_time(d)
    local end_speed = math.sqrt(math.max(PASS_ESTIMATE_V0 * PASS_ESTIMATE_V0 - 2 * BALL_FRICTION * d, 0.0))
    local avg_speed = (PASS_ESTIMATE_V0 + end_speed) / 2.0
    return d / avg_speed
end

local function pass_to_with_velocity(number, vel, builtin_prefix, reason)
    local tm_pos = player_position(teammate(number))
    local d0 = distance(my_position(), tm_pos)
    local t1 = math.min(estimate_pass_time(d0), MAX_PASS_LEAD_TIME)
    local p1 = {
        x = tm_pos.x + vel.x * t1,
        z = tm_pos.z + vel.z * t1,
    }
    local d1 = distance(my_position(), p1)
    local t_est = math.min(estimate_pass_time(d1) * PASS_LEAD_BIAS, MAX_PASS_LEAD_TIME)
    local target = clamp_to_field({
        x = tm_pos.x + vel.x * t_est,
        z = tm_pos.z + vel.z * t_est,
    }, PASS_FIELD_MARGIN)
    return kick_to_position(target, PASS_SPEED, compose_reason(reason, builtin_prefix .. number))
end
```

**Rationale:**
- Using `PASS_ESTIMATE_V0 = 0.9 * PASS_SPEED` removes the systematic underestimate from `randomize_below`.
- The second step (`d1 = distance(my_position(), p1)`) corrects geometric stretch on away/perpendicular passes AND geometric contraction on incoming teammates (preventing the aim point from flipping behind the passer on short incoming passes).
- Multiplying `estimate_pass_time(d1)` by `PASS_LEAD_BIAS` biases the final target slightly ahead of the runner.
- Stationary teammates (`vel == {0, 0}`) still yield `target == clamp_to_field(tm_pos, PASS_FIELD_MARGIN)`.

**Alternative considered:** Only tuning constants without a second iteration. Works reasonably for `pass_to` on perpendicular passes, but risks over-leading or flipping direction on fast incoming teammates and stays inconsistent with `chase_ball`. Two lines of arithmetic give cleaner behavior in every direction.

### 2. Constant-deceleration free-ball prediction + two-step refinement + forward bias in `chase_ball`

Constants in `stdlib.lua`:
- `CHASE_LEAD_BIAS = 1.2` (biases chasers to cut ahead of the ball/carrier path)
- `MAX_CHASE_LEAD_TIME = 2.5` s

Formula:
```lua
local function predict_ball_pos(ball_pos, ball_vel, ball_speed, t)
    if ball_owner() == nil then
        local t_eff = math.min(t, ball_speed / BALL_FRICTION)
        local dist = ball_speed * t_eff - 0.5 * BALL_FRICTION * t_eff * t_eff
        local scale = dist / ball_speed
        return {
            x = ball_pos.x + ball_vel.x * scale,
            z = ball_pos.z + ball_vel.z * scale,
        }
    end
    return {
        x = ball_pos.x + ball_vel.x * t,
        z = ball_pos.z + ball_vel.z * t,
    }
end
```

And inside `chase_ball(reason)` when `ball_speed > 0`:
```lua
local t1 = math.min(distance(my_position(), ball_pos) / AVG_PLAYER_SPEED, MAX_CHASE_LEAD_TIME)
local p1 = predict_ball_pos(ball_pos, ball_vel, ball_speed, t1)
local t2 = math.min((distance(my_position(), p1) / AVG_PLAYER_SPEED) * CHASE_LEAD_BIAS, MAX_CHASE_LEAD_TIME)
target = clamp_to_field(predict_ball_pos(ball_pos, ball_vel, ball_speed, t2), 0.0)
```

**Rationale:**
- Replacing linear extrapolation + `t_stop_half` with `s = v * t - 0.5 * a * t^2` (clamped at `t_stop = v / a`) matches the engine's actual free-ball friction model (`PhysicsSystem`) in one elementary expression and guarantees the target never passes the ball's stopping point `v^2 / (2a)`.
- The second step (`d1 = distance(my_position(), p1)`) fixes both perpendicular/away undershoot AND the incoming-ball retreat bug (when a pass approaches a receiver, `p1` is near the receiver, so `d1` is small and `t2` places `target` in front of the receiver rather than behind them).
- `CHASE_LEAD_BIAS = 1.2` ensures chasers aim slightly ahead along the trajectory rather than trailing behind.

### 3. Abstraction boundary verification

All production changes live solely inside `ynwa-scripts/preambles/stdlib.lua` (Layer 2). No new `core.lua` functions, no `ynwa-core`/`ynwa-football` API changes, and no `ynwa-replay-format` or `ynwa-app` changes are introduced. `openspec/specs/architecture/spec.md` crate and preamble boundaries remain intact.

## Risks / Trade-offs

- **Existing deterministic tests depend on exact coordinates:** Script tests in `ynwa-script-tests` and several scenarios in `ynwa-integration-testing` assert specific lead coordinates or exact intercept timings derived from the old `1.5` s single-step heuristic. Those tests/scenarios must be updated to reflect the new forward-biased contract.
- **Visual tuning of bias constants:** `PASS_LEAD_BIAS = 1.15`, `CHASE_LEAD_BIAS = 1.2`, and `PASS_ESTIMATE_V0 = 0.9 * PASS_SPEED` are grounded in the engine's kinematics and `temperature = 0.7` speed spread, but live match observation may motivate minor tuning within the same formula structure.
- **Slower vs faster players in `chase_ball`:** Continuing to use `AVG_PLAYER_SPEED` keeps `core.lua` unchanged and preserves intentional imperfection; faster players naturally arrive even earlier ahead of the ball, while slower players still lag slightly on fast perpendicular balls.

## Test strategy

All tests trace directly to the modified scenarios under `Engine Preamble Layer Boundaries (Layers 1 and 2)` in `openspec/specs/scripting-and-protocols/spec.md`:

1. **Script unit tests (`ynwa-script-tests/tests/stdlib_functions.rs`):**
   - *Traces to `Lead-targeted chase_ball`:*
     - Stationary free ball and stationary ball carrier target exact `ball_position()` (unchanged boundary).
     - Free moving ball (axis-aligned and diagonal): verifies two-step constant-deceleration prediction with `CHASE_LEAD_BIAS`.
     - Far player vs decelerating free ball (`test_chase_ball_respects_stopping_distance`): verifies `t_eff <= ball_speed / BALL_FRICTION` caps the target exactly at the ball's stopping point `v^2 / (2 * BALL_FRICTION)`.
     - Possessed moving ball (`test_chase_ball_leads_possessed_moving_ball_without_friction_cap`): verifies linear prediction without friction cap, bounded by `MAX_CHASE_LEAD_TIME`.
     - **New edge-case test (incoming free ball):** ball rolling directly toward the player (`d = 15` m, `v = 14` m/s) targets a point in front of or near the player rather than retreating far behind them.
     - Field clamping (`test_chase_ball_clamps_to_field`): target stays inside `[0, field.width] x [0, field.length]`.
   - *Traces to `Lead-targeted pass_to` and set-piece forward-lead scenarios:*
     - Stationary teammate targets exact clamped teammate position at `PASS_SPEED = 17.0` m/s.
     - Moving teammate (axis-aligned and diagonal): verifies two-step refined target with `PASS_ESTIMATE_V0`, `PASS_LEAD_BIAS`, and `MAX_PASS_LEAD_TIME`, strictly further ahead than the old single-step formula.
     - **New edge-case test (incoming teammate):** short pass to a teammate running toward the passer (`d = 8` m, `v = -10` m/s) contracts lead via step 2 and keeps the target strictly between the passer and teammate (never flipping behind the passer).
     - Field clamping with `PASS_FIELD_MARGIN = 1.0` m (`test_pass_to_clamps_to_field_with_margin`).
     - Set-piece forward-lead defaults (`test_default_set_piece_kick_leads_forward_on_kick_off_and_goal_kick`, `test_default_goalkeeper_with_ball_leads_forward_on_kick_off_and_goal_kick`).
2. **Symmetry tests (`ynwa-script-tests/tests/team_orientation.rs`):**
   - *Traces to `Lead-targeted chase_ball` and `Lead-targeted pass_to`:*
     - `test_chase_ball_lead_is_symmetric_across_teams` and `test_pass_to_lead_is_symmetric_across_teams` verify exact 180-degree Display Orientation symmetry between `Team::A` and `Team::B`.
3. **Integration scenarios (`ynwa-integration-testing/scenarios/`):**
   - *Traces to `Lead-targeted chase_ball` and `Lead-targeted pass_to`:*
     - Verify and update scenarios asserting exact lead coordinates/interceptions: `chase_ball_carrier_team_{a,b}`, `chase_moving_ball_team_{a,b}`, `chase_moving_ball_intercept_team_{a,b}`, `lead_pass_moving_teammate_team_{a,b}`, and `directional_lead_pass_kick_off_team_{a,b}`.

