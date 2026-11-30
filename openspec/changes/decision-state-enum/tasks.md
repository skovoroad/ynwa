# Tasks

## 1. Introduce `DecisionState` enum and migrate `ynwa-core`

- [ ] 1.1 Red: add unit tests in `ynwa-core` covering `DecisionState` initialization (`Idle` in `Setup(_)`, `Requested` in `Play`) and `PlayerState::current_decision()` across all 4 variants, plus exhaustive state-transition tests in `player_reaction_tests.rs` (all 4 variants untouched in `Setup(_)`; `Play` interval transitions to `Requested`), `ball_possession_tests.rs` (possession change -> `Requested`, unchanged when no change), `decision_system_tests.rs` (all 4 variants: `Idle` no-op, `Requested` -> `Pending`/`Idle`, `Pending`/`Active` `Run` arrival -> `Pending(Stop)` preserving `decision_reason`, non-arrived `Pending`/`Active` untouched), and `action_tests.rs` (`Pending(Stop/Run/Kick)` -> `Active(...)`, non-`Pending` untouched, `Active(Kick)` never re-kicks). Verify `cargo test -p ynwa-core` fails to compile/pass before implementation.
- [ ] 1.2 Green: define `DecisionState` (`Idle`, `Requested`, `Pending(Decision)`, `Active(Decision)`) in `ynwa-core/src/game.rs`, replace `current_decision`/`decision_processed`/`needs_decision` on `PlayerState` with `decision: DecisionState` + `current_decision(&self) -> Option<&Decision>`, and update `Game`, `PlayerReactionSystem`, `BallPossessionSystem`, `DecisionSystem`, `ActionSystem`, `ReplayDriver`, and existing `ynwa-core` tests. Verify `cargo test -p ynwa-core` passes completely.

## 2. Migrate `ynwa-football` and verify Setup transition & error preservation

- [ ] 2.1 Red: add unit tests in `ynwa-football/src/tests/game_manager_tests.rs` verifying that (a) `handle_event` (`Goal`, `Touchline`, `GoalLine`) resets players to `DecisionState::Idle` so same-tick `PlayerReactionSystem` + `DecisionSystem` do not preempt `assign_setup_decisions`, (b) `Setup("bogus")` and missing-region errors keep players in `DecisionState::Idle` and preserve `last_error` across `PlayerReactionSystem` + `DecisionSystem`, and (c) `Setup -> Play` transitions all ready players to `DecisionState::Requested`. Verify `cargo test -p ynwa-football` fails before updating `ynwa-football`.
- [ ] 2.2 Green: update `ynwa-football/src/game_manager.rs`, `ynwa-football/src/test_utils.rs`, and `ynwa-football` tests to use `DecisionState`. Verify `cargo test -p ynwa-football` (including `replay_reproduces_state_after_a_goal`) passes.

## 3. Migrate `ynwa-player`, `ynwa-script-tests`, and `ynwa-integration-testing`

- [ ] 3.1 Update `ynwa-player`, `ynwa-script-tests`, and `ynwa-integration-testing` to use `PlayerState::decision` / `PlayerState::current_decision()`. Verify `cargo test -p ynwa-player`, `cargo test -p ynwa-script-tests`, and `cargo test -p ynwa-integration-testing` (including `player_error_fails_the_run` and `replay`) all pass.

## 4. Workspace Verification

- [ ] 4.1 Run `cargo test --workspace`, `cargo clippy --workspace --all-targets`, and `cargo fmt --check` and confirm all tests pass with no warnings.

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Apply this change before `scripted-setup-decisions`, `floating-throw-in-handlers`, `floating-set-piece-taker-fallback`, `set-piece-defensive-clearance`, `reject-setup-kick-decisions`, and `set-piece-restart-stage`.

