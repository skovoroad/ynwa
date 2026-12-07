## 1. Player constructors and overloaded `player | position` queries

- [x] 1.1 Red: add tests in `ynwa-script-tests` for `teammate`, `opponent` (including lazy construction for unknown numbers), `teammates` (self-exclusion, unsorted input order preservation, self-only and empty lists), `opponents` (unsorted input order preservation, empty list), and `player | position` overloads on `distance` (all 4 argument combinations), `is_in_area`, `count_teammates_around`, `count_opponents_around`, and `position_{ahead,behind,left,right}` (including invalid `side` / unknown number error); confirm they fail.
- [x] 1.2 Green: implement `player_position`, `to_position`, the 4 constructors, and the `player | position` overloads in `ynwa-scripts/preambles/stdlib.lua`; confirm new tests pass.

## 2. Unified predicates and `pass*_to(player)`

- [x] 2.1 Red: add tests in `ynwa-script-tests` for `is_free(player)` (including `is_free(opponent(n)) == false` when only `me` is within 5 m and 5.0 m boundary), `is_{ahead,behind,left,right}(player)` (both teammates and opponents, 0.5 m tolerance, unknown number error), and all 5 `pass_to` / `pass_{ahead,behind,left,right}_to` accepting `player` (Team B symmetry and error on opponent / unknown number); confirm they fail.
- [x] 2.2 Green: implement unified predicates, update `pass*_to`, `default_goalkeeper_with_ball`, and `default_set_piece_kick` in `ynwa-scripts/preambles/stdlib.lua`; confirm new tests pass.

## 3. Iterators (`each` and 8 `order_by_<key>_<dir>`)

- [x] 3.1 Red: add parameterized tests in `ynwa-script-tests` for `each(player_list)` and all 8 `order_by_<key>_<dir>(player_list)` iterators (teammates and opponents, asc/desc, tie-break stability, empty list, and `Team::A`/`Team::B` symmetry for `distance_to_opponent_goal` / `distance_to_own_goal`); confirm they fail.
- [x] 3.2 Green: update `each` and implement the 8 `order_by_<key>_<dir>` iterators in `ynwa-scripts/preambles/stdlib.lua`; confirm new tests pass.

## 4. Remove legacy player functions and migrate teams

- [x] 4.1 Red: replace tests for removed legacy functions (`teammate_position`, `opponent_position`, `teammate_numbers`, `opponent_numbers`, `is_teammate_*`, `is_opponent_*`, `order_by_distance_asc`) with assertions that they (and internal helpers `player_position`, `to_position`, `make_order_by`, `goal_center`) evaluate to `nil` in team preamble scope; confirm they fail.
- [x] 4.2 Green: remove those legacy functions from `ynwa-scripts/preambles/stdlib.lua` and migrate `teams/{arsenal,bournemouth,coventry,derby}/` (including removing `my_number` parameter from `derby`'s `forward_with_ball`).

## 5. Verification

- [x] 5.1 Run `cargo test`, `cargo clippy --all-targets`, and `cargo fmt --check`.

