# Tasks

## 1. `stage_reason` in `context.game` and `is_corner()`

- [ ] 1.1 Red: add unit tests in `ynwa-core` asserting `ScriptedDecisionMaker::build_context` serializes `game.stage_reason` as `"corner"` for `Setup("corner")` / `Restart("corner")` and `null` for `Play`; run `cargo test -p ynwa-core` and confirm they fail
- [ ] 1.2 Green: add `stage_reason` to `context.game` in `ynwa-core/src/systems/decision/scripted_decision_maker.rs`; run `cargo test -p ynwa-core` and confirm they pass
- [ ] 1.3 Red: add tests in `ynwa-script-tests/tests/stdlib_functions.rs` verifying `is_corner()` returns `true` for `"corner"` and `false` for `"throw in"`, `"kick off"`, `"goal kick"`, and `Play`; run `cargo test -p ynwa-script-tests --test stdlib_functions` and confirm they fail
- [ ] 1.4 Green: add internal `stage_reason()` in `ynwa-scripts/preambles/core.lua` and public `is_corner()` in `ynwa-scripts/preambles/stdlib.lua`; run `cargo test -p ynwa-script-tests --test stdlib_functions` and confirm they pass

## 2. `kick_to_region(from, to, reason?)` and Team B Symmetry

- [ ] 2.1 Red: add tests in `ynwa-script-tests/tests/stdlib_functions.rs` and `ynwa-script-tests/tests/team_orientation.rs` verifying `kick_to_region(from, to, reason?)` computes the region's metric center, uses `speed = 17.0` m/s, composes built-in/custom reasons, and reflects 180 degrees for `Team::B`; run `cargo test -p ynwa-script-tests` and confirm they fail
- [ ] 2.2 Green: implement `kick_to_region(from, to, reason?)` in `ynwa-scripts/preambles/stdlib.lua` using `parse_notation`, `GAME_DATA.field`, `PASS_SPEED`, and `kick_to_position`, and remove the stale `assert(kick_to_region == nil, ...)` from `test_internal_and_removed_helpers_are_nil_in_player_scope` in `ynwa-script-tests/tests/stdlib_functions.rs`; run `cargo test -p ynwa-script-tests` and confirm they pass
- [ ] 2.3 Run full workspace verification (`cargo test`, `cargo clippy --workspace --all-targets`, `cargo fmt --check`) and confirm zero warnings or failures

