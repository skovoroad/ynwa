# Tasks

## 1. Replace `last_possession_change_time` with `possession_cooldown_until` and split kick/tackle cooldowns

- [ ] 1.1 In `ynwa-core/src/game.rs`, replace `BallState::last_possession_change_time: f32` with `BallState::possession_cooldown_until: f32` initialized to `0.0` in both `BallState::default()` and `Game::with_stage`. Update `ynwa-core/src/tests/game_tests.rs` (if applicable) to assert initial `possession_cooldown_until == 0.0`.
- [ ] 1.2 In `ynwa-core/src/systems/action.rs`, define `KICK_COOLDOWN = 0.2` s and set `game.state.ball_state.possession_cooldown_until = timestamp + KICK_COOLDOWN` on `Decision::Kick`. Update `ynwa-core/src/tests/action_tests.rs` to assert `possession_cooldown_until == kick_timestamp + 0.2`.
- [ ] 1.3 In `ynwa-core/src/systems/ball_possession.rs`, replace `POSSESSION_COOLDOWN` with `TACKLE_COOLDOWN = 1.0` s, guard on `timestamp < game.state.ball_state.possession_cooldown_until`, and set `possession_cooldown_until = timestamp + TACKLE_COOLDOWN` on possession changes. Update existing cooldown tests in `ynwa-core/src/tests/ball_possession_tests.rs` to `possession_cooldown_until` and `1.0` s tackle cooldown.

## 2. Include owner in tackle contests with owner-favored tie-breaking and failed-tackle cooldown

- [ ] 2.1 Red: add unit tests in `ynwa-core/src/tests/ball_possession_tests.rs` covering (a) owner with higher `tackle_rate` retaining possession against a weaker opponent at `temperature = 0.0`, (b) symmetric equal-`tackle_rate` tie retention for both a Team A owner and a Team B owner, (c) multi-opponent contest (`[owner, opp1, opp2]`), (d) probabilistic upset where a weaker challenger wins via `SequenceRngManager`, and (e) failed tackle at `t = 1.0` setting `possession_cooldown_until == 2.0` without emitting `PossessionChange` or changing `DecisionState`, blocking a stronger challenger at `t = 1.9` and allowing them to steal at `t = 2.01`. Verify `cargo test -p ynwa-core ball_possession` fails on the new tests.
- [ ] 2.2 Green: in `ynwa-core/src/systems/ball_possession.rs`, when `possessed_by == Some(owner)` and nearby opponents are non-empty, include `owner` in ascending `player_index` order in the candidate list, update `select_winner` to break score ties in favor of `current_owner` (then lower `player_index`), and set `possession_cooldown_until = timestamp + TACKLE_COOLDOWN` whenever a contest runs (even when `new_possession == possessed_by`), keeping `ball_state.velocity` sync, `DecisionState::Requested`, and `PossessionChange` gated on `new_possession != possessed_by`. Update any existing `ball_possession_tests.rs` test that relied on automatic 1v1 steals despite lower challenger `tackle_rate` (such as `test_two_player_contest_does_not_bounce_after_change`). Verify `cargo test -p ynwa-core ball_possession` passes.

## 3. Exclude `possession_cooldown_until` from `ReplayDriver` and lockstep replay equivalence

- [ ] 3.1 In `ynwa-core/src/replay.rs`, remove the `last_possession_change_time` assignments from `ReplayDriver::apply_event` (`PossessionChange` and `KickOutcome` arms).
- [ ] 3.2 Remove `last_possession_change_time` / `possession_cooldown_until` assertions from lockstep replay helpers and tests in `ynwa-core/src/tests/replay_tests.rs`, `ynwa-football/src/test_utils.rs`, and `ynwa-integration-testing/tests/replay.rs`.
- [ ] 3.3 Update `replay_reproduces_a_multi_player_ball_contest` in `ynwa-football/src/tests/serialization_tests.rs` with the re-derived expected possession-change count under `TACKLE_COOLDOWN = 1.0` s and owner-participating contests.

## 4. Workspace Verification

- [ ] 4.1 Run `cargo test --workspace`, `cargo clippy --workspace --all-targets`, and `cargo fmt --check` and confirm all tests (including `ynwa-integration-testing`) pass with no warnings.

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
