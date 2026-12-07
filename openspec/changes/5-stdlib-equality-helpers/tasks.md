## 1. Typed equality helpers in `stdlib.lua`

- [ ] 1.1 Red: add parameterized tests in `ynwa-script-tests` for `eq_number`, `eq_position`, `eq_player`, `eq_player_list`, and `eq_area` covering exact equality, `EPSILON` boundaries (including each of `min_x`, `max_x`, `min_z`, `max_z` and named zone getters), inequality, order/length/duplicate sensitivity, empty lists, `region != zone` in both argument orders, and `EPSILON == nil` in team preamble scope; confirm they fail.
- [ ] 1.2 Green: add `local EPSILON = 1e-6` and implement `eq_number`, `eq_position`, `eq_player`, `eq_player_list`, and `eq_area` in `ynwa-scripts/preambles/stdlib.lua`; confirm `cargo test -p ynwa-script-tests` passes.

## 2. Verification

- [ ] 2.1 Run `cargo test`, `cargo clippy --all-targets`, and `cargo fmt --check`.

