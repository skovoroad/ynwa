# Tasks

## 1. `stage_reason` in `context.game`

- [ ] 1.1 Red: add unit tests in `ynwa-core` asserting `ScriptedDecisionMaker::build_context` serializes `game.stage_reason` as `"corner"` for `Setup("corner")` / `Restart("corner")` and `null` for `Play`; run `cargo test -p ynwa-core` and confirm they fail
- [ ] 1.2 Green: add `stage_reason` to `context.game` in `ynwa-core/src/systems/decision/scripted_decision_maker.rs`; run `cargo test -p ynwa-core` and confirm they pass

## 2. Set-piece predicates (`is_corner`, `is_throw_in`, `is_goal_kick`, `is_kick_off`)

- [ ] 2.1 Red: add tests in `ynwa-script-tests/tests/stdlib_functions.rs` verifying `is_corner()`, `is_throw_in()`, `is_goal_kick()`, and `is_kick_off()` each return `true` only for their own `stage_reason` and `false` for the others and for `Play`; run `cargo test -p ynwa-script-tests --test stdlib_functions` and confirm they fail
- [ ] 2.2 Green: add internal `stage_reason()` in `ynwa-scripts/preambles/core.lua` and the four public set-piece predicates in `ynwa-scripts/preambles/stdlib.lua`; run `cargo test -p ynwa-script-tests --test stdlib_functions` and confirm they pass

## 3. Half-pitch side predicates (`is_in_left_half`, `is_in_right_half`)

- [ ] 3.1 Red: add tests in `ynwa-script-tests/tests/stdlib_functions.rs` and `ynwa-script-tests/tests/team_orientation.rs` verifying `is_in_left_half(pos)` / `is_in_right_half(pos)` match `pos.x` against `field.width / 2`, and that the same physical corner reads as opposite sides for `Team::A` and `Team::B`; run `cargo test -p ynwa-script-tests` and confirm they fail
- [ ] 3.2 Green: implement `is_in_left_half(pos)` and `is_in_right_half(pos)` in `ynwa-scripts/preambles/stdlib.lua` using `GAME_DATA.field.width`; run `cargo test -p ynwa-script-tests` and confirm they pass

## 4. `kick_to_region(from, to, reason?)` and Team B Symmetry

- [ ] 4.1 Red: add tests in `ynwa-script-tests/tests/stdlib_functions.rs` and `ynwa-script-tests/tests/team_orientation.rs` verifying `kick_to_region(from, to, reason?)` computes the region's metric center, uses `speed = 17.0` m/s, composes built-in/custom reasons, and reflects 180 degrees for `Team::B`; run `cargo test -p ynwa-script-tests` and confirm they fail
- [ ] 4.2 Green: implement `kick_to_region(from, to, reason?)` in `ynwa-scripts/preambles/stdlib.lua` using `parse_notation`, `GAME_DATA.field`, `PASS_SPEED`, and `kick_to_position`, and remove the stale `assert(kick_to_region == nil, ...)` from `test_internal_and_removed_helpers_are_nil_in_player_scope` in `ynwa-script-tests/tests/stdlib_functions.rs`; run `cargo test -p ynwa-script-tests` and confirm they pass
- [ ] 4.3 Run full workspace verification (`cargo test`, `cargo clippy --workspace --all-targets`, `cargo fmt --check`) and confirm zero warnings or failures

## 5. User documentation

- [ ] 5.1 Update `context/user-docs/scripting_player.md`: add `is_corner()`, `is_throw_in()`, `is_goal_kick()`, `is_kick_off()`, `is_in_left_half(pos)`, and `is_in_right_half(pos)` to the condition checks table (3.3), and `kick_to_region(from, to, reason?)` to the decision-making functions table (3.4); also backfill the already-implemented public functions missing from the reference — `position_ahead(pos, dist)`, `position_behind(pos, dist)`, `position_left(pos, dist)`, `position_right(pos, dist)` in the queries table (3.2), and `run_to_position(pos, reason?)` and `default_set_piece_kick(reason?)` in the decision-making functions table (3.4)
