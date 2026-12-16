# Tasks

## 1. Count `Decision::Shoot` as a shot

- [ ] 1.1 (Red) Add tests to `ynwa-football/src/tests/statistics_tests.rs` asserting that a `DecisionAssigned` carrying `Decision::Shoot` increments the deciding team's `shots` by one for both `Team::A` and `Team::B`, with and without a custom `reason`, and never affects the opponent. Confirm `cargo test -p ynwa-football` fails on the new shot tests.
- [ ] 1.2 (Green) Update `ynwa-football/src/statistics.rs` so `StatsAccumulator::observe` counts `Decision::Shoot` as a shot while leaving the existing `Decision::Kick` + `"kick_to_goal"` counting unchanged. Confirm `cargo test -p ynwa-football` passes.

## 2. Verification

- [ ] 2.1 Run `cargo test --workspace`, `cargo clippy --all-targets`, and `cargo fmt --check`, and confirm zero errors or warnings.
