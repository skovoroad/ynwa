# Proposal

## Why

Team-level FootballScript preambles (`preamble.fs` with shared `block` / `use` and top-level constants) couple player handlers together across a team and force the engine, storage, service, and UI to maintain a separate preamble layer alongside the 7 per-player reaction handlers. Removing team preambles and `block` / `use` now makes every player handler self-contained, clearing the path for task-based team configuration (`ynwa-tasks` and `tasks.toml`) without carrying temporary compatibility adapters across layers.

## What Changes

- **Teams and tournament configs**
  - Remove legacy teams `teams/deepseek`, `teams/neon`, `teams/opus`, and `teams/template`, and delete the obsolete tournament config files `tools/configs/ai` and `tools/configs/full` (leaving `tools/configs/england`).
  - Inline all preamble blocks and constants into self-contained `*.fs` handlers for the 4 remaining teams (`arsenal`, `bournemouth`, `coventry`, `derby`) and delete their `preamble.fs` files.
  - Inline `block take_or_hold_attack` into the 25 `ynwa-integration-testing/scenarios/` scenarios that use it and delete all 50 `preamble.fs` files.
- **FootballScript language, compiler, and CLI (`ynwa-fs-compiler`, `ynwa-fsc`)**
  - **BREAKING**: Remove `block` and `use` keywords and grammar from FootballScript (28 -> 26 reserved keywords), simplify `Program` to `statements: Vec<Stmt>`, and remove `BlockDecl`, `TopLevelItem`, `Stmt::Use`, `CheckedPreamble`, `CheckedConstant`, `CheckedBlock`, `CheckedStmt::Use`, `CheckedExprKind::PreambleConst`, `check_preamble`, `emit_preamble`, and all preamble/block-only `DiagnosticKind` variants.
  - **BREAKING**: Change `check_handler(program, config, current_player)` to validate standalone handlers without a preamble parameter.
  - **BREAKING**: Remove `preamble` from `TeamSource`, `preamble_lua` from `CompiledTeam`, and replace `TeamDiagnosticLocation` enum with a plain struct `{ player: u32, handler: HandlerKind }`, removing cross-team preamble unused-symbol analysis from `ynwa-fs-compiler::team`.
  - **BREAKING**: Remove `--preamble` and `--preamble-only` flags from `ynwa-fsc check` and `ynwa-fsc compile` (`compile` always requires `--handler <name>`).
  - Regenerate `ynwa-app/src/editor/footballScriptCatalog.json` via `tools/generate_fs_catalog.sh`.
- **Engine, repository, and playback clients (`ynwa-decisions`, `ynwa-core`, `ynwa-football`, `ynwa-repository`, `ynwa-player`)**
  - **BREAKING**: Remove `team_preambles` and the now-unused `players[].team` field from the `ynwa-decisions` JSON configuration contract (`{"players": [{"script", "static_data"}]}`), executing only system preambles `core.lua` and `stdlib.lua` at VM initialization.
  - **BREAKING**: Remove `TeamRecord.preamble` and `ScriptingConfig::{team_a_preamble, team_b_preamble}` from `ynwa-core`.
  - **BREAKING**: Remove `FsTeamData.preamble` and `preamble.fs` reading/writing from `FsTeamStorage` and `FsCompiledTeamRepository` in `ynwa-repository`.
  - **BREAKING**: Remove `FootballWorldBuilder::with_placeholder_fallback()` from `ynwa-football` and its call site in `ynwa-player` (leaving `PlaceholderDecisionMaker` in `ynwa-core` untouched), and remove `BrokenPreambleRepository` and the broken-preamble/fallback tests in `ynwa-football/src/tests/world_builder_tests.rs`.
- **Application service, Tauri shell, and frontend (`ynwa-app-service`, `ynwa-app`)**
  - **BREAKING**: Remove `preamble` from `TeamDetails` and `CheckTeamRequest` in `ynwa-app-service` (and mirrored DTOs/TypeScript types in `ynwa-app/src-tauri/src/dto.rs` and `ynwa-app/src/api/types.ts`), and replace `CheckDiagnosticLocation` enum with a plain struct `{ player: u32, handler: HandlerId }` (and mirrored DTO/TS shape).
  - Remove the "Преамбула" tab, preamble editor panel, `variant="preamble"`, and preamble diagnostic formatting from `ynwa-app` (`CodeEditorPane.svelte`, `FootballScriptEditor.svelte`, `codeModel.ts`, `session.ts`, `i18n/ru.ts`).
  - Remove the `` `block` и `use` `` section and `use` mention from the in-app FootballScript help (`ynwa-app/src/i18n/docs/ru.ts`). Leave `HandlersSvg.svelte` and `context/user-docs/` untouched until the task-based UI migration completes.
- **Test suites**
  - Update unit, integration, script, and E2E tests across `ynwa-fs-compiler`, `ynwa-fsc`, `ynwa-decisions`, `ynwa-core`, `ynwa-football`, `ynwa-repository`, `ynwa-script-tests` (removing obsolete `fixtures/team_a.lua` and `fixtures/team_b.lua`), `ynwa-app-service`, `ynwa-app/src-tauri`, and `ynwa-app`.

## Capabilities

### New Capabilities
<!-- None -->

### Modified Capabilities
- `football-script`: Remove `block`/`use` keywords (28 -> 26), preamble parsing/AST (`TopLevelItem::Block`, `Stmt::Use`), preamble semantic analysis and codegen (`check_preamble`, `emit_preamble`, `CheckedPreamble`), preamble team assembly fields/diagnostics, and `ynwa-fsc` `--preamble`/`--preamble-only` flags.
  - Modified scenarios: `Tokenizing keywords, identifiers, literals, operators, and comments`; `Parsing blocks, statements, and top-level program items` -> standalone statements; `Optional argument disambiguation in decision statements`; `Syntax errors fail fast with targeted diagnostics`; `Checking a valid preamble and handler produces a typed, resolved IR` -> standalone handler checking; `Name resolution, scoping, shadowing, stdlib conflicts, and symbol roles`; `Domain bounds, use-graph acyclicity, and local-variable limit`; `Emitting preamble constants, blocks, and handlers produces valid isolated Lua` -> standalone handler emission; `Expressions, operators, typed equality, and unary minus lower safely to Lua`; `Compiled FootballScript executes end-to-end in the Lua VM`; `Assembling a valid 11x7 team compiles preamble and all player scripts` -> compiles all player scripts; `Assembling a partial test roster compiles 1..=11 players with full validation`; `Handler errors are collected and grouped by player and handler kind`; `Checking preamble and handler files via ynwa-fsc check`; `Compiling preamble and handler files via ynwa-fsc compile`.
  - Removed scenarios: `File-role validation separates preamble declarations from handler statements`; `Preamble errors short-circuit team assembly without cascading across 77 handlers`; `Cross-team warnings detect unused preamble blocks and constants`.
- `scripting-and-protocols`: Remove team Lua preambles from VM lifecycle (`core.lua` + `stdlib.lua` only), remove `team_preambles` and `players[].team` from `DecisionEngine` config JSON, update authoring rules to standalone player handlers without a Layer 3 team preamble, and remove `preamble.fs` from `FsTeamStorage` and `FsCompiledTeamRepository`.
  - Modified scenarios: `Preamble persistence vs player script re-execution`; `GAME_DATA available at preamble load time`; `Explicit 7-handler player script referencing team preamble helpers` -> standalone 7-handler player script; `DSL-aligned loop via iterator helpers`; `FsTeamStorage lists, loads, and saves FootballScript team directories`; `FsCompiledTeamRepository loads and compiles a FootballScript team directory`.
- `football-rules`: Remove `.with_placeholder_fallback()` from `FootballWorldBuilder` so `build()` always fails on repository, tactics, preamble-file, or `ScriptedDecisionMaker` errors.
  - Removed scenario: `Strict builder failure vs playable fallback`.
- `desktop-app`: Remove `preamble` from `TeamDetails`, `CheckTeamRequest`, `get_team`, `save_team`, `check_team`, and `CodeEditorPane` (2 tabs: "Игра", "Стандарты"); simplify `CheckDiagnosticLocation` to `{ player, handler }`; remove `block`/`use` from `"Справка::FootballScript"`.
  - Modified scenarios: `Loading a full team by opaque identifier`; `Saving an edited team including uncompilable FootballScript drafts`; `Saving team skills persists only static attributes and enforces team budget`; `Expanding help sections renders full localized reference content with selectable text and multi-open toggling`; `Switching between Handlers and Preamble tabs displays the selected player's 7 handlers and the team preamble without prototype-only clutter` -> two-tab handler switching; `Editing handler or preamble code updates the draft, activates Check, Save, and Revert, and clears any red error dot`; `Compiler errors auto-expand the errors panel, mark affected handlers and pitch markers, and display formatted text diagnostics`; `Saving and reverting code edits persist or restore handlers and preamble, with Revert re-running compilation check`; `FootballScript syntax highlighting classifies language tokens into four semantic colors`; `Code editor provides line numbers, bracket matching, subtle active-line highlight, 4-space Tab indentation, and no auto-closing brackets`; `Checking a team through the check_team IPC command`; `Checking a valid team returns no errors and preserves compiler warnings`; `Checking a team with preamble or handler errors returns structured diagnostics with locations`; `Rejecting malformed check requests with invalid-input errors`.
- `integration-testing`: Remove optional `preamble.fs` mention from scenario team loading and `(without placeholder fallback)` wording from strict execution.
  - Modified scenarios: `Team loading and tactical number uniqueness validation`.
- `simulator-cli`: Remove `(without placeholder decision fallback, ...)` wording from `Client-Driven Model-Time Simulation Loop` (strict build is now the only `FootballWorldBuilder` mode).

## Impact

- **Crates modified**: `ynwa-fs-compiler`, `ynwa-fsc`, `ynwa-decisions`, `ynwa-core`, `ynwa-football`, `ynwa-repository`, `ynwa-player`, `ynwa-app-service`, `ynwa-script-tests`, `ynwa-integration-testing`, `ynwa-app/src-tauri`, and frontend `ynwa-app`.
- **Assets modified**: `teams/` (4 teams removed, 4 teams inlined), `tools/configs/` (`ai` and `full` removed), `ynwa-integration-testing/scenarios/` (25 scenarios inlined, 50 `preamble.fs` files deleted), `ynwa-app/src/editor/footballScriptCatalog.json` regenerated.
- **Crate boundaries**: Preserves the acyclic crate graph and `ynwa-app-service` service-owned contract boundary defined in `openspec/specs/architecture/spec.md` with no new crate dependencies or re-exports.

