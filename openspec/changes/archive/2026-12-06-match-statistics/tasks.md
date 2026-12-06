# Tasks

## 1. Ball control interval journaling

- [x] 1.1 Write failing tests in `ynwa-football/src/tests/game_manager_tests.rs` for the seven control-interval scenarios (loose kick records loss, physical pickup records achievement, controlled pass no loss, controlled-pass reception no achievement, tackle records loss+achievement, revival no achievement, stoppage closes); run and confirm red
- [x] 1.2 Add `BallControlEvent { Achieved, Lost }` and a `FOOTBALL_STAT_EVENT_KIND` constant in `ynwa-football`, record the `External` pair from `FootballGameManager` (track `prev_control: Option<Team>`, gate `Achieved` on `possessed_by`, emit `Lost` on `StageChange` into `Setup`), and confirm the seven tests are green

## 2. Statistics derivation

- [x] 2.1 Write failing tests in `ynwa-football/src/tests/statistics_tests.rs` for control intervals, free-ball exclusion, duplicate event idempotency, shot/pass classification, accurate vs inaccurate pass, and tackle attribution; run and confirm red
- [x] 2.2 Implement `compute_match_stats(journal, now)` plus the per-team `MatchStats` struct in `ynwa-football/src/statistics.rs` and confirm the tests are green
- [x] 2.3 Implement the footer-materialization helper (`apply_match_stats_to_state`) and a failing-then-green test asserting the six `team_stats` keys are written with final values

## 3. Footer persistence in callers

- [x] 3.1 Write a failing integration test (or extend an existing record test) asserting a finalized recording's footer `team_stats` contains the six statistics keys; run and confirm red
- [x] 3.2 In `ynwa-player` `run_record` and `ynwa-simulator` runner, compute stats from the collected journal and materialize them into `team_stats` immediately before `finish_journal()`; confirm the integration test is green

## 4. UI display

- [x] 4.1 Write failing `ynwa-player/ui_tests.rs` for the stats panel rendering possession %, shots, passes, pass accuracy, tackles, and tackle success with zero-denominator handling; run and confirm red
- [x] 4.2 Implement the stats block in `ui.rs` (live via incremental accumulator, replay via the same accumulator over the journal slice) and confirm the UI tests are green
- [x] 4.3 Confirm `cargo test --workspace`, `cargo clippy --workspace`, and `cargo fmt --check` pass with no warnings

## 5. Tactical-control possession intervals

- [x] 5.1 Update `ynwa-football/src/tests/game_manager_tests.rs` so tactical revival without a touch records `Achieved` and restart possession opens an interval closed by an uncontrolled kick; run and confirm red
- [x] 5.2 Sample `ball_control_team` in the `Play` and `Restart` branches and record transitions without the `possessed_by` gate; confirm the tests are green
- [x] 5.3 Extend `ynwa-integration-testing` `[[expect.journal]]` with `ball_control_event` (DTO, matcher, tests) and add the restart achievement to the exact-journal set-piece scenarios; confirm `cargo test -p ynwa-integration-testing` is green
- [x] 5.4 Confirm `cargo test --workspace`, `cargo clippy --workspace`, and `cargo fmt --check` pass with no warnings

## 6. Dribbles

- [x] 6.1 Extend `ynwa-football/src/tests/statistics_tests.rs` with failing dribble attribution tests (retained ball, lost ball, loose-ball exclusion, footer keys) and confirm red
- [x] 6.2 Add `dribbles` and `successful_dribbles` to `TeamStats`, accumulate them from owned `PossessionContest` entries, and materialize the two new `team_stats` keys; confirm the statistics tests are green
- [x] 6.3 Extend `ynwa-player/ui_tests.rs` with failing dribbles and dribble-success lines (including zero denominators), then add them to the stats block; confirm green
- [x] 6.4 Extend the `ynwa-simulator` footer integration test to the eight statistics keys and confirm green
- [x] 6.5 Confirm `cargo test --workspace`, `cargo clippy --workspace`, and `cargo fmt --check` pass with no warnings

## 7. Verification follow-ups

- [x] 7.1 Add a failing statistics test proving that journal entries recorded after `now` do not affect possession or pass accuracy; run and confirm red
- [x] 7.2 Restrict `compute_match_stats` to entries with `timestamp <= now`; confirm the statistics tests are green
- [x] 7.3 Rename the dribble-attempt scenario to `Dribble attempts count contests against a ball owner` and align the matching engine test name
