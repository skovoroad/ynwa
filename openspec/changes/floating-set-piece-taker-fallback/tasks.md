# Tasks

## 1. Extra Taker Pass in `FootballGameManager` (`ynwa-football`)

- [ ] 1.1 Red: add unit tests in `ynwa-football/src/tests/game_manager_tests.rs` covering (a) all players ready during `Setup("throw in")` with all attackers `> 1.0` m from `restart_position` triggering `Run(Point(restart_position))` on the closest attacker and holding `Setup` until arrival, (b) equidistant tie-breaking by lowest `player_index`, and (c) direct transition to `Play` when an attacker is already within `<= 1.0` m; run `cargo test -p ynwa-football` and confirm they fail.
- [ ] 1.2 Green: implement the extra taker pass in `ynwa-football/src/game_manager.rs`; run `cargo test -p ynwa-football` and confirm all tests pass.

## 2. Workspace Verification

- [ ] 2.1 Run `cargo test --workspace`, `cargo clippy --workspace --all-targets`, and `cargo fmt --check` and confirm all tests pass with no warnings.

## Workflow follow-up

- Apply and archive only after `floating-throw-in-handlers` is archived.
- Re-sync `specs/football-rules/spec.md` against the updated main spec if `set-piece-defensive-clearance` is archived before this change.
- Archive the change after the project's review requirements are satisfied.

