# Tasks

## 1. Uncontested Free-Ball Pickup Cooldown Behavior

- [ ] 1.1 Red: In `ynwa-core/src/tests/ball_possession_tests.rs`, add tests verifying that (a) an uncontested free-ball pickup (`candidates.len() == 1`) leaves `possession_cooldown_until` unchanged (including when an expired prior cooldown value is present), and (b) an opponent entering `<= 1.0` m shortly after an uncontested pickup immediately contests and wins possession, advancing `possession_cooldown_until` to `timestamp + 1.0`; run `cargo test -p ynwa-core ball_possession` and confirm the new tests fail.
- [ ] 1.2 Green: Update `ynwa-core/src/systems/ball_possession.rs` to set `possession_cooldown_until = timestamp + TACKLE_COOLDOWN` only when `candidates.len() >= 2`, and remove the redundant `possession_cooldown_until` assignment (and `TACKLE_COOLDOWN` import) from `Game::assign_possession` in `ynwa-core/src/game.rs`; update existing single-candidate free-ball pickup cooldown assertions in `ynwa-core/src/tests/ball_possession_tests.rs` to expect unchanged cooldown; verify `cargo test -p ynwa-core ball_possession` passes.

## 2. Full Workspace Verification

- [ ] 2.1 Run `cargo test`, `cargo clippy --all-targets`, and `cargo fmt --check` across the workspace and verify all tests pass with zero warnings.

