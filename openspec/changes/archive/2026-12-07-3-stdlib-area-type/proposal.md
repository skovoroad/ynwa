# Proposal

## Why

FootballScript treats grid regions (`region A1:B2`) and named pitch zones (`opponent_penalty_area`, `left_half`, etc.) under a single domain concept (`area`) used uniformly by `in`, `run_to`, and `kick_to`. Currently `stdlib.lua` exposes 2-argument region functions (`run_to_region(from, to)`, `kick_to_region(from, to)`, `is_in_region(from, to)`, `ball_is_in_region(from, to)`) and separate zone predicates (`is_in_opponent_penalty_area`, `is_in_left_half`, `is_in_right_half`), which cannot be targeted by FootballScript's single-argument `decision:` and `in` operator.

## What Changes

- Introduce two plain untagged Lua representations for the FootballScript `area` concept (disjoint keys, no `_type` tag):
  - Grid region constructor `region(from, to)` returning `{from = from, to = to}`.
  - Named rectangular zone getters returning `{min_x, max_x, min_z, max_z}` in team orientation: `opponent_penalty_area()`, `own_penalty_area()`, `left_half()`, `right_half()`, `own_half()`, `opponent_half()` (adding `get_own_penalty_area()` as an `INTERNAL` Layer 1 helper in `core.lua`).
- **BREAKING**: Add `is_in_area(pos, area)` (handling both grid regions via `.from` and rectangular zones via `.min_x`) and remove `is_in_region`, `ball_is_in_region`, `is_in_opponent_penalty_area`, `is_in_left_half`, and `is_in_right_half`.
- **BREAKING**: Replace `run_to_position`, `run_to_region`, and `run_to_opponent_penalty_area` with a single overloaded `run_to(target, reason?)` accepting `position | area` (dispatched by `.from` / `.min_x`).
- **BREAKING**: Replace `kick_to_region` with a symmetric overloaded `kick_to(target, reason?)` accepting `position | area` at `PASS_SPEED = 17.0` m/s (with field clamping for `position` and metric center for `area`).
- Migrate all 4 teams (`arsenal`, `bournemouth`, `coventry`, `derby`) and `ynwa-script-tests` to the new `area` API.

## Capabilities

### New Capabilities

### Modified Capabilities
- `scripting-and-protocols`:
  - Modify `Engine Preamble Layer Boundaries (Layers 1 and 2)` — add `get_own_penalty_area()` to `Layer 1 core.lua function catalog` (marked internal); update `Layer 2 stdlib.lua utilities, actions, and make_decision() dispatch` to replace the removed region/zone predicates and actions with `region`, the 6 zone getters, `is_in_area`, `run_to`, and `kick_to`; add scenarios for `is_in_area` (grid region and named zones, including Team B symmetry), `run_to` (`position`, grid region, named zone), and `kick_to` (`position`, grid region, named zone, including Team B symmetry).
  - Modify `Reference kick speed selection in stdlib.lua` — update `kick_to_region` reference to `kick_to`.

## Impact

- `ynwa-scripts/preambles/core.lua`
- `ynwa-scripts/preambles/stdlib.lua`
- `teams/{arsenal,bournemouth,coventry,derby}/`
- `ynwa-script-tests`
- `ynwa-integration-testing/scenarios/**` (fixture scripts using `run_to_position`)
- `context/user-docs/template/preamble.lua`
- `openspec/specs/scripting-and-protocols/spec.md`

