# Tasks

## 1. Count `Decision::Shoot` as a shot, drop `kick_to_goal` shot counting

- [ ] 1.1 (Red) In `ynwa-football/src/tests/statistics_tests.rs`, add tests asserting that a `DecisionAssigned` carrying `Decision::Shoot` increments the deciding team's `shots` by one for both `Team::A` and `Team::B`, with and without a custom `reason`, and never affects the opponent. Replace `shots_count_kick_to_goal_decisions` with a test asserting a `Decision::Kick` carrying a `"kick_to_goal(...)"` reason does not increment `shots`, and keep the `Decision::Kick` with a `"pass_to_9"` reason asserting zero shots. Confirm `cargo test -p ynwa-football` fails on the new shot tests.
- [ ] 1.2 (Green) Update `ynwa-football/src/statistics.rs` so `StatsAccumulator::observe` counts `Decision::Shoot` as a shot and removes the `KICK_TO_GOAL_REASON` shot branch from the `Decision::Kick` arm (the `pass_to_` pass branch stays). Confirm `cargo test -p ynwa-football` passes.

## 2. Verification

- [ ] 2.1 Run `cargo test --workspace`, `cargo clippy --all-targets`, and `cargo fmt --check`, and confirm zero errors or warnings.
