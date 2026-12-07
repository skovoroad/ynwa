## 1. Layer 1 helper and zone getters

- [x] 1.1 Red: add tests in `ynwa-script-tests` for `region(from, to)`, all 6 zone getters (`opponent_penalty_area`, `own_penalty_area`, `left_half`, `right_half`, `own_half`, `opponent_half`), and `is_in_area(pos, area)` including interior midlines (`W / 2`, `L / 2`), outer pitch boundaries (`x == 0`, `x == W`, `z == 0`, `z == L`, corners), and Team B symmetry; confirm they fail.
- [x] 1.2 Green: add `get_own_penalty_area()` (INTERNAL) in `ynwa-scripts/preambles/core.lua` and implement `region_bounds` (internal local), `region`, the 6 zone getters, and `is_in_area` in `ynwa-scripts/preambles/stdlib.lua`; confirm new tests pass.

## 2. Unified `run_to` and `kick_to`

- [x] 2.1 Red: add tests in `ynwa-script-tests` for `run_to(position | region | zone, reason?)` and `kick_to(position | region | zone, reason?)` (including clamping, `PASS_SPEED = 17.0`, exact built-in and composed `reason` strings for all 3 target kinds, and Team B symmetry); confirm they fail.
- [x] 2.2 Green: implement `run_to` and `kick_to` in `ynwa-scripts/preambles/stdlib.lua` and confirm new tests pass.

## 3. Remove legacy region/zone functions and migrate teams

- [x] 3.1 Red: replace tests for removed functions (`is_in_region`, `ball_is_in_region`, `is_in_opponent_penalty_area`, `is_in_left_half`, `is_in_right_half`, `run_to_position`, `run_to_region`, `run_to_opponent_penalty_area`, `kick_to_region`) with assertions that they (and `region_bounds`) evaluate to `nil` in team preamble scope; confirm they fail.
- [x] 3.2 Green: remove those 9 public functions and the unused internal `is_in_region_obj` helper from `ynwa-scripts/preambles/stdlib.lua` and migrate `teams/{arsenal,bournemouth,coventry,derby}/` to `region`, zone getters, `is_in_area`, `run_to`, and `kick_to`.

## 4. Verification

- [x] 4.1 Run `cargo test`, `cargo clippy --all-targets`, and `cargo fmt --check`.

