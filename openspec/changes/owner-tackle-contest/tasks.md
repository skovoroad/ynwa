# Tasks

## 1. Include owner in tackle contests with owner-favored tie-breaking

- [ ] 1.1 Red: add unit tests in `ynwa-core/src/tests/ball_possession_tests.rs` covering (a) owner with higher `tackle_rate` retaining possession against a weaker opponent at `temperature = 0.0`, (b) symmetric equal-`tackle_rate` tie retention for both a Team A owner and a Team B owner, (c) multi-opponent contest (`[owner, opp1, opp2]`), and (d) probabilistic upset where a weaker challenger wins via `SequenceRngManager`. Verify `cargo test -p ynwa-core ball_possession` fails on the new retention/tie tests.
- [ ] 1.2 Green: in `ynwa-core/src/systems/ball_possession.rs`, when `possessed_by == Some(owner)` and nearby opponents are non-empty, include `owner` in ascending `player_index` order in the candidate list and update `select_winner` to break score ties in favor of `current_owner` (then lower `player_index`). Update any existing `ball_possession_tests.rs` test that relied on automatic 1v1 steals despite lower challenger `tackle_rate` (such as `test_two_player_contest_does_not_bounce_after_change`). Verify `cargo test -p ynwa-core ball_possession` passes.

## 2. Activate cooldown on failed tackle attempts

- [ ] 2.1 Red: add a unit test in `ynwa-core/src/tests/ball_possession_tests.rs` where an owner defends possession at `t = 1.0`, asserting that `last_possession_change_time == 1.0`, no `PossessionChange` event is emitted, `needs_decision` stays `false`, a stronger opponent contesting at `t = 1.1` (< `0.2` s) is blocked by cooldown, and succeeds at `t = 1.21`. Verify the new test fails under `cargo test -p ynwa-core ball_possession`.
- [ ] 2.2 Green: in `ynwa-core/src/systems/ball_possession.rs`, update `game.state.ball_state.last_possession_change_time = timestamp` whenever a tackle contest runs (even when `new_possession == game.state.ball_state.possessed_by`), keeping `needs_decision` and `PossessionChange` gated on `new_possession != game.state.ball_state.possessed_by`. Verify `cargo test -p ynwa-core ball_possession` passes.

## 3. Workspace Verification

- [ ] 3.1 Run `cargo test --workspace`, `cargo clippy --workspace --all-targets`, and `cargo fmt --check` and confirm all tests (including `ynwa-integration-testing`) pass with no warnings.

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- This change modifies `Ball Possession Tackle Contest and Transition Side Effects` in `core-simulation/spec.md`, which is also modified by the in-flight `possessed-ball-velocity` change; if `possessed-ball-velocity` is synced/archived first, re-sync this delta against the updated main spec before archiving to preserve `ball_state.velocity` synchronization.

