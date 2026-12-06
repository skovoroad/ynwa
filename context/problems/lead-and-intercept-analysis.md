# Lead Pass and Ball-Chase Intercept Analysis

Analysis of lead-target lag in `pass_to` / `pass_ahead_to` and intercept
inaccuracy in `chase_ball` (`ynwa-scripts/preambles/stdlib.lua`), together with
possible solutions discussed during exploration.

## 1. Observed Problems

### 1.1 Lead pass lag (`pass_ahead_to` / `pass_to`)

Reference case: `0002_team_a_vs_team_c.jsonl` at `t = 140.393 s` (`Restart("goal kick")`,
Team C / Team B attacking toward `-Z`).

- Goalkeeper #1 (`shot_accuracy = 100`, `shot_power = 50`) at `(34.00, 99.12)`
  calls `pass_ahead_to(2)` targeting teammate #2 standing at `(51.00, 87.97)`
  (`d_cur = 20.33 m`, `speed_rate = 50` -> `6.79 m/s`).
- Aimed target: `(51.00, 78.49)` at `PASS_SPEED = 17.0 m/s`.
- Actual `KickOutcome`: `v = (10.86, -12.86)` (`|v0| = 16.83 m/s`, `-1.0%`,
  angle deviation `+0.69°`).
- On the next tick (`t = 140.410 s`), teammate #2 receives `run_to_attack_position`
  and runs straight ahead (`-Z`) at `6.79 m/s`.
- When the ball crosses `x = 51.0` at `t = 142.38 s`, it is at `z = 78.92` while
  teammate #2 is already at `z = 74.26` — **`4.66 m` behind** (vs `POSSESSION_RADIUS = 1.0 m`).

Error decomposition (`4.66 m` total):

| Source | Layer | Lag | Share |
|---|---|---:|---:|
| Single-step `t_est` computed from `d_cur` (`20.33 m`) instead of `d_target` (`26.73 m`) | `stdlib.lua` | `+3.92 m` | ~84% |
| Residual angle spread at `shot_accuracy = 100` (`+0.69°` within `±5°`) | engine (`physics_util.rs`) | `+0.50 m` | ~11% |
| Residual speed spread at `shot_accuracy = 100` (`-1.0%` within `-5%`) | engine (`physics_util.rs`) | `+0.24 m` | ~5% |

Physical limit in this geometry: at `PASS_SPEED = 17.0 m/s` and
`BALL_FRICTION = 3.5 m/s²`, **no lead angle can produce an exact intercept** —
by `t = 3.14 s` the ball slows to `6.01 m/s` (slower than the fleeing receiver)
and its closest approach still falls short by `+0.52 m`. Physically catching #2
from `20.3 m` requires `v0 >= 18 m/s` (goalkeeper `shot_power = 50` allows up to
`27.78 m/s`, but `stdlib.lua` hardcodes `PASS_SPEED = 17.0`).

### 1.2 Ball-chase intercept inaccuracy (`chase_ball`)

Current `chase_ball()` uses `t_est = min(distance(my_pos, ball_pos) / AVG_PLAYER_SPEED, MAX_LEAD_TIME)`
and ignores the relative angle between the chaser and the ball's velocity vector:

1. **Ball carrier moving at constant speed (`ball_owner() ~= nil`)** — for equal
   speeds (`v_b = v_p = 6.79 m/s`, `d = 10 m`):
   - **Head-on (`180°`)**: exact intercept is `0.74 s` (`5 m` ahead of carrier),
     but `t_est = 1.47 s` places the target `10 m` ahead of the carrier (at the
     defender's own feet or behind them).
   - **Diagonal incoming (`105°`)**: exact intercept is `2.84 s` (`19.3 m` ahead),
     but `t_est = 1.47 s` aims `9 m` behind the carrier.
   - **Perpendicular or fleeing (`<= 90°`)**: at equal speeds, no straight-line
     intercept exists at all.
2. **Free ball (`ball_owner() == nil`)**:
   - Linear extrapolation `ball_pos + ball_vel * t_est` omits the `-0.5 * a * t²`
     deceleration term (overshoots when `t_est < t_stop_half`).
   - Capping at `MAX_LEAD_TIME = 1.5 s` truncates a deterministic rolling
     trajectory that can last `4–5 s`, while `reaction_interval` is `0.5–3.0 s`
     (`1.89 s` at `reaction_rate = 50`).
3. **Player speed**: uses global `AVG_PLAYER_SPEED` (`6.79 m/s`) instead of the
   player's actual `player_speed(speed_rate)` (`3.33–11.11 m/s`).

### 1.3 Why simply raising `MAX_LEAD_TIME` is not enough

- In the `t = 140 s` goalkeeper pass, `t_est = 1.40 s < 1.5 s` — `MAX_LEAD_TIME`
  did not even trigger. Raising it changes nothing there.
- In `chase_ball`, raising `MAX_LEAD_TIME` under the current single-step formula
  does nothing for `d < 10.2 m`, and **worsens** head-on chases for `d > 10.2 m`
  by pushing the target behind the defender.
- Raising `MAX_LEAD_TIME` (e.g. to `2.5–3.0 s`) only makes sense **together with**
  an angle-aware lead calculation that shrinks `t` on head-on approaches.

---

## 2. Possible Solutions

The project prefers simple solutions that are intuitive to explain to users.
The options below are ordered from simplest/most localized to broader changes.

### Option A: Damped iterative lead refinement in `stdlib.lua` (simple, unified)

Keep the user-facing mental model simple ("estimate arrival time, look where the
target will be, refine the arrival time a few times"):

```lua
local t = math.min(distance(my_pos, target_pos) / speed, MAX_LEAD_TIME)
for _ = 1, 4 do
    local predicted = { x = target_pos.x + vel.x * t, z = target_pos.z + vel.z * t }
    local t_new = math.min(distance(my_pos, predicted) / speed, MAX_LEAD_TIME)
    t = 0.5 * (t + t_new) -- damping prevents oscillation on head-on approaches
end
```

- **Pros**: ~5 lines of Lua; works uniformly for both `chase_ball` and
  `pass_to_with_velocity`; no quadratic discriminant, no `A == 0` division by
  zero, no separate "no intercept" branch (smoothly saturates near `MAX_LEAD_TIME`);
  converges to within `< 0.01 s` of exact intercept on head-on and incoming
  diagonal courses; makes raising `MAX_LEAD_TIME` (e.g. to `2.5 s`) safe.
- **Cons**: Slight approximation on long diagonals; still subject to the
  `PASS_SPEED = 17.0` physical limit on long fleeing passes.

### Option B: Exact analytical / numerical intercept in `stdlib.lua`

Split `chase_ball` by physical regime:

1. **Ball carried (`ball_owner() ~= nil`, constant velocity)**: solve
   `(v_b² - v_p²) t² + 2 (r · v_b) t + |r|² = 0` using the Citardauq form
   `t = 2*C / (-B + sqrt(B² - 4*A*C))` whenever `D >= 0` and `-B + sqrt(D) > 0`.
   - Handles `v_p > v_b`, `v_p == v_b`, and `v_p < v_b` in one expression without
     dividing by `A = 0`.
   - Requires an explicit fallback when no intercept exists (either moderate
     angle-cutting lead `min(d / v_p, MAX_LEAD_TIME)` or direct chase of `ball_pos`).
   - Still cap `t` by `MAX_LEAD_TIME` (e.g. `2.5–3.0 s`) so near-parallel chases
     do not aim far off the pitch.
2. **Free ball (`ball_owner() == nil`, rolling with friction `a`)**: use the true
   position `p_b(t) = p0 + v_hat * (v*t - 0.5*a*t²)` on `[0, t_stop = v / a]`:
   - Coarse scan (e.g. `dt = 0.25 s`) to find the **first** interval where
     `|p_b(t) - p_m| <= v_p * t` (necessary because `f(t)` is non-monotonic when
     a fast ball passes near the player and rolls away), followed by 6–8
     bisection steps.
   - If no intercept exists before stopping, target `p_b(t_stop)` clamped to the
     field (no `MAX_LEAD_TIME` cap needed since free-ball physics is deterministic).

- **Pros**: Physically exact in both regimes.
- **Cons**: More math/code inside `stdlib.lua`, needs explicit no-intercept
  fallback policy for `ball_owner() ~= nil`.

### Option C: Adaptive pass speed for long passes (`stdlib.lua`)

Instead of fixed `PASS_SPEED = 17.0 m/s`, scale the requested kick speed with
pass distance (or target lead distance), staying within `max_kick_speed` (the
engine already caps requested speed to `kick_speed(shot_power)`).

- **Pros**: Solves the physical unreachability of long passes to fleeing
  teammates (such as the `t = 140 s` goal kick); keeps short passes gentle and
  long passes crisp.
- **Cons**: Needs tuning so long passes do not become uncontrollably fast or
  hard to explain.

### Option D: Expose player's own run speed to Lua (`ynwa-core` + `core.lua`)

Expose `player_speed(speed_rate)` for the current player (e.g. in `GAME_DATA` or
`context.me`, wrapped by an internal `my_max_speed()` in `core.lua`) and use it
in `chase_ball` instead of `AVG_PLAYER_SPEED`.

- **Pros**: Accurate intercept timing for fast (`speed_rate > 50`) and slow
  (`speed_rate < 50`) players.
- **Cons**: Expands engine-to-Lua contract; **does not solve the intercept-angle
  problem by itself** (for `speed_rate = 50`, `player_speed(50) == AVG_PLAYER_SPEED`).

### Option E: Gameplay-level levers (out of `stdlib.lua` math scope)

1. **Receiver adjustment**: during an in-flight pass (`team_has_ball`), the
   intended receiver currently runs blindly to `attack` position instead of
   adjusting toward the ball's path.
2. **Dribbling speed**: in `ynwa-core/src/systems/movement.rs`, ball carriers
   run at full `player_speed(speed_rate)` with no dribbling penalty, making
   stern chases physically impossible whenever chaser and carrier share the same
   `speed_rate`.

