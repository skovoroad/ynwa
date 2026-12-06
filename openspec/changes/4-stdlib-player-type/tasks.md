## 1. Player constructors and overloaded `player | position` queries

- [ ] 1.1 Red: add tests in `ynwa-script-tests` for `teammate`, `opponent`, `teammates` (including self-exclusion on explicit lists), `opponents`, and `player | position` overloads on `distance`, `is_in_area`, `count_teammates_around`, `count_opponents_around`, and `position_{ahead,behind,left,right}`; confirm they fail.
- [ ] 1.2 Green: implement `player_position`, `to_position`, the 4 constructors, and the `player | position` overloads in `ynwa-scripts/preambles/stdlib.lua`; confirm new tests pass.

## 2. Unified predicates and `pass*_to(player)`

- [ ] 2.1 Red: add tests in `ynwa-script-tests` for `is_free(player)`, `is_{ahead,behind,left,right}(player)` (both teammates and opponents, unknown number error), and `pass_to` / `pass_{ahead,behind,left,right}_to` accepting `player` (error on opponent); confirm they fail.
- [ ] 2.2 Green: implement unified predicates, update `pass*_to`, `default_goalkeeper_with_ball`, and `default_set_piece_kick` in `ynwa-scripts/preambles/stdlib.lua`; confirm new tests pass.

## 3. Iterators (`each` and 8 `order_by_<key>_<dir>`)

- [ ] 3.1 Red: add parameterized tests in `ynwa-script-tests` for `each(player_list)` and all 8 `order_by_<key>_<dir>(player_list)` iterators (teammates and opponents, asc/desc, tie-break stability, empty list); confirm they fail.
- [ ] 3.2 Green: update `each` and implement the 8 `order_by_<key>_<dir>` iterators in `ynwa-scripts/preambles/stdlib.lua`; confirm new tests pass.

## 4. Remove legacy player functions and migrate teams

- [ ] 4.1 Red: replace tests for removed legacy functions (`teammate_position`, `opponent_position`, `teammate_numbers`, `opponent_numbers`, `is_teammate_*`, `is_opponent_*`, `order_by_distance_asc`) with assertions that they evaluate to `nil` in team preamble scope; confirm they fail.
- [ ] 4.2 Green: remove those legacy functions from `ynwa-scripts/preambles/stdlib.lua` and migrate `teams/{arsenal,bournemouth,coventry,derby}/` (including removing `my_number` parameter from `derby`'s `forward_with_ball`).

## 5. Verification

- [ ] 5.1 Run `cargo test`, `cargo clippy --all-targets`, and `cargo fmt --check`.

