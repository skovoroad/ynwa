# Tasks

## 1. Directional Lead-Pass Actions in `stdlib.lua`

- [x] 1.1 Red: Add failing parameterized tests in `ynwa-script-tests/tests/stdlib_functions.rs` for `pass_ahead_to`, `pass_behind_to`, `pass_left_to`, and `pass_right_to` covering stationary lead math (`AVG_PLAYER_SPEED * t_est`, `speed == 17.0`, `"pass_<dir>_to_#<n>"`), ignoring teammate velocity when moving, `MAX_LEAD_TIME` cap, field-margin clamping, custom reason composition, unknown teammate error, and internal helper encapsulation (`pass_to_with_velocity == nil`). Verify they fail with `cargo test -p ynwa-script-tests`.
- [x] 1.2 Red: Add failing `Team::A`/`Team::B` symmetry tests in `ynwa-script-tests/tests/team_orientation.rs` for all four directional pass functions (`pass_ahead_to`, `pass_behind_to`, `pass_left_to`, `pass_right_to`). Verify they fail with `cargo test -p ynwa-script-tests`.
- [x] 1.3 Green: Extract internal `local function pass_to_with_velocity(number, vel, builtin_prefix, reason)` inside the `do ... end` block of `ynwa-scripts/preambles/stdlib.lua`, refactor `pass_to` to use it, and implement `pass_ahead_to`, `pass_behind_to`, `pass_left_to`, and `pass_right_to`. Verify all new and existing `pass_*` and symmetry tests pass with `cargo test -p ynwa-script-tests`.

## 2. Set-Piece Default Forward Lead (`kick off` and `goal kick`)

- [x] 2.1 Red: Add failing tests in `ynwa-script-tests/tests/stdlib_functions.rs` for `default_set_piece_kick` under `Restart("kick off")` and `Restart("goal kick")` (asserting forward lead and `"pass_ahead_to_#<n>"`, with and without custom reason) and under `Restart("corner")` / `Restart("throw in")` (asserting `"pass_to_#<n>"`). Verify the new `kick off` / `goal kick` tests fail with `cargo test -p ynwa-script-tests`.
- [x] 2.2 Red: Add failing tests in `ynwa-script-tests/tests/stdlib_functions.rs` for `default_goalkeeper_with_ball` under `Restart("goal kick")` and `Restart("kick off")` (asserting forward lead and `"pass_ahead_to_#<n>"`, with and without custom reason) while confirming `Play` and `Restart("corner")` keep `"pass_to_#<n>"`. Verify the new `goal kick` / `kick off` tests fail with `cargo test -p ynwa-script-tests`.
- [x] 2.3 Green: Update `default_set_piece_kick` and `default_goalkeeper_with_ball` in `ynwa-scripts/preambles/stdlib.lua` to call `pass_ahead_to` when `is_kick_off() or is_goal_kick()`, and `pass_to` otherwise. Verify all tests in `ynwa-script-tests` pass with `cargo test -p ynwa-script-tests`.

## 3. Integration Scenarios for Visual Verification

- [x] 3.1 Add paired `Team::A`/`Team::B` `Play` integration scenarios `directional_lead_pass_{ahead,behind,left,right}_team_{a,b}` under `ynwa-integration-testing/scenarios/` (stationary receiver sprinting in each cardinal direction, passer calling `pass_{ahead,behind,left,right}_to(2)` from beside the receiver's running line so the diagonal pass only connects with the runner because of the lead, asserting `KickOutcome` and `PossessionChange` to receiver). Verify all 8 scenarios pass with `cargo test -p ynwa-integration-testing` and emit `.jsonl` replays in `<home>/.ynwa/scenarios/`.
- [x] 3.2 Add paired `Team::A`/`Team::B` kick-off integration scenarios `directional_lead_pass_kick_off_team_{a,b}` under `ynwa-integration-testing/scenarios/` (default `kick off` restart via `default_set_piece_kick` with the teammate starting beside the taker so the diagonal pass only reaches the forward-running teammate because of the lead, asserting `DecisionAssigned` with `pass_ahead_to_#...`, `KickOutcome`, and `PossessionChange`). Verify both scenarios and existing `kick_off_kick_*` / `goal_kick_kick_*` scenarios pass with `cargo test -p ynwa-integration-testing`.

## 4. Documentation and Workspace Verification

- [x] 4.1 Update `context/user-docs/scripting_player.md` to document `pass_ahead_to`, `pass_behind_to`, `pass_left_to`, and `pass_right_to` alongside `pass_to`, and note the `kick off` / `goal kick` forward-lead behavior of default set-piece handlers.
- [x] 4.2 Run full workspace checks (`cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`) and verify zero failures and zero warnings.

