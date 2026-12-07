## 1. Remove `ball_owner_number()` and internalize `kick_to_position`

- [x] 1.1 Red: in `ynwa-script-tests`, replace the `ball_owner_number` tests (including `test_kick_if_ball_owner`) and public `kick_to_position` tests with assertions that both `ball_owner_number` and `kick_to_position` evaluate to `nil` in team preamble scope; confirm they fail.
- [x] 1.2 Green: delete `ball_owner_number()` and move `kick_to_position` to `local function kick_to_position` in the internal section of `ynwa-scripts/preambles/stdlib.lua`; confirm `cargo test -p ynwa-script-tests` passes.
- [x] 1.3 Migrate the 18 player scripts across the 10 integration scenarios that call `kick_to_position` to return an equivalent literal `{action = "kick", target = {x, z}, speed}` decision table (same target and speed), and confirm `cargo test -p ynwa-integration-testing` passes.

## 2. Add `is_among_closest_to_ball(count)`

- [x] 2.1 Red: add parameterized tests in `ynwa-script-tests` for `is_among_closest_to_ball(count)` covering `count = 1`, `count = 3`, equal-distance tie, and `count = 0`; confirm they fail.
- [x] 2.2 Green: implement `is_among_closest_to_ball(count)` in `ynwa-scripts/preambles/stdlib.lua` and confirm `cargo test -p ynwa-script-tests` passes.
- [x] 2.3 Update `teams/{arsenal,bournemouth,coventry,derby}/preamble.lua` to use `is_among_closest_to_ball(3)` and `is_among_closest_to_ball(1)`, removing local `am_i_top3_closest_to_ball` helpers and `coventry`'s `am_i_nearest_to_ball`.

## 3. Verification

- [x] 3.1 Run `cargo test`, `cargo clippy --all-targets`, and `cargo fmt --check`.

