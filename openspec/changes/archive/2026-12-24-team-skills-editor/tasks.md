# Tasks

## 1. Repository Storage and Built-In Teams Normalization

- [x] 1.1 Red: add `skill_budget: Option<u32>` to `FsTeamData` and a `todo!()` stub for `FsTeamStorage::save_team_skills`, then add tests in `ynwa-repository/src/fs_team_storage_tests.rs` covering numeric and `"unlimited"` `skill_budget` round-trips in `meta.toml`, rejection of missing/invalid `skill_budget`, partial persistence via `save_team_skills` (leaving `name`, `tactical.toml`, `preamble.fs`, handlers, and `meta.toml` intact), and loading all 8 built-in `teams/` with valid budgets and discrete step-10 skills; verify `cargo test -p ynwa-repository` fails (red).
- [x] 1.2 Green: implement required `skill_budget` serde handling in `ynwa-repository/src/dto.rs`, implement `FsTeamStorage::save_team_skills`, update existing `ynwa-repository` test fixtures, and normalize all 8 built-in teams in `teams/` (`skill_budget = 500` in `meta.toml` and rounding non-multiple-of-10 static attributes to multiples of `10`); verify `cargo test -p ynwa-repository` passes (green).

## 2. Application Service (`ynwa-app-service`)

- [x] 2.1 Red: extend `TeamDetails` with `skill_budget: Option<u32>`, declare `ALLOWED_SKILL_BUDGETS`, `SkillBudgetRules`, `PlayerSkillsUpdate`, and `todo!()` stubs for `TeamService::get_skill_budget_rules` and `TeamService::save_team_skills`, and add parameterized tests in `ynwa-app-service/src/fs_team_service_tests.rs` covering `get_skill_budget_rules`, `save_team_skills` (success, budget overflow, non-multiple-of-10 skill, invalid roster/id, preservation of positions/code/names), and `save_team` (`skill_budget` immutability, discrete skill and budget validation); verify `cargo test -p ynwa-app-service` fails (red).
- [x] 2.2 Green: implement `get_skill_budget_rules`, `save_team_skills`, and updated `save_team` validation in `ynwa-app-service/src/lib.rs` using `ynwa_core::skill_budget::validate_team_budget` and `skill_cost_table`, updating test fixtures; verify `cargo test -p ynwa-app-service` passes (green).

## 3. Tauri IPC and Frontend API Layer

- [x] 3.1 Red: add DTOs (`SkillBudgetRulesDto`, `SkillCostEntryDto`, `PlayerSkillsUpdateDto`, `skill_budget` on `TeamDetailsDto`), `todo!()` IPC command stubs (`get_skill_budget_rules`, `save_team_skills`) in `ynwa-app/src-tauri/src/`, and corresponding tests in `ynwa-app/src-tauri/src/commands_tests.rs` and `ynwa-app/src/api/teams.test.ts`; verify Rust IPC tests and `npm --prefix ynwa-app test -- src/api/teams.test.ts` fail (red).
- [x] 3.2 Green: implement `get_skill_budget_rules` and `save_team_skills` Tauri commands, register them in `ynwa-app/src-tauri/src/lib.rs`, and implement `getSkillBudgetRules` / `saveTeamSkills` and updated `TeamDetails` types in `ynwa-app/src/api/types.ts` and `ynwa-app/src/api/teams.ts`; verify Rust IPC tests and `npm --prefix ynwa-app test -- src/api/teams.test.ts` pass (green).

## 4. Frontend Skill Cost Model and Editor Session Synchronization

- [x] 4.1 Red: add unit tests in `ynwa-app/src/editor/skillsModel.test.ts` (skill cost lookup from `SkillBudgetRules`, player cost, per-skill team cost, total team cost, theoretical max `1705`) and `ynwa-app/src/editor/session.test.ts` (`applySkillsSaved` updating `static_attributes` in both `savedTeam` and `draftTeam` while preserving `isDirty`, `checkState`, positions, and code); verify `npm --prefix ynwa-app test -- src/editor/skillsModel.test.ts src/editor/session.test.ts` fails (red).
- [x] 4.2 Green: implement the cost helpers in `ynwa-app/src/editor/skillsModel.ts` and `applySkillsSaved` in `ynwa-app/src/editor/session.ts`; verify `npm --prefix ynwa-app test -- src/editor/skillsModel.test.ts src/editor/session.test.ts` passes (green).

## 5. Team Skills Editor Modal and Editor Integration

- [x] 5.1 Red: add locale-independent Vitest component tests in `ynwa-app/src/components/SkillsModal.test.ts`, `SkillsInspectorPane.test.ts`, and `EditorScreen.test.ts` covering: toolbar and inspector entry buttons, compact layout (step costs inside filled and unfilled cubes, Save left of Cancel, no per-player budget/roles/legend/hints/help button), "По игроку" <-> "По скиллу" switching and live totals, soft-cap overflow disabling Save, unlimited league `"Без ограничений"` with progress bar against `1705`, immediate `saveTeamSkills` preserving unsaved position/code edits and `isDirty` across main Revert, cancel/close discard, and save error retention; verify `npm --prefix ynwa-app test` fails on the new tests (red).
- [x] 5.2 Green: implement `ynwa-app/src/components/SkillsModal.svelte`, add the edit button beneath the bars in `SkillsInspectorPane.svelte`, add the toolbar "Скиллы" button and modal/rules wiring in `EditorScreen.svelte`, and add i18n copy and styles; verify `npm --prefix ynwa-app test` passes (green).

## 6. E2E and Full Verification

- [x] 6.1 Red: add Playwright E2E test(s) covering opening the Skills modal from the editor, editing skills across soft-cap overflow and back within budget, saving immediately while preserving unsaved tactic/code edits, and verifying inspector updates; verify the new E2E test fails if any step is unimplemented or passes against the integrated UI.
- [x] 6.2 Green: run full verification — `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`, `npm --prefix ynwa-app test`, `npm --prefix ynwa-app run build`, and Playwright E2E suite — verifying all checks pass with zero warnings.

