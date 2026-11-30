# Tasks

## 1. Per-Reason Defensive Clearance Push-Out (`ynwa-football`)

- [ ] 1.1 Red: add parameterized unit tests in `ynwa-football/src/tests/game_manager_tests.rs` covering (a) `"throw in"` (`2.0` m), `"corner"` (`9.15` m), `"kick off"` (`9.15` m with `restart_team = Some(_)`), and `"goal kick"` (`9.15` m) push-out for defender `Run` targets and `Stop` positions `< R_min`, (b) defender coincident with restart spot (own-goal fallback), (c) corner-boundary clamping fallback toward pitch center, (d) defender at `>= R_min` left untouched, and (e) attacking player and neutral `restart_team == None` kickoff left untouched; run `cargo test -p ynwa-football` and confirm they fail.
- [ ] 1.2 Green: implement `clearance_radius(reason)` and geometric defensive push-out in `ynwa-football/src/game_manager.rs`; run `cargo test -p ynwa-football` and confirm all tests pass.

## 2. Fixture Audit & Workspace Verification

- [ ] 2.1 Run `cargo test --workspace`, inspect any `teams/` or `ynwa-integration-testing` scenario (`kick_off_*`, `corner_*`, `goal_kick_*`) where a defending fixture stood closer than `9.15` m, update such fixtures if needed, and confirm `cargo test --workspace`, `cargo clippy --workspace --all-targets`, and `cargo fmt --check` all pass with no warnings.

## Workflow follow-up

- Apply and archive only after `floating-throw-in-handlers` is archived.
- Re-sync `specs/football-rules/spec.md` against the updated main spec if `floating-set-piece-taker-fallback` is archived before this change.
- Archive the change after the project's review requirements are satisfied.
