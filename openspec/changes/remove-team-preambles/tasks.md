# Tasks

## 1. Baseline Benchmark and On-Disk Asset Migration

- [ ] 1.1 Record baseline frontend playback benchmark via `npx --prefix ynwa-app vitest bench --run --reporter=verbose` before modifying code.
- [ ] 1.2 Delete legacy teams `teams/deepseek`, `teams/neon`, `teams/opus`, and `teams/template`, and delete obsolete tournament configs `tools/configs/ai` and `tools/configs/full` (keeping `tools/configs/england`).
- [ ] 1.3 Inline all preamble constants and `block` definitions into standalone `*.fs` handlers for `teams/arsenal`, `teams/bournemouth`, `teams/coventry` (resolving duplicate `let targets` inside `central_midfielder_with_ball`), and `teams/derby`, then delete their `preamble.fs` files.
- [ ] 1.4 Inline `block take_or_hold_attack` into every handler referencing `use take_or_hold_attack` across the 25 scenarios in `ynwa-integration-testing/scenarios/` and delete all 50 scenario `preamble.fs` files.

## 2. Remove Preambles and `block` / `use` from `ynwa-fs-compiler` and `ynwa-fsc`

- [ ] 2.1 Red: Update unit tests in `ynwa-fs-compiler` (`lexer_tests.rs`, `types_tests.rs`, `parser_tests.rs`, `diagnostics_tests.rs`, `sema/sema_tests.rs`, `codegen/codegen_tests.rs`) to assert 26 keywords (`block` and `use` as plain identifiers), `Program { statements }`, rejection of `block`/`use` syntax, standalone `check_handler(program, config, current_player)`, and absence of preamble APIs; confirm tests fail.
- [ ] 2.2 Green: Remove `block`/`use` keywords, `TopLevelItem`, `BlockDecl`, `Stmt::Use`, `CheckedPreamble`, `CheckedConstant`, `CheckedBlock`, `CheckedStmt::Use`, `CheckedExprKind::PreambleConst`, `check_preamble`, `emit_preamble`, and preamble/block `DiagnosticKind` variants from `ynwa-fs-compiler`; confirm unit tests pass.
- [ ] 2.3 Red: Update `ynwa-fs-compiler/src/team/team_tests.rs` to assert `TeamSource` without `preamble`, `CompiledTeam` without `preamble_lua`, and struct `TeamDiagnosticLocation { player, handler }` without preamble diagnostics; confirm tests fail.
- [ ] 2.4 Green: Update `ynwa-fs-compiler/src/team/mod.rs` to remove `preamble`, `preamble_lua`, preamble reachability analysis, and the `Preamble` diagnostic variant (converting `TeamDiagnosticLocation` to a plain struct); confirm `cargo test -p ynwa-fs-compiler` passes.
- [ ] 2.5 Red: Update `ynwa-fsc/src/cli_tests.rs` and `ynwa-fsc/tests/cli_integration.rs` to assert standalone `check` / `compile --handler <name>`, rejection of `--preamble` and `--preamble-only` with exit code `2`, and 26 keywords in `catalog`; confirm tests fail.
- [ ] 2.6 Green: Remove `--preamble` and `--preamble-only` from `ynwa-fsc/src/cli.rs` and `ynwa-fsc/src/main.rs`, run `tools/generate_fs_catalog.sh` to regenerate `ynwa-app/src/editor/footballScriptCatalog.json`, and confirm `cargo test -p ynwa-fsc` passes.

## 3. Remove Team Preambles Across Engine, Repository, and Clients

- [ ] 3.1 Red: Update unit tests in `ynwa-decisions/src/decision_engine.rs` and `ynwa-core` (`scripted_decision_maker.rs`, `serde_tests.rs`) to expect `{"players": [{"script", "static_data"}]}` (no `team_preambles`, no `players[].team`), `ScriptingConfig` with only `core_preamble`/`stdlib_preamble`, and `TeamRecord` without `preamble`; confirm tests fail.
- [ ] 3.2 Green: Remove `team_preambles` and `players[].team` from `ynwa-decisions/src/decision_engine.rs`, remove `TeamRecord.preamble` from `ynwa-core/src/repository.rs`, and remove `team_a_preamble`/`team_b_preamble` from `ynwa-core/src/game.rs` and `ynwa-core/src/systems/decision/scripted_decision_maker.rs`; confirm `cargo test -p ynwa-decisions -p ynwa-core` passes.
- [ ] 3.3 Red: Update `ynwa-repository` tests (`fs_team_storage_tests.rs`, `fs_compiled_team_repository_tests.rs`) to assert round-trip and compilation without `preamble.fs` or `FsTeamData.preamble`, and cover compiling all 4 production teams (`arsenal`, `bournemouth`, `coventry`, `derby`); confirm tests fail.
- [ ] 3.4 Green: Remove `FsTeamData.preamble` and `preamble.fs` reading/writing from `ynwa-repository/src/fs_team_storage.rs`, and update `ynwa-repository/src/fs_compiled_team_repository.rs` for the preamble-free `TeamSource` and struct `TeamDiagnosticLocation`; confirm `cargo test -p ynwa-repository` passes.
- [ ] 3.5 Red: Update `ynwa-football/src/tests/world_builder_tests.rs` and `ynwa-football/src/lib.rs` tests to remove `BrokenPreambleRepository`, `strict_build_fails_on_broken_preamble`, `placeholder_fallback_builds_on_broken_preamble`, `placeholder_fallback_does_not_hide_missing_preamble`, and `.with_placeholder_fallback()`; confirm build/tests fail until builder is updated.
- [ ] 3.6 Green: Remove `with_placeholder_fallback()` and team preamble wiring from `ynwa-football/src/lib.rs` and remove `.with_placeholder_fallback()` from `ynwa-player/src/main.rs` (keeping `PlaceholderDecisionMaker` in `ynwa-core` untouched); confirm `cargo test -p ynwa-football -p ynwa-player -p ynwa-simulator` passes.
- [ ] 3.7 Red: Update `ynwa-script-tests` (`src/lib.rs`, `tests/fs_lua_codegen.rs`, `tests/fs_team_assembly.rs`, and remaining integration tests) to remove `team_a_preamble`/`team_b_preamble` and delete `fixtures/team_a.lua` and `fixtures/team_b.lua`; confirm tests fail until helpers are updated.
- [ ] 3.8 Green: Simplify `ynwa-script-tests/src/lib.rs` helpers to load only `core.lua` and `stdlib.lua`, and confirm `cargo test -p ynwa-script-tests` and `cargo test -p ynwa-integration-testing` (all 106 scenarios) pass.

## 4. Remove Team Preambles from Application Service and Tauri IPC

- [ ] 4.1 Red: Update `ynwa-app-service` tests (`fs_team_service_tests.rs`, `simulation_service_tests.rs`) to assert `TeamDetails` and `CheckTeamRequest` without `preamble`, and `CheckDiagnosticLocation { player, handler }` for handler errors and warnings (e.g., unused local variable or self-in-teammates-list warning); confirm tests fail.
- [ ] 4.2 Green: Remove `preamble` from `TeamDetails` and `CheckTeamRequest` and convert `CheckDiagnosticLocation` to a plain struct `{ player, handler }` in `ynwa-app-service/src/contracts.rs`, `fs_team_service.rs`, and `local_simulation_service.rs`; confirm `cargo test -p ynwa-app-service` passes.
- [ ] 4.3 Red: Update `ynwa-app/src-tauri/src/dto_tests.rs` and `commands_tests.rs` to assert preamble-free `TeamDetailsDto`/`CheckTeamRequestDto` and `{ player, handler }` JSON serialization for `CheckDiagnosticLocationDto`; confirm tests fail.
- [ ] 4.4 Green: Update `ynwa-app/src-tauri/src/dto.rs` (and `lib.rs` if needed) to mirror the updated `ynwa-app-service` contracts without `preamble` and with struct `CheckDiagnosticLocationDto`; confirm `cargo test --manifest-path ynwa-app/src-tauri/Cargo.toml` passes.

## 5. Remove Preamble Tab and `block` / `use` Docs from `ynwa-app` Frontend

- [ ] 5.1 Red: Update Vitest unit tests (`src/api/teams.test.ts`, `src/api/simulation.test.ts`, `src/editor/codeModel.test.ts`, `src/editor/session.test.ts`, `src/editor/pitchModel.test.ts`, `src/editor/pitchRenderer.test.ts`, `src/editor/skillsModel.test.ts`, `src/editor/footballScriptLanguage.test.ts`, `src/i18n/docs/inlineText.test.ts`, `src/components/CodeEditorPane.test.ts`, `src/components/FootballScriptEditor.test.ts`, `src/components/EditorScreen.test.ts`, `src/components/SkillsInspectorPane.test.ts`, `src/components/TacticalPitchPane.test.ts`, `src/App.test.ts`) to assert preamble-free types/models, two tabs ("Игра", "Стандарты"), `{ player, handler }` diagnostic formatting, `block`/`use` tokenized as plain identifiers, and help docs without `block`/`use`; confirm tests fail.
- [ ] 5.2 Green: Remove `preamble` from `src/api/types.ts`, `src/editor/session.ts`, `src/editor/codeModel.ts`, `src/components/CodeEditorPane.svelte`, `src/components/FootballScriptEditor.svelte`, `src/i18n/ru.ts`, and `src/styles/editor.css`, and remove the `` `block` и `use` `` section and `use` mention from `src/i18n/docs/ru.ts`; confirm `npm --prefix ynwa-app run check` and `npm --prefix ynwa-app test` pass.
- [ ] 5.3 Red: Update `ynwa-app/e2e/tauri-mock.ts` and `ynwa-app/e2e/team-editor.spec.ts` to assert two-tab code editor without a preamble tab and `{ player, handler }` diagnostics; confirm E2E tests pass against the updated UI (or catch any mock/DOM mismatch first).
- [ ] 5.4 Green: Fix any E2E mock or DOM discrepancies and confirm `npm --prefix ynwa-app run test:e2e` passes.

## 6. Full Verification

- [ ] 6.1 Run full Rust verification: `cargo test`, `cargo test --manifest-path ynwa-app/src-tauri/Cargo.toml`, `cargo clippy --all-targets`, `cargo clippy --manifest-path ynwa-app/src-tauri/Cargo.toml --all-targets`, `cargo fmt --check`, and `cargo fmt --manifest-path ynwa-app/src-tauri/Cargo.toml --check`.
- [ ] 6.2 Run full frontend verification: `npm --prefix ynwa-app run check`, `npm --prefix ynwa-app test`, `npx --prefix ynwa-app vitest bench --run --reporter=verbose` (compare against baseline from task 1.1), and `npm --prefix ynwa-app run test:e2e`.

