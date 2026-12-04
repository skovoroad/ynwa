# Tasks

## 1. JournalEvent::PossessionContest Wire Contract and Replay

- [x] 1.1 Red: In `ynwa-core/src/tests/journal_tests.rs`, `codec_tests.rs`, and `replay_tests.rs`, add tests for `JournalEvent::PossessionContest` JSON Lines round-trip (both `previous_owner: Some(_)` and `None`) and for physics-only replay ignoring `PossessionContest` without changing `ball_state` or `player_states`; run `cargo test -p ynwa-core` and confirm compilation/tests fail.
- [x] 1.2 Green: Add `JournalPlayerRef { player_index, team, number }` and `JournalEvent::PossessionContest { previous_owner, candidates, winner }` in `ynwa-core/src/journal.rs`, handle `JournalEvent::PossessionContest { .. } => {}` in `ynwa-core/src/replay.rs`, and add the non-matching arm in `ynwa-integration-testing/src/compare.rs`; verify `cargo test -p ynwa-core --test` / `cargo test -p ynwa-core journal codec replay` passes.

## 2. Emit PossessionContest in BallPossessionSystem

- [x] 2.1 Red: In `ynwa-core/src/tests/ball_possession_tests.rs`, add tests verifying that (a) a defended tackle emits `PossessionContest` (`previous_owner: Some(owner)`, `winner: owner`) and no `PossessionChange`, (b) a won tackle emits `PossessionContest` immediately before `PossessionChange`, (c) a contested free-ball duel emits `PossessionContest` (`previous_owner: None`) immediately before `PossessionChange`, and (d) an uncontested free-ball pickup or teammates-only proximity emits no `PossessionContest`; run `cargo test -p ynwa-core ball_possession` and confirm the new tests fail.
- [x] 2.2 Green: Update `BallPossessionSystem::update` in `ynwa-core/src/systems/ball_possession.rs` to record `JournalEvent::PossessionContest` whenever `candidates.len() >= 2` (before the defended-tackle return and before `game.assign_possession`), and update any existing journal-count assertions on multi-candidate contests; verify `cargo test -p ynwa-core ball_possession` passes.

## 3. Display PossessionContest in ynwa-player Event Panel

- [x] 3.1 Red: In `ynwa-player/src/ui_tests.rs`, add unit tests for formatting `JournalEvent::PossessionContest` across defended tackle, won tackle, and contested loose-ball cases; run `cargo test -p ynwa-player` and confirm compilation/tests fail.
- [x] 3.2 Green: Add the `JournalEvent::PossessionContest` formatting arm in `ynwa-player/src/ui.rs`; verify `cargo test -p ynwa-player` passes.

## 4. Full Workspace Verification

- [x] 4.1 Run `cargo test`, `cargo clippy --all-targets`, and `cargo fmt --check` across the workspace and verify all tests pass with zero warnings.

