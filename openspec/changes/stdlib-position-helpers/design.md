# Design

## Context

Team preambles and player scripts treat positions as opaque objects (Rule 5 of `scripting-and-protocols`: never read `.x`/`.y`/`.z` directly). `stdlib.lua` already provides opaque position sources (`my_position()`, `ball_position()`, `teammate_position(n)`, `opponent_position(n)`) and `kick_to_position(pos, speed, reason?)`, as well as internal `clamp_to_field(pos, margin)` and `compose_reason(custom, builtin)`. However, scripts cannot yet run to an opaque position or derive a shifted position relative to one. See `proposal.md` for motivation and `specs/scripting-and-protocols/spec.md` for exact behavioral contracts.

## Goals / Non-Goals

**Goals:**
- Provide `run_to_position(pos, reason?)` as a public action in `stdlib.lua`.
- Provide `position_ahead`, `position_behind`, `position_left`, and `position_right` as public queries in `stdlib.lua` matching existing directional predicate naming (`is_teammate_ahead/behind/left/right`).
- Clamp derived and run-target positions to `[0, field.width] x [0, field.length]` with zero margin so boundary positions (such as a ball on the touchline) remain reachable.
- Preserve strict opaque-position semantics and Team A / Team B perspective symmetry.

**Non-Goals:**
- `position_between` or region/zone-to-position getters (`own_goal_position`, `attack_position`, etc.) — deferred to a future change.
- Set-piece stage dispatch or Rust engine changes — handled in the separate `scripted-floating-set-pieces` change.

## Decisions

1. **Zero-margin field clamping (`clamp_to_field(pos, 0.0)`)**
   - *Decision*: Both `position_ahead/behind/left/right` and `run_to_position` clamp to `[0, field.width] x [0, field.length]` using margin `0.0`.
   - *Rationale*: Unlike `pass_to` (which uses `PASS_FIELD_MARGIN = 1.0` so a kicked ball does not roll out of bounds), a player running to `ball_position()` on a touchline throw-in must be able to reach `x = 0` or `x = field.width` (within the 0.5 m arrival threshold and 1.0 m possession radius). Clamping to `[0, W] x [0, L]` prevents off-pitch targets while allowing players to reach the touchline and goal line.

2. **Four named directional functions instead of a single `(dx, dz)` offset function**
   - *Decision*: Expose `position_ahead(pos, dist)`, `position_behind(pos, dist)`, `position_left(pos, dist)`, and `position_right(pos, dist)` rather than `offset_position(pos, dx, dz)`.
   - *Rationale*: Aligns with the future DSL philosophy (domain directions instead of signed axis coordinates) and mirrors the existing `is_teammate_ahead/behind/left/right` and `is_opponent_ahead/behind/left/right` naming. Composability (e.g., `position_ahead(position_right(ball_position(), 5), 10)`) handles diagonal offsets cleanly without exposing axes.

3. **Return shape `{x, y = 0, z}` for derived positions**
   - *Decision*: `position_ahead/behind/left/right` return `{x = clamped.x, y = 0, z = clamped.z}`.
   - *Rationale*: Matches `my_position()` and `ball_position()` so the returned table works identically with `run_to_position`, `kick_to_position`, `distance`, `count_teammates_around`, and `count_opponents_around`.

4. **Reason composition for `run_to_position`**
   - *Decision*: Use `compose_reason(reason, string.format("run_to_position(%.1f,%.1f)", clamped.x, clamped.z))` rather than verbatim replacement.
   - *Rationale*: Follows the `Stdlib actions accept a custom reason` requirement (`custom | builtin` when custom is provided), keeping built-in target coordinates greppable alongside custom tactical tags.

## Risks / Trade-offs

- **Negative `dist` arguments**: Passing a negative distance flips direction (e.g., `position_ahead(pos, -5)` behaves like `position_behind(pos, 5)`). This is harmless and avoids unnecessary runtime errors while clamping keeps results on the pitch.

## Test strategy

All new tests live in `ynwa-script-tests` using the existing deterministic mini-game harness (single `DecisionSystem` step, zero reaction delay):

- **`ynwa-script-tests/tests/stdlib_functions.rs`**:
  - `run_to_position` with interior position, no custom reason -> verifies `Decision::Run(Point(x, 0, z))` and built-in reason `"run_to_position(x,z)"` (traces to *Run to an opaque position with field clamping and reason composition*).
  - `run_to_position` with custom reason -> verifies `"custom | run_to_position(x,z)"` (traces to *Run to an opaque position with field clamping and reason composition* and *Stdlib actions accept a custom reason*).
  - `run_to_position` with out-of-bounds position (e.g. `x < 0` or `z > field.length`) -> verifies clamping to `[0, W] x [0, L]` with margin `0.0` (traces to *Run to an opaque position with field clamping and reason composition*).
  - Parameterized test over all four directional helpers (`position_ahead`, `position_behind`, `position_left`, `position_right`) on an interior point -> verifies exact `±Z` / `±X` shift and composition with `run_to_position` and `distance` (traces to *Directional position offsets in team orientation with field clamping*).
  - Boundary clamping test for all four directional helpers near each pitch edge (`z = L`, `z = 0`, `x = 0`, `x = W`) -> verifies clamping to `[0, W] x [0, L]` (traces to *Directional position offsets in team orientation with field clamping*).
- **`ynwa-script-tests/tests/team_orientation.rs`**:
  - Team A vs Team B symmetry test running identical scripts with `position_ahead`, `position_behind`, `position_left`, and `position_right` fed into `run_to_position` -> verifies Display Orientation targets are 180-degree opposite (traces to *Team B symmetry for directional position offsets and `run_to_position`*).

