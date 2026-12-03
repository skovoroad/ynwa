# Tasks

## 1. System introspection and composition canary

- [ ] 1.1 In `ynwa-core/src/system.rs`, add `fn name(&self) -> &'static str` to the `System` trait with a default `{ std::any::type_name::<Self>() }`; verify `cargo build -p ynwa-core` compiles with no warnings.
- [ ] 1.2 In `ynwa-core/src/world.rs`, add `pub fn system_names(&self) -> Vec<&'static str>` returning each system's `name()` in insertion order; verify `cargo build -p ynwa-core` compiles with no warnings.
- [ ] 1.3 In `ynwa-football/src/tests/replay_tests.rs`, add a test that builds a replay world via `create_football_replay_world` and asserts `system_names()` equals `[type_name::<ReplaySetupBallPlacer>(), type_name::<ReplayDriver>(), type_name::<PhysicsSystem>()]`; verify `cargo test -p ynwa-football replay_world_system_composition` passes and the assertion fails if a fourth system is added.

## 2. Exclusion invariant documentation

- [ ] 2.1 In `ynwa-core/src/game.rs`, add a doc comment on `BallState::possession_cooldown_until` stating it is internal, consumed only by `BallPossessionSystem`, and MUST NOT be read by `PhysicsSystem`, `ReplaySetupBallPlacer`, or `ReplayDriver`; verify `cargo doc -p ynwa-core --no-deps` produces no warnings and `cargo clippy -p ynwa-core` is clean.

## 3. Shared equivalence helper

- [ ] 3.1 Add `ynwa-core/src/replay_equivalence.rs` exporting `pub fn assert_observably_equivalent(expected: &GameState, actual: &GameState)` with private `TOLERANCE = 1e-4` and `close`/`close_point`/`close_velocity` helpers, comparing exactly `elapsed_time`, `stage`, `restart_position`, `restart_team`, `team_stats`, `player_states[i].{position, velocity}`, and `ball_state.{position, velocity, possessed_by, last_possessing_team}`; add a unit test (identical states pass; one diverged field panics) and export the module from `ynwa-core/src/lib.rs`; verify `cargo test -p ynwa-core replay_equivalence` passes.
- [ ] 3.2 In `ynwa-football/src/test_utils.rs`, replace the body of `assert_equivalent` with a call to `ynwa_core::replay_equivalence::assert_observably_equivalent`; verify `cargo test -p ynwa-football lockstep replay` passes.
- [ ] 3.3 In `ynwa-integration-testing/tests/replay.rs`, replace the local `assert_equivalent` (and its `close*` helpers) with `ynwa_core::replay_equivalence::assert_observably_equivalent`; verify `cargo test -p ynwa-integration-testing` passes.

## 4. Workspace Verification

- [ ] 4.1 Run `cargo test --workspace`, `cargo clippy --workspace --all-targets`, and `cargo fmt --check`; confirm all tests (including `ynwa-integration-testing`) pass with no warnings.

## Workflow follow-up

- Apply this change only after `owner-tackle-contest` (it depends on the already-excluded `ball_state.possession_cooldown_until` field).
- Archive the change after the project's review requirements are satisfied.
