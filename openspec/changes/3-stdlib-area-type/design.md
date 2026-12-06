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

An internal helper `region_bounds(r)` converts `{from, to}` to `{min_x, max_x, min_z, max_z}` using `GAME_DATA.field` square-cell geometry, shared by `is_in_area` and `kick_to`.

### 2. Half-pitch zone boundaries
- `left_half()`: `{ min_x = 0, max_x = W / 2, min_z = 0, max_z = L }`
- `right_half()`: `{ min_x = W / 2, max_x = W, min_z = 0, max_z = L }`
- `own_half()`: `{ min_x = 0, max_x = W, min_z = 0, max_z = L / 2 }`
- `opponent_half()`: `{ min_x = 0, max_x = W, min_z = L / 2, max_z = L }`

All 4 halves are constructed from `GAME_DATA.field` in Team Orientation, so Team B symmetry works automatically with `ball_position()` and `my_position()`.

### 3. `get_own_penalty_area()` in `core.lua`
Added as an `INTERNAL` Layer 1 wrapper mirroring `get_opponent_penalty_area()` (`penalty_area_a` for `"A"`, `penalty_area_b` for `"B"`), keeping raw `GAME_DATA.zones.*_a/b` access strictly inside `core.lua`.

## Risks / Trade-offs

- **Boundary equality on `right_half()` / `opponent_half()`**: standard half-open check `min_x <= x < max_x` means `x == W / 2` falls in `right_half` (unlike legacy `is_in_right_half` which used strict `>`), and a point exactly on the touchline `x == W` or goal line `z == L` would be excluded unless boundary clamping or `<=` on outer pitch edges is considered. Decision: keep consistent half-open `min_x <= pos.x < max_x and min_z <= pos.z < max_z` matching `is_in_region_obj`, and cover exact midline/boundary behavior explicitly in tests.

## Test strategy

- **Zone getters & `is_in_area`** (`ynwa-script-tests`):
  - Parameterized tests for `is_in_area` with `region(from, to)` and all 6 zone getters (inside, outside, boundary) plus `Team::A`/`Team::B` symmetry (traces to *Area membership via `is_in_area`*, *Team B symmetry for named zones and `is_in_area`*).
- **Unified `run_to`** (`ynwa-script-tests`):
  - Tests for `run_to(position)` (including clamping and reason composition), `run_to(region(from, to))`, and `run_to(opponent_penalty_area())` + `Team::A`/`Team::B` symmetry (traces to *Unified `run_to` for `position`, grid `region`, and named zone*).
- **Unified `kick_to`** (`ynwa-script-tests`):
  - Tests for `kick_to(position)` (clamping + `PASS_SPEED`), `kick_to(region(from, to))` (metric center + `PASS_SPEED`), `kick_to(opponent_penalty_area())` (zone center + `PASS_SPEED`), and `Team::A`/`Team::B` symmetry (traces to *Unified `kick_to` for `position`, grid `region`, and named zone*, *Pass and `kick_to` strike at a constant reference speed*).
- **Removed legacy functions** (`ynwa-script-tests`):
  - Assert all 9 removed functions evaluate to `nil` in team preamble scope.

