# Design: `task-based-team-editor`

## Context

Changes 1 (`remove-team-preambles`) and 2 (`task-template-library`) introduced the standalone `ynwa-tasks` crate (`TaskTemplate`, `Task`, `PlayerTasks`, `TeamTasks`, placeholder parsing, `let`-prefix expansion, validation, and team compilation), `TaskTemplateStorage`, `TasksTomlDto`, and the 24 built-in templates in `templates/`. However, `FsTeamStorage` and `FsCompiledTeamRepository` still read/write 7 `*.fs` files per player and compile through `ynwa-fs-compiler::team`, the 4 built-in teams still use `*.fs` files, CLI tools do not accept a templates path, `ynwa-app-service` / `src-tauri` still expose raw `PlayerHandlers` and `check_team`, and `ynwa-app` still renders the raw-code `CodeEditorPane` with manual Check/Save/Revert buttons and soft-cap skill editing.

Change 3 performs the full end-to-end cutover across repository, compiler, CLI tools, application service, Tauri IPC, and desktop Team Editor UI—leaving no compatibility shims or dead legacy code—while keeping the 106 integration scenarios decoupled for Change 4 (`migrate-integration-scenarios`).

## Goals / Non-Goals

**Goals:**
- Switch team persistence and compilation completely to `players/<NN>/tasks.toml` + `TaskTemplateStorage` + `ynwa-tasks`.
- Enforce strict `skill_budget` validation on both load and save in `TeamLoadMode::Strict` so invalid/over-budget production teams never enter the editor or matches.
- Delete `ynwa-fs-compiler::team` and all superseded `check_team` / `PlayerHandlers` / `CodeEditorPane` / over-budget UI / pitch-error-badge code so zero legacy tech debt remains.
- Migrate all 4 built-in teams (`arsenal`, `bournemouth`, `coventry`, `derby`) and the 2 synthetic `ynwa-integration-testing` fixtures (`valid`, `failing`) to `tasks.toml`.
- Wire `templates/` path configuration across `ynwa-simulator`, `ynwa-player`, `tools/tournament.py`, `tools/run_tournament.sh`, `ynwa-integration-testing`, `ynwa-football` tests, and `ynwa-app/src-tauri`.
- Implement the task-based center pane (`TasksEditorPane`), "Изменить задание" modal (`TaskPickerModal`), hard-cap `SkillsInspectorPane`, and serialized/coalesced auto-save lifecycle in `ynwa-app`.
- Achieve thorough, parameterized unit, integration, and E2E test coverage across every changed layer.

**Non-Goals:**
- Migrating the 106 scenarios in `ynwa-integration-testing/scenarios/` (deferred to Change 4; only `tests/scenarios.rs::run_all_scenarios` and `tests/replay.rs::recorded_scenario_replays_equivalently` are temporarily `#[ignore]`d).
- Implementing the "Шаблоны" tab, template create/edit modal, `save_template`, or `check_template` (deferred to Change 5).
- Validating user-typed parameter values on the frontend or replacing text `<input>` fields with typed visual widgets (deferred to the DB/typed-params phase).
- Updating `HandlersSvg.svelte` or `context/user-docs/` unless directly broken by deleted symbols.

## Decisions

### 1. Repository Storage, Strict Budget Validation, and Lazy Template Loading (`ynwa-repository`)
- **`FsPlayerData`:** Replace `handlers: PlayerSource` with `tasks: ynwa_tasks::PlayerTasks`.
- **`FsTeamStorage::load_team` / `save_team`:**
  - Read and write `players/<NN>/tasks.toml` via `TasksTomlDto` (removing `#[allow(dead_code)]` on `TasksTomlDto` and deleting `read_string`, `read_optional_string`, `write_string`).
  - Both `TeamLoadMode::Strict` and `TeamLoadMode::PartialFixture` require `tasks.toml` with all 7 handler sections present (no `decision: stop` defaulting).
  - In `TeamLoadMode::Strict`: validate all players' skills against `skill_budget` via `ynwa_core::skill_budget::validate_team_budget` on **both** `load_team` (returning `Err(String)` when corrupted/non-step-10/over-budget on disk) and `save_team` (returning `Err(FsStorageError::InvalidInput(...))`).
  - In `TeamLoadMode::PartialFixture`: retain only `10..=100` rate bounds (no step-10 or budget enforcement) because 8 existing scenarios in `ynwa-integration-testing/scenarios/` use non-step-10 rates (`94`, `73`).
- **`FsCompiledTeamRepository`:**
  - Signature: `FsCompiledTeamRepository::new(storage: FsTeamStorage, templates: TaskTemplateStorage, config: AnalysisConfig)`.
  - `TaskTemplateStorage` holds only `PathBuf` (`Send + Sync + Clone`, zero shared mutable state), so concurrent `spawn_blocking` match runs have no threading hazards.
  - **Lazy template loading:** Collect the sorted unique `template_id` set across all `Task::Templated` slots in the loaded `FsTeamData`. If empty (e.g., all-inline scenarios), skip reading `templates/` altogether. For each referenced `template_id`, check if `<templates_dir>/<id>.toml` exists (after `validate_template_id`):
    - If `template_id` is invalid or file is missing (`NotFound`), omit it from the `HashMap<String, TaskTemplate>` so `ynwa_tasks::compile_team` / `compile_partial_team` produces the canonical `TeamTaskDiagnostic::UnknownTemplate { location, template_id }` diagnostics tagging every affected `(player, handler)` slot.
    - If the file exists but fails to read/parse (corrupted TOML), return that storage error immediately.
  - Delegate compilation to `ynwa_tasks::compile_team` (`Strict`) or `ynwa_tasks::compile_partial_team` (`PartialFixture`) and format `TeamTaskDiagnostic` (`Source`, `UnknownTemplate`, `Roster`) into readable multi-line error strings.
- **Alternative considered:** Eager `TaskTemplateStorage::list_templates()` on every `load_team`. Rejected because one corrupted unused template file or an absent `templates/` dir would break unrelated teams and all-inline test fixtures.

### 2. Compiler Crate Cleanup & Script Tests (`ynwa-fs-compiler`, `ynwa-script-tests`)
- Delete `ynwa-fs-compiler/src/team/` (`mod.rs`, `team_tests.rs`) and `pub mod team;` from `ynwa-fs-compiler/src/lib.rs`.
- Add `ynwa-tasks` to `ynwa-script-tests/Cargo.toml` and migrate `ynwa-script-tests/tests/fs_team_assembly.rs` to compile an 11x7 `TeamTasks` (mixing `Task::Templated` with parameter overrides and `Task::InlineCode`) through `ynwa_tasks::compile_team` and execute all 7 handlers in the Lua VM.

### 3. Built-in Teams & Integration Testing Transition
- Convert `teams/{arsenal,bournemouth,coventry,derby}/players/{01..11}` from 7 `*.fs` files to one `tasks.toml` per player using matching templates from `templates/` (and `kind = "code"` for genuinely bespoke slots) and delete all `*.fs` files under `teams/`. Verify all 4 teams compile with zero errors and zero warnings and build cleanly via `FootballWorldBuilder`.
- In `ynwa-integration-testing`:
  - Add `templates_path: PathBuf` (default `../templates`) and `ScenarioLoader::with_templates_path(...)` to `loader.rs`.
  - Migrate the 2 synthetic fixtures `tests/fixtures/valid` and `tests/fixtures/failing` (4 `tasks.toml` files total) and delete their `*.fs` files so all unit tests (`loader_tests`, `runner_tests`, `scenario_tests`) stay active and green.
  - Replace `loader_tests::partial_fixture_defaults_missing_handlers` with tests verifying missing `tasks.toml` / missing handler section errors, and update `football_script_compile_error_fails_the_load` to corrupt `tasks.toml`.
  - Temporarily add `#[ignore = "pending migrate-integration-scenarios"]` to `tests/scenarios.rs::run_all_scenarios` and `tests/replay.rs::recorded_scenario_replays_equivalently`.

### 4. CLI Flags & Desktop Paths
- `ynwa-simulator`: add `--templates <dir="templates">` (duplicate check, passed to `TaskTemplateStorage::new(&cli.templates_path)`).
- `ynwa-player`: add `--templates <dir="templates">` (duplicate check, forbidden with `--replay`, passed to `TaskTemplateStorage::new(&cli.templates_path)`).
- `tools/tournament.py` & `tools/run_tournament.sh`: add `--templates` (default `templates`), validate `Path(args.templates_dir).is_dir()`, forward `--templates` to `ynwa-simulator`.
- `ynwa-app/src-tauri/src/config.rs`: extend `AppPaths` with `templates_dir: PathBuf`, `resolve_templates_dir(env_value)` (`YNWA_TEMPLATES_DIR`, fallback `../../templates`), and wire `AppState { team_service, template_service, simulation_service }`.

### 5. Application Service & Tauri IPC Contracts (`ynwa-app-service`, `ynwa-app/src-tauri`)
All public types in `ynwa-app-service` remain strictly service-owned (zero `pub use` or exposure of `ynwa-tasks`, `ynwa-repository`, `ynwa-fs-compiler`, or `ynwa-core` types):
- **Domain contracts (`contracts.rs`):**
  - `TaskGroup { Play, SetPiece }`
  - `TaskTemplate { id: String, name: String, group: TaskGroup, description: String, code: String }`
  - `Task::Templated { template_id: String, params: BTreeMap<String, String> } | Task::InlineCode { code: String }`
  - `PlayerTasks { i_have_ball: Task, ball_is_free: Task, team_has_ball: Task, opponent_has_ball: Task, i_have_set_piece: Task, team_has_set_piece: Task, opponent_has_set_piece: Task }`
  - `TeamPlayer` replaces `handlers: PlayerHandlers` with `tasks: PlayerTasks`.
  - `TaskTemplateService` trait (`#[async_trait]`) with `async fn list_templates(&self) -> Result<Vec<TaskTemplate>, ServiceError>`, implemented by `FsTaskTemplateService::new(templates_dir)`.
  - `CheckTaskCodeRequest { code: String, player_number: Option<u32> }`, `CodeDiagnostic { severity: DiagnosticSeverity, line: u32, col: u32, message: String }`, `CheckTaskCodeResult { errors: Vec<CodeDiagnostic>, warnings: Vec<CodeDiagnostic> }`.
  - `SimulationService` replaces `check_team` with `check_task_code(&self, request: CheckTaskCodeRequest) -> Result<CheckTaskCodeResult, ServiceError>`.
  - `LocalSimulationService::new(teams_dir, templates_dir, preambles_dir)` / `with_config(...)` validates `player_number` (if `Some(n)` and `!(1..=11).contains(&n)`, returns `ServiceError::InvalidInput`) and calls `ynwa_tasks::validate_inline_code(&request.code, &config, request.player_number)` on `spawn_blocking`.
  - Note on `FsTeamService::get_team`: since `FsTeamStorage::load_team` in strict mode validates `validate_team_budget`, corrupted or over-budget teams on disk automatically fail `get_team` with `ServiceError::Storage(...)`. `FsTeamService::save_team` validates skills via `validate_team_skills` (returning `InvalidInput`) and delegates persistence to `FsTeamStorage::save_team`.
- **Tauri DTOs (`src-tauri/src/dto.rs`) & TypeScript (`ynwa-app/src/api/types.ts`):**
  - `TaskDto`: internally tagged `#[serde(tag = "kind", rename_all = "snake_case")]` with `Template { template_id: String, params: BTreeMap<String, String> }` and `Code { code: String }`, mirrored in TS as a discriminated union `Task`.
  - `TaskGroupDto`: `#[serde(rename_all = "lowercase")]` (`"play" | "setpiece"`).
  - `TaskTemplateDto { id, name, group, description, code }`.
  - `PlayerTasksDto` with the 7 `TaskDto` fields.
  - `CheckTaskCodeRequestDto { code, player_number }`, `CodeDiagnosticDto { severity, line, col, message }`, `CheckTaskCodeResultDto { errors, warnings }`.
  - Commands registered in `lib.rs`: `list_teams`, `run_match`, `get_team`, `save_team`, `get_skill_budget_rules`, `list_templates`, `check_task_code`.
  - Frontend API modules: `src/api/teams.ts`, `src/api/templates.ts` (`listTemplates`), `src/api/simulation.ts` (`runMatch`, `checkTaskCode`).

### 6. Frontend Task Editor Architecture (`ynwa-app`)
- **Description placeholder splitting (`src/editor/tasksModel.ts`):**
  - Lightweight pure TS helper (~25 lines) splitting `template.description` on `{...}` into `Text | Param { name, defaultValue } | Ref { name }` segments matching `ynwa-tasks/src/placeholders.rs` rules (`{let <ident> = <default>}` -> `Param`, other non-empty `{...}` -> `Ref`, empty `{}` or unclosed `{` -> `Text`), keeping `TaskTemplateDto` clean (5 fields, no backend-computed `description_parts`).
  - Helper `expandTemplateSource(template, params)` builds `let <name> = <override_or_default>\n...` + `template.code` for the "Взять код текущего шаблона" button in the Direct Code tab.
  - Helper `resolveParamValue(params, name, defaultValue)` returns `params[name] ?? defaultValue` for both `<input>` values and read-only `{name}` back-references.
  - Helper `filterTemplatesForModal(templates, filter, currentTemplateId)` filters by `play | setpiece | all` while always keeping `currentTemplateId` in the returned list (preserving deterministic order).
- **Center Pane (`TasksEditorPane.svelte`):**
  - Two tabs: `Задания игрока №${N}` (`play`) and `Стандарты игрока №${N}` (`setpiece`), no `#NN` pill, no "Шаблоны" tab, no global errors panel.
  - Multi-open accordion (all 4 play handlers and all 3 set-piece handlers open by default) showing situation titles, collapsed summary preview (template name, missing-template fallback, or `[Код] <first non-empty line>`), and an "Изменить задание" button (`stopPropagation`).
  - Open card body:
    - `kind === 'template'`: badge + template name (or missing-template fallback if `template_id` not in loaded `templates`), followed by inline description flow with `<input>` elements editing only the value (updating local draft on `input` so read-only `{name}` refs update live, and committing auto-save on `blur` only if the value actually changed since focus/last commit — no debounce). Also exposes a `flushPendingParamEdit()` callback/hook or `EditorScreen` tracks pending param edit state so clicking "Назад" while an `<input>` is still focused flushes it before exiting.
    - `kind === 'code'`: badge + read-only highlighted FootballScript code block (reusing CodeMirror in read-only mode or the existing tokenizer/highlighter with line-number gutter).
- **Task Selection Modal (`TaskPickerModal.svelte`):**
  - Opens for `(playerNumber, handlerId, currentTask)` with two tabs: «Выбор шаблона» (default when current task is `template`) and «Прямой код» (default when current task is `code`).
  - «Выбор шаблона» tab:
    - Filter bar `Игра | Стандарт | Все`, defaulting to the slot's group (`play` or `setpiece`).
    - Current assigned template is always shown in the list with a `текущий` badge regardless of filter.
    - Split-view right preview: selected template name + collapsible «Описание» (open by default, rendering formatted placeholder values) and collapsible «Код» (closed by default, read-only highlighted code).
    - Confirm («Выбрать»): if `selectedTemplateId === currentTemplateId` (and current task was `template`), preserves existing `params` unchanged; if different template (or switching from `code`), sets `{ kind: 'template', template_id: selectedTemplateId, params: {} }`. Triggers auto-save only if the task actually changed.
  - «Прямой код» tab:
    - Subbar with "Взять код текущего шаблона" button (visible only when current task is `template` AND that template exists in the library), replacing the editor buffer with `expandTemplateSource(currentTemplate, currentTask.params)`.
    - Two-column area: `FootballScriptEditor` (CodeMirror 6) on the left + `HelpInspectorSections` sidebar on the right (reusing existing `HelpInspectorSections.svelte`, both sections collapsed by default, independently toggleable).
    - Collapsible diagnostics drawer («Ошибки компиляции») showing both errors and warnings (with `стр. L: message` when `line > 0`, or `message` when `line === 0`).
    - «Проверить» calls `checkTaskCode({ code, player_number: playerNumber })`, opens drawer, updates status (`✓` / `!` / `•`).
    - «Применить» always runs `checkTaskCode({ code, player_number: playerNumber })` (with stale-request sequence guard so closing/re-editing cancels stale responses): if `errors.length > 0`, opens the drawer and blocks apply; if `errors.length === 0` (even when `warnings.length > 0`), applies `{ kind: 'code', code }`, closes modal, and triggers auto-save. On IPC failure of `checkTaskCode`, surfaces the error modal cleanly without closing the task modal.
- **Auto-Save Controller (`src/editor/autoSave.ts` / `session.ts`):**
  - Serialized + coalescing single-flight queue:
    - At most one `saveTeam` IPC call is in flight at any time.
    - Calling `enqueue(latestTeam)` when idle immediately starts `saveTeam(teamId, cloneTeam(latestTeam))`.
    - Calling `enqueue(newerTeam)` while a save is in flight stores `pendingTeam = cloneTeam(newerTeam)` (overwriting any older queued snapshot); when the in-flight promise settles, if `pendingTeam` exists, it immediately fires one follow-up `saveTeam` with `pendingTeam` (no debounce).
    - Tracks `inFlight`, `lastSaveFailed`, and `waitForIdle()` promise.
    - If a save fails: sets `lastSaveFailed = true`, emits error to show `EditorErrorModal`, and clears any queued snapshot only? No—if no newer edit arrived, keep `lastSaveFailed = true`; if a newer edit succeeds later, reset `lastSaveFailed = false`.
  - **Exit ("Назад") behavior:**
    1. Flush any dirty focused parameter `<input>` (which enqueues a save if changed).
    2. If an auto-save is currently in flight, await it to settle; if it succeeds, exit to Home; if it fails, stay in editor and show `EditorErrorModal` (setting `lastSaveFailed = true`).
    3. If idle and `lastSaveFailed === true`, open `EditorConfirmModal` ("Выйти из редактора?" / unsaved changes warning): Cancel stays in editor, Confirm exits to Home.
    4. If idle and `!lastSaveFailed`, exit immediately (incrementing `loadSeq` so stale load responses are discarded).
- **Tactical Pitch (`TacticalPitchPane.svelte`, `pitchRenderer.ts`):**
  - Remove `errorPlayerNumbers` prop, parameter, red canvas badge drawing, and `pitch-taker-error-dot`.
  - Split live preview from commit: `onPositionsPreview(team)` updates draft during `pointermove` without saving; `onPositionsCommit(team)` fires on `pointerup` / `pointercancel` (only if the cell actually changed during the drag) and on set-piece taker swap, triggering auto-save once per gesture.
- **Skills Inspector (`SkillsInspectorPane.svelte`, `skillsModel.ts`):**
  - Add pure helper `canSelectSkillTier(team, playerNumber, skillId, tier, rules): boolean` returning `true` when `skill_budget === null` or `currentTeamCost - currentSkillCost + targetSkillCost <= skill_budget`.
  - Disable every cube where `!canSelectSkillTier(...)` (`disabled` attribute + non-clickable guard in click handler).
  - Remove all `overBudget` / `overflow` / `data-over-budget` / `.is-over` logic and styles.

## Legacy Removal & Tech-Debt Audit

To prevent dead code or half-migrated remnants, the following obsolete items MUST be deleted completely in this change:
- **Rust (`ynwa-fs-compiler`):** `src/team/mod.rs`, `src/team/team_tests.rs`, `pub mod team;` in `src/lib.rs`.
- **Rust (`ynwa-repository`):** `*.fs` reading/writing helpers (`read_string`, `read_optional_string`, `write_string`) in `fs_team_storage.rs`; `#[allow(dead_code)]` on `TasksTomlDto` in `dto.rs`.
- **Rust (`ynwa-app-service`):** `src/roster_validation.rs`, `src/handlers.rs` (replaced by task mapping inside `fs_team_service.rs`), `PlayerHandlers`, `HandlerId`, `CheckPlayerSource`, `CheckTeamRequest`, `CheckTeamResult`, `CheckDiagnostic`, `CheckDiagnosticLocation`, `SimulationService::check_team`.
- **Rust (`ynwa-app/src-tauri`):** `commands::check_team`, `PlayerHandlersDto`, `HandlerIdDto`, `CheckPlayerSourceDto`, `CheckTeamRequestDto`, `CheckTeamResultDto`, `CheckDiagnosticDto`, `CheckDiagnosticLocationDto`.
- **Data files:** all 308 `teams/{arsenal,bournemouth,coventry,derby}/players/*/*.fs` files and all 28 `ynwa-integration-testing/tests/fixtures/{valid,failing}/teams/*/players/*/*.fs` files.
- **Frontend (`ynwa-app`):**
  - Files to delete: `src/components/CodeEditorPane.svelte`, `src/components/CodeEditorPane.test.ts`, `src/components/codeEditorTestUtils.ts`, `src/editor/codeModel.ts`, `src/editor/codeModel.test.ts`.
  - Dead exports/code to delete: `ERRORS_PANE_*`, `CODE_AREA_MIN_HEIGHT`, `HORIZONTAL_SPLITTER_HEIGHT`, `clampErrorsPaneHeight` from `src/editor/layout.ts` (and its tests); `CheckButtonState`, `toCheckTeamRequest`, `getErrorPlayerNumbers`, `hasCodeChanged`, `applyCheckResult`, `applyCheckFailure`, `applyRevert` from `src/editor/session.ts`; `errorPlayerNumbers` from `TacticalPitchPane.svelte` and `pitchRenderer.ts`; `overBudget` / `overflow` / `editor-right-rail-over-budget` / Check/Save/Revert buttons & `revertConfirmOpen` from `EditorScreen.svelte` and `SkillsInspectorPane.svelte`; `checkTeam`, `CheckTeamRequest`, `CheckPlayerSource`, `CheckTeamResult`, `CheckDiagnosticLocation`, `PlayerHandlers` from `src/api/*`; obsolete i18n keys in `src/i18n/ru.ts`; obsolete CSS selectors in `src/styles/editor.css` (`.editor-toolbar-actions`, `.editor-check-btn`, `.editor-check-error-dot`, `.editor-save-btn.is-over-budget`, `.editor-right-rail-over-budget`, `.pitch-taker-error-dot`, `.handler-acc-err-badge`, `.row-splitter`, `.errors-section`, `.inspector-team-budget.is-over`).

## Test strategy

Every new behavior, internal boundary, and edge case is covered by targeted, preferably parameterized tests tracing directly to the spec requirements:

1. **`ynwa-repository` (`fs_team_storage_tests.rs`, `fs_compiled_team_repository_tests.rs`):**
   - `FsTeamStorage` round-trip of `tasks.toml` (mixing `Templated` with/without `params` and `InlineCode`, including invalid draft code/params) -> traces to `scripting-and-protocols` *FsTeamStorage lists, loads, and saves task-based team directories*.
   - Strict-mode `load_team` and `save_team` parameterized rejection of over-budget teams and non-step-10 skills (while unlimited budget with step-10 skills succeeds), and `PartialFixture` allowing non-step-10 rates `10..=100` without budget validation -> traces to `scripting-and-protocols` & `desktop-app` *Async Team Load and Save Service*.
   - Missing `tasks.toml` and missing individual handler sections rejected in **both** `Strict` and `PartialFixture` modes (no `decision: stop` defaulting) -> traces to `scripting-and-protocols` *Missing player tasks.toml or missing handler section fails team loading*.
   - `FsCompiledTeamRepository` lazy template loading: team with only `InlineCode` loads cleanly even when `templates_dir` is absent or contains an unrelated corrupted `.toml`; team with `Templated` tasks resolves referenced templates and compiles all 11x7 scripts; missing referenced `template_id` reports `UnknownTemplate` with `(player, handler)`; corrupted referenced template `.toml` reports parse error; compilation error inside code or parameter override reports compensated diagnostics -> traces to `scripting-and-protocols` *FsCompiledTeamRepository loads referenced templates lazily and compiles teams via ynwa-tasks*.
   - Built-in workspace teams integration test loading all 4 teams (`arsenal`, `bournemouth`, `coventry`, `derby`) against workspace `templates/` via `FsCompiledTeamRepository` with zero errors -> verifies team migration.

2. **`ynwa-script-tests` (`tests/fs_team_assembly.rs`):**
   - Full 11x7 `TeamTasks` mixing `Task::Templated` (with parameter overrides) and `Task::InlineCode` compiled via `ynwa_tasks::compile_team` and executed across all 7 handlers in the real Lua VM -> verifies compiler-to-tasks cutover and `architecture` dependency graph.

3. **CLI & Tooling (`ynwa-simulator/src/cli_tests.rs`, `runner_tests.rs`; `ynwa-player/src/cli_tests.rs`; `tools/tournament.py` tests if any / validation test; `ynwa-football` tests; `ynwa-integration-testing` unit tests):**
   - `ynwa-simulator`: default `--templates = "templates"`, custom `--templates`, duplicate `--templates` rejection, missing value rejection, runner end-to-end with `templates` -> traces to `simulator-cli`.
   - `ynwa-player`: default `--templates = "templates"`, custom `--templates`, duplicate `--templates` rejection, `--templates` combined with `--replay` rejection -> traces to `player-client`.
   - `tools/tournament.py`: default `--templates`, missing `--templates` directory rejected, `--templates` forwarded to `ynwa-simulator` -> traces to `tournament`.
   - `ynwa-integration-testing`: `loader_tests`, `runner_tests`, `scenario_tests` passing against migrated `tests/fixtures/{valid,failing}`, including `with_templates_path`, compile error in `tasks.toml`, and missing `tasks.toml` / missing section errors.

4. **`ynwa-app-service` (`fs_team_service_tests.rs`, `fs_task_template_service_tests.rs`, `simulation_service_tests.rs`):**
   - `FsTeamService`: `get_team` / `save_team` round-trip with `PlayerTasks` (`Templated` + `InlineCode`), `get_team` rejecting over-budget / non-step-10 on-disk teams as `ServiceError::Storage`, `save_team` rejecting over-budget / non-step-10 / `skill_budget` mutation as `ServiceError::InvalidInput` -> traces to `desktop-app` *Async Team Load and Save Service*.
   - `FsTaskTemplateService`: `list_templates` returns sorted service-owned `TaskTemplate`s, returns `ServiceError::Storage` on missing/corrupted directory -> traces to `desktop-app` *Async Task Template Listing Service*.
   - `LocalSimulationService`: `run_match` with `templates_dir` compiles and runs task-based teams (and fails cleanly with `ServiceError::Simulation` on missing template); `check_task_code` parameterized over valid code, empty code, self-in-teammates warning with matching `player_number`, no self warning with non-matching or `None` `player_number`, syntax/semantic errors without `location`, and out-of-range `player_number` (`0`, `12`) returning `ServiceError::InvalidInput` -> traces to `desktop-app` *Local Batch Simulation Service* & *Task Inline Code Check Service*.
   - Public-surface boundary check ensuring zero `ynwa-tasks` / `ynwa-repository` / `ynwa-core` / `ynwa-fs-compiler` types are re-exported or exposed in `ynwa-app-service` -> traces to `architecture` *Service-Owned Application Service Boundary*.

5. **`ynwa-app/src-tauri` (`config_tests.rs`, `dto_tests.rs`, `commands_tests.rs`):**
   - `resolve_templates_dir` / `resolve_app_paths` for unset, empty, whitespace, and explicit `YNWA_TEMPLATES_DIR` -> traces to `desktop-app` *Templates Directory Resolution*.
   - Round-trip serde & `From` conversion tests for `TaskDto` (`template` and `code` variants), `PlayerTasksDto`, `TaskTemplateDto`, `CheckTaskCodeRequestDto`, `CheckTaskCodeResultDto`, `CodeDiagnosticDto` -> traces to `architecture` *IPC DTO and Structured Error Translation Boundary*.
   - Command handler delegation & error-mapping tests for `get_team`, `save_team`, `list_templates`, `check_task_code` -> traces to `desktop-app` *IPC Team Editor Commands and Frontend API*.

6. **Frontend Unit Tests (`ynwa-app` Vitest):**
   - `src/api/{teams,templates,simulation}.test.ts`: IPC command names and payload/return shapes for `getTeam`, `saveTeam`, `listTemplates`, `checkTaskCode`.
   - `src/editor/tasksModel.test.ts`: parameterized `{...}` description splitting (Cyrillic, `{let x = 3}`, `{let targets = teammates[6, 7]}`, `{ref}`, unknown `{other}`, empty `{}`, stray `{`, unclosed `{`), `expandTemplateSource` (defaults, overrides, extra keys ignored, empty params), `filterTemplatesForModal` (`play`, `setpiece`, `all`, current template always included even from opposite group), `applyTemplateSelection` (different template resets `params`, same template preserves `params`), missing-template handling.
   - `src/editor/skillsModel.test.ts`: parameterized `canSelectSkillTier` across exact budget boundary, over-budget tiers, lower tiers, current tier, and unlimited (`null`) budget.
   - `src/editor/autoSave.test.ts`: single-flight serialization, coalescing multiple rapid edits into one follow-up call with latest snapshot, `waitForIdle`, error state tracking and recovery on subsequent successful save.
   - Component tests (`TasksEditorPane.test.ts`, `TaskPickerModal.test.ts`, `SkillsInspectorPane.test.ts`, `TacticalPitchPane.test.ts`, `EditorScreen.test.ts`, `App.test.ts`):
     - `TasksEditorPane`: player-scoped tab headers, switching play/set-piece tabs & players, inline `<input>` editing updating `{ref}` live and committing only on `blur`, read-only code preview, missing-template fallback.
     - `TaskPickerModal`: group filter default & switching, current template visibility across filters, collapsible description & code previews, same-template param preservation vs new-template reset, Direct Code tab "Взять код текущего шаблона" visibility & expansion, side `HelpInspectorSections` rendering & toggling, "Проверить" and "Применить" with errors (blocking), warnings-only (non-blocking), clean code, and stale-check race guard.
     - `SkillsInspectorPane`: disabled cubes above `skill_budget`, enabled affordable cubes triggering click callback, unlimited team keeping all cubes enabled, no over-budget DOM state.
     - `TacticalPitchPane`: drag previews live without committing, commits once on `pointerup` only when cell changed, taker swap commits immediately, zero compiler-error badges rendered.
     - `EditorScreen`: parallel initial load (`getTeam` + `getSkillBudgetRules` + `listTemplates`), toolbar containing only `display_name` and "Назад", right panel containing only skills (no help, no red rail dot), auto-save serialization/coalescing across all edit sources, Back awaiting in-flight save, Back prompting confirmation only after failed save, error modals for load/check/save failures, stale load discard after exit.

7. **Frontend Verification & E2E (`ynwa-app` Playwright + Benchmark):**
   - `e2e/team-editor.spec.ts` + updated `e2e/tauri-mock.ts`: end-to-end user journeys for loading team + templates, switching players/tabs, editing inline template parameters (auto-save on blur), switching template via modal with filter & preview, switching to Direct Code with "Взять код текущего шаблона" + side help + check error blocking + warning non-blocking apply, pitch drag auto-save on release, set-piece taker swap auto-save, hard-cap skill click auto-save, and Back exit (clean, awaiting in-flight save, and confirm after failed save).
   - Run `npm --prefix ynwa-app run check`, `npm --prefix ynwa-app test`, `npx --prefix ynwa-app vitest bench --run --reporter=verbose` (before and after comparison), and `npm --prefix ynwa-app run test:e2e`, plus full Rust `cargo test`, `cargo clippy --all-targets`, and `cargo fmt --check` (including `ynwa-app/src-tauri`).

## Risks / Trade-offs

- **Temporary ignored scenario tests:** `tests/scenarios.rs::run_all_scenarios` and `tests/replay.rs::recorded_scenario_replays_equivalently` are `#[ignore]`d during Change 3 so the 106 scenario trees do not bloat this change. *Mitigation:* `tests/fixtures/{valid,failing}` are migrated immediately in Change 3 so all harness unit tests continue running, and Change 4 (`migrate-integration-scenarios`) immediately converts all 106 scenarios and removes both `#[ignore]` attributes.
- **Unvalidated inline text parameter edits in Stage 1:** Users can type syntactically broken FootballScript or clear a parameter `<input>`, and auto-save persists it without running the compiler (failing only on match launch). *Mitigation:* Explicitly accepted Stage 1 trade-off documented in `context/arch/task-based-play.md`, to be eliminated once typed `ParamValue` visual controls are introduced.
- **Frontend/backend placeholder splitting duplication:** A ~25-line `{...}` splitter in `src/editor/tasksModel.ts` mirrors `ynwa-tasks/src/placeholders.rs`. *Mitigation:* Parameterized unit tests in `tasksModel.test.ts` mirror every edge case of `placeholders_tests.rs`, and the helper stays localized to one file ready for removal when typed params arrive.
- **Large refactor surface:** Removing `ynwa-fs-compiler::team`, `check_team`, `CodeEditorPane`, and over-budget UI touches many crates and files. *Mitigation:* Execute strictly in bottom-up layers (repository -> compiler/tests/teams/CLIs -> service/IPC -> frontend), verifying compiler + clippy + unit tests at each boundary and auditing for orphaned symbols/CSS/i18n keys at the end.

