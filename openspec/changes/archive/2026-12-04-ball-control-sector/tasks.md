# Tasks

## 1. Pure Tactical Ball Control in `ynwa-core`

- [x] 1.1 Red: Stub `pub fn ball_control_team(game: &Game) -> Option<Team>` (with `todo!()`) and its constants (`BALL_CONTROL_MIN_SPEED = 1.0`, `BALL_CONTROL_REFERENCE_ACCURACY = 50`, `BALL_CONTROL_EXTRA_REACH_METERS = 5.0`) in `ynwa-core/src/ball_control.rs` (exported from `ynwa-core/src/lib.rs`), and add parameterized unit tests in `ynwa-core/src/tests/ball_control_tests.rs` covering possessed ball, stopped/neutral free ball, `max_kick_deviation(50)` angular boundaries, `L_stop + 5.0` m reach boundaries, behind-ball exclusion, opponent-in-sector non-cancellation vs. opponent-only/empty sector, and diagonal/`Team::B` symmetry. Verify they fail with `cargo test -p ynwa-core ball_control`.
- [x] 1.2 Green: Implement `ball_control_team` in `ynwa-core/src/ball_control.rs` using `max_kick_deviation(BALL_CONTROL_REFERENCE_ACCURACY)` and squared-distance / squared-cosine sector checks over `last_possessing_team` players (no `sqrt`/`acos` inside the loop). Verify all `ball_control` tests pass with `cargo test -p ynwa-core ball_control`.

## 2. Wire `context.ball.owner_team` in `ScriptedDecisionMaker`

- [x] 2.1 Red: Update `test_ball_owner_team_in_context` in `ynwa-core/src/systems/decision/scripted_decision_maker.rs` to assert `owner_team` for a possessed ball (`"A"`/`"B"`), a moving pass with a teammate inside the forward sector (`"A"`), and a stopped or empty-sector free ball (`"None"` while `last_possessing_team == Some(Team::A)`). Verify the new free-ball assertions fail with `cargo test -p ynwa-core test_ball_owner_team_in_context`.
- [x] 2.2 Green: Update `ScriptedDecisionMaker::build_context` in `ynwa-core/src/systems/decision/scripted_decision_maker.rs` to populate `context.ball.owner_team` from `ball_control_team(game)`. Verify `cargo test -p ynwa-core test_ball_owner_team_in_context` passes.

## 3. Integration Scenarios for Visual Verification

- [x] 3.1 Add paired `Team::A`/`Team::B` integration scenarios `ball_control_retained_pass_team_{a,b}` under `ynwa-integration-testing/scenarios/` (pass toward teammate 2 in sector, observer teammate 3 wakes up in flight and dispatches `team_has_ball`, teammate 2 receives the ball). Verify both pass with `cargo test -p ynwa-integration-testing` and emit `.jsonl` replays in `<home>/.ynwa/scenarios/`.
- [x] 3.2 Add paired `Team::A`/`Team::B` integration scenarios `ball_control_lost_empty_sector_team_{a,b}` under `ynwa-integration-testing/scenarios/` (kick into empty space with no teammate in sector; players of both teams wake up while the ball rolls and dispatch `ball_is_free`). Verify both pass with `cargo test -p ynwa-integration-testing` and emit `.jsonl` replays in `<home>/.ynwa/scenarios/`.

## 4. Documentation and Workspace Regression Verification

- [x] 4.1 Run `cargo test` across the full workspace and update any existing script/integration test whose fixture relied on a stationary free ball reporting `owner_team = "A"/"B"` (tracing any update to the modified `scripting-and-protocols` scenario).
- [x] 4.2 Update `context/user-docs/scripting_player.md` to explain tactical ball control (possessed ball, stopped free ball -> `ball_is_free`, moving free ball -> at least one passing-team player ahead in the forward sector defined by `max_kick_deviation(50)` and `L_stop + 5 m`).
- [x] 4.3 Run `cargo test`, `cargo clippy --all-targets`, and `cargo fmt --check` and verify zero failures and zero warnings.
