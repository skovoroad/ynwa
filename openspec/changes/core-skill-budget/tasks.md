# Tasks

## 1. Progressive Skill Cost and Cost Table

- [ ] 1.1 Red: scaffold `ynwa-core/src/skill_budget.rs` with public types (`SkillCostEntry`, `SkillBudgetError`) and `todo!()` stubs for `skill_cost_table` and `skill_cost`, export the module in `ynwa-core/src/lib.rs`, and add parameterized unit tests in `ynwa-core/src/skill_budget_tests.rs` covering all valid discrete values (`10..=100` step `10`), invalid values (`0`, `1`, `9`, `11`, `15`, `45`, `55`, `99`, `101`, `110`, `u32::MAX`), and cost table consistency; verify `cargo test -p ynwa-core skill_budget` compiles and fails (red).
- [ ] 1.2 Green: implement `SKILL_COST_TABLE`, `skill_cost_table`, `skill_cost`, and `Display`/`Error` for `SkillBudgetError` in `ynwa-core/src/skill_budget.rs`; verify `cargo test -p ynwa-core skill_budget` passes (green).

## 2. Player and Team Cost Aggregation

- [ ] 2.1 Red: add `todo!()` stubs for `player_cost` and `team_cost` in `ynwa-core/src/skill_budget.rs` and add parameterized tests in `ynwa-core/src/skill_budget_tests.rs` covering player cost sums (`all-10`, `all-50`, specialist `[90, 50, 50, 50, 50]`, `all-100`), invalid-skill error propagation across each of the five `PlayerStatic` fields, and team roster aggregation (empty, single player, 11x50 = `275`, 11x100 = `1705`, mid-roster invalid skill); verify `cargo test -p ynwa-core skill_budget` fails on the new tests (red).
- [ ] 2.2 Green: implement `player_cost` and `team_cost` in `ynwa-core/src/skill_budget.rs`; verify `cargo test -p ynwa-core skill_budget` passes (green).

## 3. Standalone Team Budget Validation

- [ ] 3.1 Red: add a `todo!()` stub for `validate_team_budget` in `ynwa-core/src/skill_budget.rs` and add parameterized tests in `ynwa-core/src/skill_budget_tests.rs` covering capped boundaries (`spent < limit`, `spent == limit`, `spent == limit + 1`, `0 == 0`, `1 > 0`), unlimited mode (`None` with 11x100 = `1705`), and invalid-skill rejection under unlimited mode; verify `cargo test -p ynwa-core skill_budget` fails on the new tests (red).
- [ ] 3.2 Green: implement `validate_team_budget` and re-export `SkillBudgetError`, `SkillCostEntry`, `player_cost`, `skill_cost`, `skill_cost_table`, `team_cost`, and `validate_team_budget` from `ynwa-core/src/lib.rs`; verify `cargo test -p ynwa-core skill_budget` passes (green).

## 4. Workspace Verification

- [ ] 4.1 Run `cargo test -p ynwa-core`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo fmt --check`; verify all pass with zero warnings.

