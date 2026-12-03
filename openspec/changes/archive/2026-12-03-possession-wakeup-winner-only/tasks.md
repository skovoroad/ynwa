# Tasks

## 1. Winner-Only Wake-Up in `BallPossessionSystem`

- [x] 1.1 Red: Update existing assertions in `ynwa-core/src/tests/ball_possession_tests.rs` (free-ball pickup, tackle steal, tie-breaking) and add a test verifying that an already-`Requested` non-winner keeps `DecisionState::Requested` while `Idle`/`Active` non-winners remain unchanged when another player wins possession. Verify the updated/new tests fail with `cargo test -p ynwa-core ball_possession`.
- [x] 1.2 Green: Update `BallPossessionSystem::update` in `ynwa-core/src/systems/ball_possession.rs` to set `game.state.player_states[winner].decision = DecisionState::Requested` instead of looping over all players. Verify all `ball_possession` tests pass with `cargo test -p ynwa-core ball_possession`.

## 2. Workspace Regression Check

- [x] 2.1 Run the full workspace test suite (`cargo test`) and update any integration test that explicitly asserted global wake-up on possession change (tracing any update to the modified `core-simulation` scenario).
- [x] 2.2 Run `cargo test`, `cargo clippy --all-targets`, and `cargo fmt --check` and verify zero failures and zero warnings.

