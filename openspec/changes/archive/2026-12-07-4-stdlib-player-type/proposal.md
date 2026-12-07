# Proposal

## Why

Currently `stdlib.lua` represents players as bare squad numbers and duplicates every predicate and query across sides (`is_teammate_*` / `is_opponent_*`, `teammate_position` / `opponent_position`), while `order_by_distance_asc` only works on teammate numbers. FootballScript operates on typed `player` and `player_list` values with unified predicates, overloaded `player | position` queries, and 8 `order by` iterators across both teammates and opponents.

## What Changes

- Introduce plain untagged Lua representations and constructors for `player` (`{side = "teammate" | "opponent", number = n}`) and `player_list` (Lua array of `player`):
  - `teammate(n)`, `opponent(n)`
  - `teammates(numbers?)` (always excludes the current player, both when `numbers` is omitted and when an explicit list is passed), `opponents(numbers?)`
- Overload `distance`, `is_in_area`, `count_teammates_around`, `count_opponents_around`, and `position_{ahead,behind,left,right}` to accept `player | position` via an internal `to_position` helper (`v.side ~= nil`).
- **BREAKING**: Collapse `is_teammate_free` / `is_opponent_free` into `is_free(player)` and `is_teammate_{ahead,behind,left,right}` / `is_opponent_{ahead,behind,left,right}` into `is_{ahead,behind,left,right}(player)`. Remove `teammate_position`, `opponent_position`, `teammate_numbers`, and `opponent_numbers`.
- **BREAKING**: Update `pass_to` and `pass_{ahead,behind,left,right}_to` to accept a `player` argument instead of a bare number.
- **BREAKING**: Update `each(player_list)` to iterate over `player_list` and replace `order_by_distance_asc` with 8 stable iterators `order_by_<key>_<dir>(player_list)` for `distance_to_me`, `distance_to_ball`, `distance_to_opponent_goal`, and `distance_to_own_goal` in both `asc` and `desc` directions (supporting both teammates and opponents).
- Migrate all 4 teams (`arsenal`, `bournemouth`, `coventry`, `derby` — simplifying `forward_with_ball` without `my_number`), `ynwa-script-tests`, and `ynwa-integration-testing/scenarios/**` (the `pass*_to(player)` break updates every scenario script that passes a bare number).

## Capabilities

### New Capabilities

### Modified Capabilities
- `scripting-and-protocols`:
  - Modify `Engine Preamble Layer Boundaries (Layers 1 and 2)` — replace bare-number player queries, side-split predicates, and `pass*_to(number)` scenarios with `player`/`player_list` constructors, unified `is_free` / `is_{ahead,behind,left,right}`, overloaded `player | position` queries, and `pass*_to(player)` scenarios; add a scenario verifying that `teammates(...)` excludes the current player even in explicit lists.
  - Modify `Reference kick speed selection in stdlib.lua` — update `pass_to(number)` / `pass_{ahead,behind,left,right}_to(number)` scenario references to `teammate(n)`.
  - Modify `Bounded Loop Iterators in stdlib.lua` — update `each` for `player_list` and replace `order_by_distance_asc` scenarios with scenarios covering all 8 `order_by_<key>_<dir>` iterators (stable tie-breaking, ascending/descending, teammates and opponents).
  - Modify `Team and Player Script Authoring Rules (Layers 3 and 4)` — update loop authoring scenario to reference `teammates(...)` / `opponents(...)` and the `order_by_*` iterators.

## Impact

- `ynwa-scripts/preambles/stdlib.lua`
- `teams/{arsenal,bournemouth,coventry,derby}/`
- `ynwa-script-tests`
- `ynwa-integration-testing/scenarios/**`
- `openspec/specs/scripting-and-protocols/spec.md`

