# Tasks

## 1. Replace `last_possession_change_time` with `possession_cooldown_until` and split kick/tackle cooldowns

- [x] 1.1 In `ynwa-core/src/game.rs`, replace `BallState::last_possession_change_time: f32` with `BallState::possession_cooldown_until: f32` initialized to `0.0` in both `BallState::default()` and `GameBuilder::build()` (where the `-1.0` sentinel currently lives). Update `ynwa-core/src/tests/game_tests.rs` (if applicable) to assert initial `possession_cooldown_until == 0.0`.
- [x] 1.2 In `ynwa-core/src/systems/action.rs`, define `KICK_COOLDOWN = 0.2` s and set `game.state.ball_state.possession_cooldown_until = timestamp + KICK_COOLDOWN` on `Decision::Kick`. Update `ynwa-core/src/tests/action_tests.rs` to assert `possession_cooldown_until == kick_timestamp + 0.2`.
- [x] 1.3 In `ynwa-core/src/systems/ball_possession.rs`, replace `POSSESSION_COOLDOWN` with `TACKLE_COOLDOWN = 1.0` s, keep the existing `Setup(_)`/`Restart(_)` early return, guard on `timestamp < game.state.ball_state.possession_cooldown_until`, and set `possession_cooldown_until = timestamp + TACKLE_COOLDOWN` on possession changes (updating `Game::assign_possession` to set `possession_cooldown_until = timestamp + TACKLE_COOLDOWN` instead of `last_possession_change_time = timestamp`). Update existing cooldown tests in `ynwa-core/src/tests/ball_possession_tests.rs` to `possession_cooldown_until` and `1.0` s tackle cooldown.

## 2. Include owner in tackle contests with owner-favored tie-breaking and failed-tackle cooldown

- [x] 2.1 Red: add unit tests in `ynwa-core/src/tests/ball_possession_tests.rs` covering (a) owner with higher `tackle_rate` retaining possession against a weaker opponent at `temperature = 0.0`, (b) symmetric equal-`tackle_rate` tie retention for both a Team A owner and a Team B owner, (c) multi-opponent contest (`[owner, opp1, opp2]`), (d) probabilistic upset where a weaker challenger wins via `SequenceRngManager`, and (e) failed tackle at `t = 1.0` setting `possession_cooldown_until == 2.0` without emitting `PossessionChange` or changing `DecisionState`, blocking a stronger challenger at `t = 1.9` and allowing them to steal at `t = 2.01`. Verify `cargo test -p ynwa-core ball_possession` fails on the new tests.
- [x] 2.2 Green: in `ynwa-core/src/systems/ball_possession.rs`, when `possessed_by == Some(owner)` and nearby opponents are non-empty, include `owner` in ascending `player_index` order in the candidate list, update `select_winner` to break score ties in favor of `current_owner` (then lower `player_index`), and set `possession_cooldown_until = timestamp + TACKLE_COOLDOWN` whenever a contest runs (even when `new_possession == possessed_by`), keeping `ball_state.velocity` sync, `DecisionState::Requested`, and `PossessionChange` (emitted by `Game::assign_possession`) gated on `new_possession != possessed_by`. Update any existing `ball_possession_tests.rs` test that relied on automatic 1v1 steals despite lower challenger `tackle_rate` (such as `test_two_player_contest_does_not_bounce_after_change`). Verify `cargo test -p ynwa-core ball_possession` passes.

## 3. Exclude `possession_cooldown_until` from `ReplayDriver` and lockstep replay equivalence

- [x] 3.1 In `ynwa-core/src/replay.rs`, remove the `last_possession_change_time` assignments from `ReplayDriver::apply_event` (`PossessionChange` and `KickOutcome` arms).
- [x] 3.2 Remove `last_possession_change_time` / `possession_cooldown_until` assertions from lockstep replay helpers and tests in `ynwa-core/src/tests/replay_tests.rs`, `ynwa-football/src/test_utils.rs`, and `ynwa-integration-testing/tests/replay.rs`.
- [x] 3.3 Update `replay_reproduces_a_multi_player_ball_contest` in `ynwa-football/src/tests/serialization_tests.rs` with the re-derived expected possession-change count under `TACKLE_COOLDOWN = 1.0` s and owner-participating contests.

## 4. Integration scenarios

- [x] 4.1 Add scenario `tackle_no_bounce_back_team_a` (and mirror `tackle_no_bounce_back_team_b`): a stronger chaser (`tackle_rate = 100` vs carrier `10`) wins a head-on tackle, the run continues past the `PossessionChange` to a time stop, and `final_state.toml` asserts `ball.possessed_by` is still the chaser; verify `cargo test -p ynwa-integration-testing tackle_no_bounce_back` passes.
- [x] 4.2 Add scenario `carrier_retains_vs_weaker_chaser_team_a` (and mirror `carrier_retains_vs_weaker_chaser_team_b`): a carrier (`tackle_rate = 100`) is chased by a weaker opponent (`10`) that stays in contact, the run stops by time, and `final_state.toml` asserts `ball.possessed_by` is still the carrier; verify `cargo test -p ynwa-integration-testing carrier_retains_vs_weaker_chaser` passes.

## 5. Workspace Verification

- [x] 5.1 Run `cargo test --workspace`, `cargo clippy --workspace --all-targets`, and `cargo fmt --check` and confirm all tests (including `ynwa-integration-testing`) pass with no warnings.

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
