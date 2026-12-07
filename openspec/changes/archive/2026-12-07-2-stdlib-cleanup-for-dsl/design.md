# Design

## Context

See `proposal.md`. This change follows `1-simplify-handler-structure` and prepares `stdlib.lua` for the upcoming domain-type changes (`3-stdlib-area-type`, `4-stdlib-player-type`) by removing incompatible public functions and promoting the common closest-to-ball check into `stdlib.lua`.

## Goals / Non-Goals

**Goals:**
- Remove `ball_owner_number()` completely.
- Move `kick_to_position` into the internal `local` section of `stdlib.lua` above `pass_to_with_velocity`.
- Add `is_among_closest_to_ball(count)` to the public predicate section of `stdlib.lua` and adopt it in all 4 teams.

**Non-Goals:**
- Changing visibility of `my_team_name()` or `get_ball_owner_team()` in `core.lua`.
- Changing or removing `default_goalkeeper_with_ball`, `default_goalkeeper_cover_position`, `default_set_piece_kick`, or the 6 zero-argument predicates (`is_corner`, `is_throw_in`, `is_goal_kick`, `is_kick_off`, `is_ball_ahead`, `is_ball_behind`); they remain unchanged on the public FootballScript-compatible stdlib surface.
- Introducing `area`, `player`, or `player_list` types (changes 3 and 4).

## Decisions

### 1. Placement of `local function kick_to_position`
`pass_to_with_velocity`, `kick_to_region`, and `kick_to_opponent_goal` all call `kick_to_position`. Moving `local function kick_to_position(pos, speed, reason)` into the internal section of `stdlib.lua` (above `pass_to_with_velocity`) ensures both internal helpers and public actions can call it while keeping it `nil` in the team preamble scope.

### 2. Semantics of `is_among_closest_to_ball(count)`
```lua
function is_among_closest_to_ball(count)
    local ball = ball_position()
    return count_teammates_around(ball, distance(my_position(), ball)) < count
end
```
Using strict `<` in `count_teammates_around` preserves the exact tie-friendly behavior already used by all 4 teams (`count = 1` means no teammate is strictly closer; `count = 3` means fewer than 3 teammates are strictly closer; `count = 0` always returns `false`).

## Risks / Trade-offs

- The 4 remaining teams (`arsenal`, `bournemouth`, `coventry`, `derby`) do not call `ball_owner_number` or `kick_to_position`.
- Integration fixtures do call `kick_to_position`: 18 player scripts in 10 scenarios (`ball_control_lost_empty_sector_*`, `kick_off_after_goal_kick_*`, `kick_off_kick_*`, `throw_in_kick_*`). These scenarios test engine events (possession change, kick outcome, `ball_is_free` dispatch), not the stdlib API, so their scripts are migrated to an equivalent literal `{action = "kick", target = {x, z}, speed}` decision table with the same target and speed. This preserves the simulated trajectories and every assertion.

## Test strategy

- **Encapsulation / removal tests** (`ynwa-script-tests`):
  - Remove dedicated `ball_owner_number` tests (including `test_kick_if_ball_owner`) and public `kick_to_position` tests, and assert `ball_owner_number == nil` and `kick_to_position == nil` in team preamble scope (traces to *Layer 2 `stdlib.lua` utilities, actions, and `make_decision()` dispatch*).
- **`is_among_closest_to_ball` tests** (`ynwa-script-tests`):
  - Parameterized cases for `count = 1` (closest vs not closest), `count = 3` (2 closer -> `true`, 3 closer -> `false`), equal-distance tie -> `true`, and `count = 0` -> `false` (traces to *Loop-free pressing among the three closest teammates*).
- **Team regression** (`ynwa-integration-testing`): all 4 teams pass after replacing local `am_i_top3_closest_to_ball`, `coventry`'s `am_i_nearest_to_ball`, and `count_teammates_around(...) == 0` with `is_among_closest_to_ball(3)` / `is_among_closest_to_ball(1)`.
- **Fixture migration** (`ynwa-integration-testing`): the 18 player scripts that call `kick_to_position` return an equivalent literal kick decision instead, keeping the same target and speed so the scenarios still assert the same engine events.

