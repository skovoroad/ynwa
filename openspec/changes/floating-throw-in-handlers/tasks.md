# Tasks

## 1. Fixed 8 Set-Piece Keys and Touchline Clamping (`ynwa-football`)

- [ ] 1.1 Red: update startup validation tests in `ynwa-football` to assert the 8 mandatory fixed `SET_PIECE_KEYS` (4 `own` with `on_ball`, 4 `opp` without `on_ball`) and removal of `"throw in ..."` keys, and add a test asserting `Touchline` clamps `restart_position` to `[0, W] x [0, L]`; run `cargo test -p ynwa-football` and confirm they fail.
- [ ] 1.2 Green: trim `SET_PIECE_KEYS` and `ON_BALL_REQUIRED_KEYS` in `ynwa-football/src/lib.rs` to the 8 fixed keys, clamp `Touchline` `restart_position` in `ynwa-football/src/game_manager.rs`, and update `ynwa-football/src/test_utils.rs` and `ynwa-football/src/tests/journal_integration_tests.rs` (assert the clamped `restart_position` in `touchline_records_reset_restart_and_stage`); run `cargo test -p ynwa-football` and confirm they pass.

## 2. Delegate `"throw in"` Setup Positioning to `DecisionSystem` (`ynwa-football`)

- [ ] 2.1 Red: add tests in `ynwa-football/src/tests/game_manager_tests.rs` verifying that `Setup("throw in")` pins the ball to `restart_position`, transitions `Idle -> DecisionState::Requested` (delegating to `DecisionSystem`), and transitions to `Play` once all players are ready; run `cargo test -p ynwa-football` and confirm they fail.
- [ ] 2.2 Green: update `FootballGameManager` in `ynwa-football/src/game_manager.rs` to remove `"throw in"` tactical key resolution and transition `Idle -> DecisionState::Requested` for floating set pieces; run `cargo test -p ynwa-football` and confirm they pass.

## 3. Update Teams, Template, and Scenario Configs

- [ ] 3.1 Remove `"throw in ..."` keys from all `tactical.toml` files under `teams/`, `context/user-docs/template/`, `ynwa-script-tests/scenarios/`, and `ynwa-integration-testing/scenarios/`, and add explicit `team_has_set_piece` (sending the closest teammate to `ball_position()`) and `opponent_has_set_piece` handlers to `teams/*/preamble.lua`, `context/user-docs/template/preamble.lua`, and `ynwa-integration-testing/scenarios/throw_in_*/teams/*/preamble.lua`. Verify `cargo test -p ynwa-integration-testing` and `cargo test -p ynwa-script-tests` pass.

## 4. Workspace Verification

- [ ] 4.1 Run `cargo test --workspace`, `cargo clippy --workspace --all-targets`, and `cargo fmt --check` and confirm all tests pass with no warnings.

## Workflow follow-up

- `scripted-setup-decisions` (prerequisite) is already archived, so this change can be applied.
- Archive the change after the project's review requirements are satisfied.

