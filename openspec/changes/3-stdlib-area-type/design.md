# Design

## Context

See `proposal.md`. This change follows `2-stdlib-cleanup-for-dsl` and introduces the FootballScript `area` concept into `stdlib.lua` without runtime type tags (`_type`).

## Goals / Non-Goals

**Goals:**
- Represent grid regions and named rectangular zones as two plain untagged Lua tables with disjoint keys (`{from, to}` vs `{min_x, max_x, min_z, max_z}`).
- Provide `region(from, to)` and the 6 named zone getters (`opponent_penalty_area`, `own_penalty_area`, `left_half`, `right_half`, `own_half`, `opponent_half`).
- Provide `is_in_area(pos, area)` and unified `run_to(target, reason?)` / `kick_to(target, reason?)` accepting `position | area`.
- Remove legacy region/zone predicates and actions (`is_in_region`, `ball_is_in_region`, `is_in_opponent_penalty_area`, `is_in_left_half`, `is_in_right_half`, `run_to_position`, `run_to_region`, `run_to_opponent_penalty_area`, `kick_to_region`).

**Non-Goals:**
- Accepting `player` as the first argument of `is_in_area` (added in `4-stdlib-player-type`).
- `eq_area` equality helper (handled in `5-stdlib-equality-helpers`).
- Exposing `opponent_goal` or `own_goal` as `area` values (avoids confusion between `kick_to` at `PASS_SPEED` and `kick_to_opponent_goal` at `max_kick_speed`).

## Decisions

### 1. Disjoint-key dispatch (no `_type` tag)
All three target/area shapes have non-overlapping keys:
- `region`: `{ from = "A1", to = "B2" }` (checked via `target.from ~= nil`)
- named zone: `{ min_x, max_x, min_z, max_z }` (checked via `target.min_x ~= nil`)
- `position`: `{ x, y, z }` (fallback when neither `.from` nor `.min_x` is present)

An internal helper `region_bounds(r)` converts `{from, to}` to `{min_x, max_x, min_z, max_z}` using `GAME_DATA.field` square-cell geometry, shared by `is_in_area` and `kick_to`. The legacy internal helper `is_in_region_obj` (previously used only by `is_in_opponent_penalty_area`) is removed.

### 2. Half-pitch zone boundaries
- `left_half()`: `{ min_x = 0, max_x = W / 2, min_z = 0, max_z = L }`
- `right_half()`: `{ min_x = W / 2, max_x = W, min_z = 0, max_z = L }`
- `own_half()`: `{ min_x = 0, max_x = W, min_z = 0, max_z = L / 2 }`
- `opponent_half()`: `{ min_x = 0, max_x = W, min_z = L / 2, max_z = L }`

All 4 halves are constructed from `GAME_DATA.field` in Team Orientation, so Team B symmetry works automatically with `ball_position()` and `my_position()`.

### 3. `get_own_penalty_area()` in `core.lua`
Added as an `INTERNAL` Layer 1 wrapper mirroring `get_opponent_penalty_area()` (`penalty_area_a` for `"A"`, `penalty_area_b` for `"B"`), keeping raw `GAME_DATA.zones.*_a/b` access strictly inside `core.lua`.

### 4. Built-in `reason` strings for `run_to` and `kick_to`
Because named zones are plain untagged tables `{min_x, max_x, min_z, max_z}` with no name field, built-in reasons identify them by their metric center coordinates. Every variant passes its built-in string through `compose_reason(reason, builtin)`:
- `run_to(pos, reason?)` -> `string.format("run_to_position(%.1f,%.1f)", clamped.x, clamped.z)`
- `run_to(region(from, to), reason?)` -> `"run_to_region:" .. from .. "-" .. to`
- `run_to(zone, reason?)` -> `string.format("run_to_area(%.1f,%.1f)", center.x, center.z)`
- `kick_to(pos, reason?)` -> `string.format("kick_to_position(%.1f,%.1f)", clamped.x, clamped.z)`
- `kick_to(region(from, to), reason?)` -> `"kick_to_region:" .. from .. "-" .. to`
- `kick_to(zone, reason?)` -> `string.format("kick_to_area(%.1f,%.1f)", center.x, center.z)`

## Risks / Trade-offs

- **Boundary equality on `right_half()` / `opponent_half()` and outer pitch edges**: interior boundaries use half-open checks (`min_x <= pos.x < max_x`, `min_z <= pos.z < max_z`) so adjacent halves and grid regions partition the pitch without overlap (`x == W / 2` falls in `right_half`, unlike legacy `is_in_right_half` which used strict `>`; `z == L / 2` falls in `opponent_half`). At the outer pitch boundary (`max_x >= field.width` or `max_z >= field.length`), the upper comparison is inclusive (`pos.x <= max_x` / `pos.z <= max_z`) so points on the touchline or goal line (for example, corner kick positions at `x == W` or `z == L`) remain inside their containing zone or grid region.

## Test strategy

- **Zone getters & `is_in_area`** (`ynwa-script-tests`):
  - Parameterized tests for `is_in_area` with `region(from, to)` and all 6 zone getters (inside, outside, interior boundary `W / 2` and `L / 2`, outer pitch boundary `x == 0`, `x == W`, `z == 0`, `z == L`, and corner positions) plus `Team::A`/`Team::B` symmetry (traces to *Area membership via `is_in_area`*, *Team B symmetry for named zones and `is_in_area`*).
- **Unified `run_to`** (`ynwa-script-tests`):
  - Tests for `run_to(position)` (clamping + exact built-in and composed `reason`), `run_to(region(from, to))`, and `run_to(opponent_penalty_area())` (zone center + exact `run_to_area(...)` built-in and composed `reason`) + `Team::A`/`Team::B` symmetry (traces to *Unified `run_to` for `position`, grid `region`, and named zone*).
- **Unified `kick_to`** (`ynwa-script-tests`):
  - Tests for `kick_to(position)` (clamping + `PASS_SPEED` + exact `kick_to_position(...)` built-in and composed `reason`), `kick_to(region(from, to))` (metric center + `PASS_SPEED` + `kick_to_region:...` `reason`), `kick_to(opponent_penalty_area())` (zone center + `PASS_SPEED` + exact `kick_to_area(...)` built-in and composed `reason`), and `Team::A`/`Team::B` symmetry (traces to *Unified `kick_to` for `position`, grid `region`, and named zone*, *Pass strikes at a constant reference speed*).
- **Removed legacy functions** (`ynwa-script-tests`):
  - Assert all 9 removed functions evaluate to `nil` in team preamble scope.

