# Tasks

## 1. Remove `DecisionTarget::GridCell` and `"cell"` Parsing in `ynwa-core` and `ynwa-decisions`

- [ ] 1.1 (Red) Update `decision_parser` tests to assert `{action="run", target_type="cell", target="A1"}` returns an error (unknown `target_type`), and update `PlaceholderDecisionMaker` tests to expect a single-cell `DecisionTarget::Region`. Confirm tests fail.
- [ ] 1.2 (Green) Remove `DecisionTarget::GridCell` from `ynwa-core::game::DecisionTarget`, remove `"cell"` from `decision_parser.rs`, update `PlaceholderDecisionMaker`, remove `GridCell` match arms in `movement.rs`, `decision/mod.rs`, `decision/util.rs`, and update `ynwa-core` / `ynwa-football` unit test fixtures from `DecisionTarget::GridCell(cell)` to `DecisionTarget::Region(Region::new(cell, cell))`. Confirm `cargo test -p ynwa-core -p ynwa-decisions -p ynwa-football` passes.

## 2. Clean Up `ynwa-player` and `ynwa-integration-testing`

- [ ] 2.1 (Red) Update `ynwa-integration-testing` `dto_tests.rs` and `compare_tests.rs` to reject `{ kind = "cell", ... }` in `decision_assigned.target` expectations. Confirm tests fail.
- [ ] 2.2 (Green) Remove `DecisionTarget::GridCell` handling from `ynwa-player/src/ui.rs` and `ynwa-integration-testing/src/{dto,compare}.rs`. Confirm `cargo test -p ynwa-player -p ynwa-integration-testing` passes.

## 3. Full Workspace Verification

- [ ] 3.1 Run `cargo test`, `cargo clippy --all-targets`, and `cargo fmt --check` across the workspace and confirm zero errors or warnings.

