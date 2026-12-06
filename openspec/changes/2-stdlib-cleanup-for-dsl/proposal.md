# Proposal

## Why

Before introducing FootballScript domain types (`area`, `player`, `player_list`) into `stdlib.lua`, several small incompatible or missing stdlib items need to be cleaned up: `ball_owner_number()` returns `nil` (violating FootballScript's non-nullable design), `kick_to_position(pos, speed, reason?)` exposes two required arguments contrary to the single-argument `decision:` rule, and the repeated closest-to-ball expression across all teams belongs in `stdlib.lua` as `is_among_closest_to_ball(count)`.

## What Changes

- **BREAKING**: Remove `ball_owner_number()` from `ynwa-scripts/preambles/stdlib.lua`, `ynwa-script-tests`, and the spec (no replacement needed after removal of `hydrogen` and `deepseekv4`).
- **BREAKING**: Make `kick_to_position` a `local` internal helper inside `stdlib.lua`'s `do ... end` block so it cannot be called from team or player scripts.
- Add `is_among_closest_to_ball(count)` to the public `stdlib.lua` API (`count_teammates_around(ball_position(), distance(my_position(), ball_position())) < count`) with co-located tests in `ynwa-script-tests`, and adopt it in `teams/{arsenal,bournemouth,coventry,derby}/preamble.lua`.
- Explicitly document `default_goalkeeper_with_ball`, `default_goalkeeper_cover_position`, `default_set_piece_kick` and the 6 zero-argument predicates (`is_corner`, `is_throw_in`, `is_goal_kick`, `is_kick_off`, `is_ball_ahead`, `is_ball_behind`) as part of the target FootballScript-compatible stdlib surface. (`my_team_name()` and `get_ball_owner_team()` visibility in `core.lua` remains unchanged.)

## Capabilities

### New Capabilities

### Modified Capabilities
- `scripting-and-protocols`:
  - Modify `Engine Preamble Layer Boundaries (Layers 1 and 2)` — remove the `Ball owner number` and `Kick to an opaque position` public scenarios, list `kick_to_position` among internal `local` helpers, and add a scenario for `is_among_closest_to_ball(count)` (replacing the ad-hoc `Loop-free pressing among the three closest teammates` expression with the stdlib helper).

## Impact

- `ynwa-scripts/preambles/stdlib.lua`
- `teams/{arsenal,bournemouth,coventry,derby}/preamble.lua`
- `ynwa-script-tests/tests/stdlib_functions.rs`
- `openspec/specs/scripting-and-protocols/spec.md`

