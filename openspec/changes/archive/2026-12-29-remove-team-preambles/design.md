# Design

## Context

See `proposal.md` for motivation and scope. Currently, team-level preambles span the entire stack:
- **Language & compiler (`ynwa-fs-compiler`, `ynwa-fsc`)**: `block` / `use` keywords and AST nodes (`TopLevelItem::Block`, `Stmt::Use`), `check_preamble` / `emit_preamble`, `CheckedPreamble` passed into `check_handler`, team-level preamble unused-symbol analysis in `ynwa-fs-compiler::team`, and `--preamble` / `--preamble-only` CLI flags.
- **Engine & storage (`ynwa-decisions`, `ynwa-core`, `ynwa-football`, `ynwa-repository`)**: `team_preambles` and `players[].team` in `DecisionEngine`'s JSON config; `TeamRecord.preamble` and `ScriptingConfig::{team_a_preamble, team_b_preamble}`; `FsTeamData.preamble` and `preamble.fs` I/O; `FootballWorldBuilder::with_placeholder_fallback()` (used by `ynwa-player` and tests that previously triggered VM init failures via broken team preambles).
- **Application & UI (`ynwa-app-service`, `ynwa-app/src-tauri`, `ynwa-app`)**: `preamble` on `TeamDetails` and `CheckTeamRequest`; `CheckDiagnosticLocation::{Preamble, Handler}`; the "Преамбула" tab in `CodeEditorPane.svelte`; `variant="preamble"` in `FootballScriptEditor.svelte`; `block`/`use` in `footballScriptCatalog.json` and `"Справка::FootballScript"`.
- **On-disk assets**: 8 teams in `teams/`, 3 configs in `tools/configs/`, and 25 scenarios (50 `preamble.fs` files) in `ynwa-integration-testing/scenarios/`.

## Goals / Non-Goals

**Goals:**
- Make every FootballScript player handler completely self-contained without team preambles or `block`/`use` syntax.
- Remove team-preamble plumbing cleanly across every crate without backward-compatibility shims or empty legacy fields.
- Keep all remaining teams (`arsenal`, `bournemouth`, `coventry`, `derby`) and all 106 integration scenarios behaviorally equivalent after inlining.
- Preserve the existing crate dependency graph and `ynwa-app-service` abstraction boundary (`openspec/specs/architecture/spec.md`).

**Non-Goals:**
- Introducing `ynwa-tasks`, `templates/`, or `tasks.toml` (planned in subsequent changes).
- Changing the team editor toolbar, save workflow, or migrating to auto-save (planned in Change 3).
- Further FootballScript simplification from `context/arch/simplify_dsl.md`.
- Removing `PlaceholderDecisionMaker` from `ynwa-core` (remains the default in `DecisionSystem::new()` for core unit tests).
- Updating `ynwa-app/src/components/guide/HandlersSvg.svelte` or `context/user-docs/` (deferred until the task-based UI migration).

## Decisions

### 1. Remove `block` and `use` completely alongside preamble compilation
`block` declarations are already forbidden inside handlers (`BlockNotAllowedInHandler`) and `use` statements can only reference preamble blocks. Leaving `block`/`use` in the lexer and parser after deleting `check_preamble` would produce dead syntax that parses yet can never compile. Removing both keywords and their AST/IR/sema/codegen/diagnostic support in this change keeps `ynwa-fs-compiler`, `ynwa-fsc`, `footballScriptCatalog.json`, and `"Справка::FootballScript"` mutually consistent.
- *Alternative considered*: Keep `check_preamble` and `block`/`use` in `ynwa-fs-compiler` until a later DSL simplification change. Rejected because `ynwa-fs-compiler` would retain dead public API and `ynwa-fsc` flags with no remaining callers.
- *Concrete compiler simplifications*:
  - `lexer.rs` & `types.rs`: remove `"block"` and `"use"` from `KEYWORDS` (28 -> 26), `TokenKind::{Block, Use}`, and `is_keyword`.
  - `ast.rs` & `parser.rs`: replace `Program { items: Vec<TopLevelItem> }` with `Program { statements: Vec<Stmt> }`; delete `TopLevelItem`, `BlockDecl`, and `Stmt::Use`.
  - `ir.rs` & `sema/mod.rs`: delete `CheckedPreamble`, `CheckedConstant`, `CheckedBlock`, `CheckedStmt::Use`, `CheckedExprKind::PreambleConst`, `check_preamble`, cycle detection (`detect_cycles`), and preamble-constant validation; change `check_handler(program, config, current_player)`.
  - `diagnostics.rs`: delete `BlockNotAllowedHere`, `TopLevelStatementInPreamble`, `NonLiteralPreambleConstant`, `BlockNotAllowedInHandler`, `UnknownUseBlock`, `DuplicateBlockName`, `DuplicateConstantName`, `NameConflictsWithPreambleBlock`, `NameConflictsWithPreambleConstant`, `CannotAssignToPreambleConstant`, `CyclicBlockUse`, `UnusedPreambleBlock`, `UnusedPreambleConstant`, and the `Block` role if present in `SymbolRole`.
  - `codegen/mod.rs`: delete `emit_preamble`, `emit_block`, `CheckedStmt::Use` and `CheckedExprKind::PreambleConst` emission.
  - `team/mod.rs`: remove `preamble` from `TeamSource`, `preamble_lua` from `CompiledTeam`, and cross-team preamble reachability analysis; replace `TeamDiagnosticLocation` enum with `pub struct TeamDiagnosticLocation { pub player: u32, pub handler: HandlerKind }`.
  - `ynwa-fsc`: remove `--preamble` and `--preamble-only` from `CheckCommand` and `CompileCommand`; `compile` always requires `--handler <name>`.

### 2. Remove both `team_preambles` and `players[].team` from `ynwa-decisions` JSON config
In `ynwa-decisions/src/decision_engine.rs`, each player entry's `"team"` field was read solely to index into `config["team_preambles"]`. With `team_preambles` gone, `"team"` has zero readers in `ynwa-decisions`. Removing both fields simplifies the `ynwa-core` <-> `ynwa-decisions` JSON contract to `{"players": [{"script", "static_data"}]}` and keeps `ynwa-decisions` strictly minimal.
- *Alternative considered*: Keep `players[].team` as an ignored metadata field. Rejected per project rule against dead fields and legacy compatibility shims.

### 3. Replace single-variant diagnostic location enums with plain structs
After removing `Preamble`, `TeamDiagnosticLocation` (`ynwa-fs-compiler`), `CheckDiagnosticLocation` (`ynwa-app-service`), `CheckDiagnosticLocationDto` (`ynwa-app/src-tauri/src/dto.rs`), and `CheckDiagnosticLocation` (`ynwa-app/src/api/types.ts`) would each become a one-variant enum (`Handler { player, handler }`). Replacing them with a plain struct `{ player, handler }` (serialized as `{ "player": N, "handler": "<id>" }`) removes redundant tagging (`scope: "handler"`) across Rust and TypeScript.
- *Alternative considered*: Keep the one-variant enum until Change 3 replaces `check_team`. Rejected to avoid carrying a degenerate enum and dead `scope` branch in UI formatting code.
- *Crate boundary check*: `ynwa-app-service` continues to own `CheckDiagnosticLocation` (using service-owned `HandlerId`), `ynwa-app/src-tauri` translates it into `CheckDiagnosticLocationDto`, and `ynwa-app/src/api/types.ts` mirrors the DTO by hand with no `pub use` leaks across crate boundaries.

### 4. Remove `FootballWorldBuilder::with_placeholder_fallback()` without adding a synthetic `core.lua` failure test
Once team preambles are gone, team compilation errors already fail inside `TeamRepository::load_team` before `ScriptedDecisionMaker::new` is called, and player Lua scripts are only stored (not evaluated) during `DecisionEngine::new`. The only remaining Lua executed inside `ScriptedDecisionMaker::new` is the engine-owned `core.lua` + `stdlib.lua`. `FootballWorldBuilder::build()` simply propagates `ScriptedDecisionMaker::new(...)` errors via `?`, `ynwa-player` drops `.with_placeholder_fallback()`, and `BrokenPreambleRepository` + the three broken-preamble/fallback tests in `ynwa-football/src/tests/world_builder_tests.rs` are removed cleanly (while `strict_build_fails_on_missing_preamble` stays). `PlaceholderDecisionMaker` in `ynwa-core` remains unchanged for `DecisionSystem::new()` unit tests.

### 5. Inlining rules for remaining teams and integration scenarios
- **Teams (`arsenal`, `bournemouth`, `coventry`, `derby`)**: Expand every `use <block>` and preamble constant inline into each handler `*.fs`, preserving exact logic and `because "..."` reasons. Special care in `teams/coventry`: `central_midfielder_with_ball` invokes both `use pass_to_first_free_forward_ahead` and `use pass_to_first_free_midfielder_ahead`, both of which declare `let targets = ...`; inline with distinct local names (e.g., `forwards` / `wingers`, or direct `teammates[...]` expressions in `for`) so local variable scoping stays valid without duplicate `let`.
- **Integration scenarios**: All 50 `preamble.fs` files across the 25 throw-in scenarios are byte-identical (`block take_or_hold_attack`). Inline its 5-line body wherever `use take_or_hold_attack` appears and delete all 50 `preamble.fs` files.
- **Tournament configs**: Delete `tools/configs/ai` (becomes empty) and `tools/configs/full` (becomes an exact duplicate of `tools/configs/england`), leaving `tools/configs/england`.

## Risks / Trade-offs

- **Risk**: Behavioral drift when inlining `preamble.fs` into the 4 production teams or 25 integration scenarios (e.g., subtle variable shadowing or missing `because` tags). -> **Mitigation**: Verify all 106 integration scenarios pass verbatim (identical final states and journal expectations) and run `ynwa-fs-compiler` / `FsCompiledTeamRepository` tests over all 4 production teams.
- **Risk**: Frontend syntax catalog drift after removing `block` and `use` from `KEYWORDS`. -> **Mitigation**: Regenerate `ynwa-app/src/editor/footballScriptCatalog.json` via `tools/generate_fs_catalog.sh` and assert exact keyword absence (`block`, `use` tokenize as plain identifiers) in `footballScriptLanguage.test.ts`.
- **Risk**: Manual Rust <-> TypeScript DTO mismatch on simplified `CheckDiagnosticLocation` and `TeamDetails` / `CheckTeamRequest`. -> **Mitigation**: Cover JSON serialization shape in `ynwa-app/src-tauri/src/dto_tests.rs`, `ynwa-app/src/api/teams.test.ts`, `ynwa-app/src/api/simulation.test.ts`, `ynwa-app/e2e/tauri-mock.ts`, and E2E tests.

## Test strategy

Every modified capability and internal boundary is verified via targeted tests (written red-first where behavior changes):

| Test area / file | What it verifies (boundaries & edge cases) | Traces to spec / requirement |
|---|---|---|
| `ynwa-fs-compiler/src/lexer_tests.rs`, `types_tests.rs` | `KEYWORDS` has 26 entries; `block` and `use` tokenize as `Ident` and `is_keyword` returns `false` | `football-script` / FootballScript Lexer |
| `ynwa-fs-compiler/src/parser_tests.rs` | `parse` builds `Program { statements }`; `block a\nend block` and `use a` fail fast as syntax errors | `football-script` / FootballScript Parser and AST |
| `ynwa-fs-compiler/src/sema/sema_tests.rs`, `diagnostics_tests.rs` | `check_handler(program, config, current_player)` validates standalone handlers; `block`/`use` identifiers are ordinary variables if declared via `let` | `football-script` / FootballScript Semantic Analysis and Typed IR |
| `ynwa-fs-compiler/src/codegen/codegen_tests.rs`, `ynwa-script-tests/tests/fs_lua_codegen.rs` | `emit_handler` emits isolated Lua that executes cleanly against `core.lua` + `stdlib.lua` | `football-script` / FootballScript Lua Code Generation |
| `ynwa-fs-compiler/src/team/team_tests.rs`, `ynwa-script-tests/tests/fs_team_assembly.rs` | `assemble_team` and `assemble_partial_team` compile 11x7 / 1..=11 rosters without preamble, reporting `TeamDiagnosticLocation { player, handler }` and roster errors together | `football-script` / FootballScript Team Assembly |
| `ynwa-fsc/src/cli_tests.rs`, `ynwa-fsc/tests/cli_integration.rs` | `check` and `compile --handler <name>` work standalone; `--preamble` and `--preamble-only` exit with status `2`; `catalog` outputs 26 keywords | `football-script` / FootballScript Compiler CLI (`ynwa-fsc`) |
| `ynwa-decisions/src/decision_engine.rs` tests | `DecisionEngine::new` accepts `{"players": [{"script", "static_data"}]}`, loads `core.lua` + `stdlib.lua` with `GAME_DATA`, rejects missing `players` | `scripting-and-protocols` / Lua VM Lifecycle & Engine Config JSON Schema |
| `ynwa-core/src/tests/serde_tests.rs`, `scripted_decision_maker.rs` tests | `ScriptingConfig` serializes/deserializes with only `core_preamble` and `stdlib_preamble`; `build_config` omits `team_preambles` and `players[].team` | `scripting-and-protocols` / Engine Config and `GAME_DATA` JSON Schema |
| `ynwa-repository/src/fs_team_storage_tests.rs`, `fs_compiled_team_repository_tests.rs` | `FsTeamStorage` round-trips 11x7 teams without reading/writing `preamble.fs`; `FsCompiledTeamRepository` compiles all 4 real teams (`arsenal`, `bournemouth`, `coventry`, `derby`) | `scripting-and-protocols` / TeamRepository Contract and Filesystem Team Layout |
| `ynwa-football/src/tests/world_builder_tests.rs`, `ynwa-football/src/lib.rs` tests | Strict `FootballWorldBuilder` builds real teams without placeholder fallback and fails on missing system preamble | `football-rules` / FootballWorldBuilder Error Policy |
| `ynwa-integration-testing/tests/scenarios.rs`, `loader_tests.rs` | All 106 integration scenarios (including the 25 inlined throw-in scenarios) pass without `preamble.fs` | `integration-testing` / Scenario Directory Layout & Deterministic Execution |
| `ynwa-script-tests/tests/*.rs` | All dispatch, stdlib, orientation, and registry tests run against `core.lua` + `stdlib.lua` without `team_a.lua` / `team_b.lua` fixtures | `scripting-and-protocols` / Script Testing Infrastructure |
| `ynwa-app-service/src/fs_team_service_tests.rs`, `simulation_service_tests.rs` | `get_team`/`save_team`/`check_team` operate without `preamble`; `check_team` returns `CheckDiagnosticLocation { player, handler }` for handler errors and warnings and rejects malformed rosters upfront | `desktop-app` / Async Team Load and Save Service & Compilation Check Service |
| `ynwa-app/src-tauri/src/dto_tests.rs`, `commands_tests.rs` | Serialized DTOs omit `preamble` and serialize `CheckDiagnosticLocationDto` as `{ player, handler }` | `desktop-app` / IPC Team Editor Commands and Frontend API |
| `ynwa-app` Vitest unit tests (`CodeEditorPane.test.ts`, `FootballScriptEditor.test.ts`, `codeModel.test.ts`, `session.test.ts`, `footballScriptLanguage.test.ts`, `inlineText.test.ts`, `EditorScreen.test.ts`, `api/*.test.ts`) + Playwright E2E (`e2e/team-editor.spec.ts`) | Two-tab code editor ("Игра", "Стандарты"), no preamble tab/editor, `{ player, handler }` error formatting, 26-keyword highlighting (`block`/`use` unhighlighted), help docs without `block`/`use`, and full E2E edit/check/save/revert flow | `desktop-app` / Team Editor UI, Help, Syntax Highlighting, and IPC |

