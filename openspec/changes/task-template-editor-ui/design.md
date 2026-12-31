# Design

## Context

Changes 1-4 already delivered the full domain and storage foundation for task templates:
- `ynwa-tasks::validate_template(&TaskTemplate, &AnalysisConfig)` expands `{let ...}` declarations from `description` onto `code`, runs `ynwa-fs-compiler` with `current_player = None`, allows empty `code`, and compensates diagnostic spans (`line = 0, col = 0` for prefix diagnostics; 1-based line numbers relative to `code` otherwise).
- `ynwa-repository::TaskTemplateStorage` provides pure filesystem persistence (`list_templates`, `load_template`, `save_template`) validating ASCII `[a-z0-9_-]` `template_id` and non-blank `name`, without deletion or compiler coupling.
- `ynwa-app-service` already defines `TaskTemplateService` (`list_templates`), `FsTaskTemplateService`, `CodeDiagnostic`, and `DiagnosticSeverity`, and already depends on `ynwa-tasks`, `ynwa-repository`, `ynwa-football`, and `ynwa-fs-compiler`.
- `ynwa-app` already has `EditorScreen.svelte`, `TasksEditorPane.svelte`, `TaskPickerModal.svelte`, `FootballScriptEditor.svelte`, `HelpInspectorSections.svelte`, `EditorErrorModal.svelte`, and `src/editor/tasksModel.ts`.

Change 5 completes Stage 1 by wiring template check and save operations through `ynwa-app-service` -> `ynwa-app/src-tauri` -> `ynwa-app/src/api/templates.ts` and building the "Шаблоны" tab and Create/Edit Template modal.

## Goals / Non-Goals

**Goals:**
- Expose `check_template` and `save_template` on `TaskTemplateService` (`ynwa-app-service`) and in Tauri IPC (`ynwa-app/src-tauri`) while keeping strict service-owned boundaries (`openspec/specs/architecture/spec.md`).
- Guarantee template validity on both client and backend: non-blank trimmed `name`, case-insensitive uniqueness of `name`, valid existing `id` on update, generated lowercase UUID v4 `id` on create, and zero compiler errors (warnings allowed).
- Provide the "Шаблоны" tab in `TasksEditorPane.svelte` and the Create/Edit Template modal (`TemplateEditorModal.svelte`) reusing `FootballScriptEditor` and `HelpInspectorSections`.
- Sort template lists consistently by `name` (`localeCompare('ru')`, `id` tie-break) in both the "Шаблоны" tab and `TaskPickerModal.svelte`.
- Maintain full unit and Playwright E2E test coverage without regressing match playback performance.

**Non-Goals:**
- Template deletion (`🗑`), public/private template separation, cloning templates, or saving inline code directly as a template (all explicitly deferred beyond Stage 1 in `context/arch/task-based-play.md`).
- Strict `{let ...}` placeholder validation or typed `ParamValue` widgets.
- Changes to `ynwa-tasks`, `ynwa-repository`, `ynwa-fs-compiler`, or `openspec/specs/architecture/spec.md`.

## Decisions

### 1. Service Contracts and Shared Diagnostic Conversion (`ynwa-app-service`)

- Place both `check_template` and `save_template` on `TaskTemplateService` (not `SimulationService`) so all template lifecycle operations stay cohesive and `FsTaskTemplateService` reuses the exact same validation logic during `save_template`.
- Define service-owned request/response types in `ynwa-app-service/src/contracts.rs` and re-export them from `ynwa-app-service/src/lib.rs`:
  - `CheckTemplateRequest { pub description: String, pub code: String }`
  - `CheckTemplateResult { pub errors: Vec<CodeDiagnostic>, pub warnings: Vec<CodeDiagnostic> }`
  - `SaveTemplateRequest { pub id: Option<String>, pub name: String, pub group: TaskGroup, pub description: String, pub code: String }`
  - `TaskTemplateService::check_template(&self, request: CheckTemplateRequest) -> Result<CheckTemplateResult, ServiceError>`
  - `TaskTemplateService::save_template(&self, request: SaveTemplateRequest) -> Result<TaskTemplate, ServiceError>`
- Extract the `ynwa_fs_compiler::diagnostics::Diagnostic -> CodeDiagnostic` helper from `local_simulation_service.rs` into a dedicated crate-internal module `ynwa-app-service/src/diagnostics.rs` so both `local_simulation_service.rs` and `fs_task_template_service.rs` share it cleanly without exposing internals from `local_simulation_service`.
- **Rationale / Alternatives:** Putting `check_template` in `SimulationService` would split template operations across two services and duplicate validation wiring inside `FsTaskTemplateService`. Reusing `CodeDiagnostic` (without adding a `BlankName` variant) keeps `line = 0` unambiguous for `{let ...}` description-prefix diagnostics while letting the UI validate `name` inline with Russian i18n messages.

### 2. Backend Validation, UUID Generation, and Update Semantics (`FsTaskTemplateService`)

- Add `uuid = { version = "1", features = ["v4"] }` to `ynwa-app-service/Cargo.toml` (already present in the workspace ecosystem).
- `FsTaskTemplateService` stores both `templates_dir: PathBuf` and `storage: TaskTemplateStorage`.
- `check_template` runs `ynwa_tasks::validate_template` on `tokio::task::spawn_blocking` against `analysis_config(ynwa_football::DEFAULT_GRID_DIMENSIONS)` using a temporary `ynwa_tasks::TaskTemplate` with a non-blank sentinel `name` (since `check_template` validates `{ description, code }` only), converting compiler warnings and errors via `diagnostics::code_diagnostic`.
- `save_template` executes on `tokio::task::spawn_blocking`:
  1. Trims `name` (`request.name.trim()`) and `description` (`request.description.trim()`). Rejects blank `name` with `ServiceError::InvalidInput`.
  2. If `request.id` is `Some(ref id)`, validates `id` via `ynwa_repository::validate_template_id(id)` -> `ServiceError::InvalidInput`.
  3. Loads existing templates for uniqueness and existence checks: if `templates_dir.exists()`, calls `storage.list_templates().map_err(ServiceError::Storage)?`; if `!templates_dir.exists()`, uses an empty list (allowing first-time creation into a nonexistent directory, which `TaskTemplateStorage::save_template` creates).
  4. If `request.id` is `Some(ref id)` and no existing template matches `id`, rejects with `ServiceError::InvalidInput` (preventing client-chosen arbitrary IDs from creating files outside UUID generation).
  5. Enforces case-insensitive uniqueness of `name`: compares `trimmed_name.to_lowercase()` against every existing template whose `id` differs from `request.id.as_deref()`; rejects collisions with `ServiceError::InvalidInput`.
  6. Resolves the target `id`: uses the existing `id` on update, or generates a lowercase `Uuid::new_v4().to_string()` (looping if already present in `existing`) on create.
  7. Runs `ynwa_tasks::validate_template(&storage_template, &analysis_config(DEFAULT_GRID_DIMENSIONS))`: if `Err(errors)`, joins formatted messages and returns `ServiceError::InvalidInput` without writing to disk; if `Ok(_warnings)`, calls `storage.save_template(&storage_template)` (mapping `FsStorageError::InvalidInput -> ServiceError::InvalidInput`, `FsStorageError::Storage -> ServiceError::Storage`) and returns `Ok(contract_template)`.
- **Rationale / Alternatives:** Returning a union `Saved | ValidationFailed` from `save_template` would save one sub-millisecond compile on Save but complicate IPC DTOs and error channels. Keeping `check_template` + `save_template` (Pattern 1) mirrors `TaskPickerModal`'s `check_task_code` flow while guaranteeing the backend independently enforces all invariants.

### 3. Tauri IPC and Frontend API Boundary

- `ynwa-app/src-tauri/src/dto.rs` adds `CheckTemplateRequestDto`, `CheckTemplateResultDto`, `SaveTemplateRequestDto`, and conversions to/from `ynwa_app_service` types (`TaskGroupDto -> TaskGroup` is also added).
- `ynwa-app/src-tauri/src/commands.rs` adds `check_template` / `check_template_for_state` and `save_template` / `save_template_for_state`, registered in `tauri::generate_handler!` in `ynwa-app/src-tauri/src/lib.rs`.
- `ynwa-app/src/api/types.ts` mirrors `CheckTemplateRequest`, `CheckTemplateResult`, and `SaveTemplateRequest`.
- `ynwa-app/src/api/templates.ts` exports `checkTemplate(request)` and `saveTemplate(request)` calling `invoke('check_template', { request })` and `invoke('save_template', { request })`.

### 4. Frontend Pure Model Helpers (`ynwa-app/src/editor/tasksModel.ts`)

Add pure, unit-testable functions:
- `sortTemplatesByName(templates)`: returns a new array sorted via `a.name.localeCompare(b.name, 'ru') || a.id.localeCompare(b.id)`.
- Update `filterTemplatesForModal` to return results sorted with `sortTemplatesByName` so `TaskPickerModal` and the "Шаблоны" tab share the exact same ordering.
- `countTemplateUsages(team, templateId)`: counts all `(player, handler)` slots across `team.players` and `HANDLERS` referencing `templateId`.
- `validateTemplateName(name, templates, editingId)`: returns `'blank' | 'duplicate' | null` using `trim()` and case-insensitive `toLowerCase()` comparison excluding `editingId`.
- `upsertTemplate(templates, saved)`: replaces matching `id` in place or appends if new, returning a fresh array.

### 5. "Шаблоны" Tab and `TemplateEditorModal.svelte`

- **`TasksEditorPane.svelte`:**
  - Extends `activeTab` to `'play' | 'setpiece' | 'templates'` and adds the third tab button `data-testid="tasks-tab-templates"`.
  - Accepts `onCreateTemplate: () => void` and `onEditTemplate: (template: TaskTemplate) => void`.
  - Renders `data-testid="templates-pane"` with count (`Всего шаблонов: N`), `+ Создать` button (`data-testid="templates-create-btn"`), and sorted rows (`data-testid="template-row-${id}"`), each showing chevron, group badge (`Игра` / `Стандарт`), name, optional usage counter (`· N сл.` only when `N > 0`), and `✎` edit button (no delete button). Expanding a row renders formatted description lines via `parseDescriptionLines` (with parameter/reference pills matching `TaskPickerModal`, or `(пусто)` when blank).
- **`TemplateEditorModal.svelte`:**
  - Self-contained modal styled consistently with `TaskPickerModal.svelte` and `context/ui/team-editor-tasks.html`.
  - Fields:
    - Name input (`data-testid="template-modal-name-input"`) with inline error slot below (`data-testid="template-modal-name-error"`). Re-validates/clears error on input once shown; validated before save.
    - Category toggle (`data-testid="template-modal-group-play"`, `data-testid="template-modal-group-setpiece"`), editable on both create and edit.
    - Description textarea (`data-testid="template-modal-description-input"`).
    - Code editor (`FootballScriptEditor`, `testId="template-modal-code-editor"`) paired with side `HelpInspectorSections` (`data-testid="template-modal-help"`).
  - Diagnostics drawer (`data-testid="template-modal-diagnostics"`): toggles open/closed, displays clean state, error items, and warning items; formats `line > 0` as `стр. N: <message>` and `line === 0` as `описание: <message>`.
  - Request sequencing (`requestSeq`) discards stale out-of-order `checkTemplate` / `saveTemplate` responses when drafts change or the modal closes. `busy` state disables "Проверить" and "Сохранить" while a request is in flight.
  - "Проверить" runs `checkTemplate({ description, code })` without blocking on `name` validity.
  - "Сохранить" validates `name` inline -> if invalid, shows inline error and stops -> calls `checkTemplate({ description, code })` -> opens drawer; if `errors.length > 0`, stops -> otherwise calls `saveTemplate({ id: template?.id ?? null, name: name.trim(), group, description: description.trim(), code })` -> on success calls `onSaved(saved)` and closes.
  - Transport/service rejections route to `onApiError(kind, error)` so `EditorScreen` displays `EditorErrorModal` without closing `TemplateEditorModal` or losing its draft.
- **`EditorScreen.svelte`:**
  - Manages `templateModal` state (`null | { mode: 'create' } | { mode: 'edit'; template: TaskTemplate }`), wires `TasksEditorPane` callbacks, updates `templates = upsertTemplate(templates, saved)` on save (without calling `saveTeam`), and handles `Escape` in strict z-order: `exitConfirmOpen -> errorModal -> templateModal -> taskPicker`.

## Risks / Trade-offs

- **Two `validate_template` calls on Save (client `check_template` + server `save_template`):** Negligible latency (< 1 ms for a single handler), while keeping `save_template`'s IPC contract simple and guaranteeing backend integrity even for direct API callers.
- **Uniqueness race on filesystem storage:** `FsTaskTemplateService` checks uniqueness by scanning `templates_dir` before writing `<id>.toml`. Acceptable for single-user desktop Stage 1; database migration will replace this with a `UNIQUE(LOWER(name))` constraint.
- **Existing tests asserting 2 tabs in `TasksEditorPane`:** Unit tests in `TasksEditorPane.test.ts` and E2E tests in `team-editor.spec.ts` currently assert 2 tabs (no "Шаблоны" tab). These will be updated to assert 3 tabs per the updated `desktop-app` spec.

## Test Strategy

Every new and updated test traces directly to the `desktop-app` delta scenarios:

1. **Backend service (`ynwa-app-service/src/fs_task_template_service_tests.rs`):**
   - `check_template`: parameterized across valid code, empty code, valid code with warnings, syntax/semantic error inside `code` (verifying 1-based line compensation), and invalid `{let ...}` default inside `description` (verifying `line = 0, col = 0`). Traces to *Checking template description and code returns compensated errors and warnings*.
   - `save_template` create: trims `name`/`description`, generates valid lowercase UUID v4 `id`, auto-creates missing `templates_dir`, allows compiler warnings, and persists a readable TOML file returned by `list_templates`. Traces to *Creating a new template generates a UUID, trims fields, and persists valid code*.
   - `save_template` update: preserves existing `id`, updates `name` (including case-only rename of itself and new unique name), changes `group` (`Play` <-> `SetPiece`), updates `description` and `code`. Traces to *Updating an existing template preserves its id and allows changing group*.
   - `save_template` rejections (parameterized): blank/whitespace `name`, duplicate `name` (exact and case-insensitive after trim, both on create and on update against another template), invalid `id` (`"../x"`, `"BadId"`), nonexistent `id` on update (both in existing and missing `templates_dir`), uncompilable `code`, uncompilable `{let ...}` default in `description`, and `ServiceError::Storage` on corrupted directory or unwritable path. Verifies disk state is untouched on failure. Traces to *Rejecting invalid, blank, duplicate-name, uncompilable, or nonexistent-id template saves*.
2. **Tauri DTO & IPC (`ynwa-app/src-tauri/src/dto_tests.rs`, `commands_tests.rs`):**
   - Serialization/deserialization round-trip for `CheckTemplateRequestDto`, `CheckTemplateResultDto`, `SaveTemplateRequestDto`, and `TaskGroupDto -> TaskGroup`.
   - Command delegation and exhaustive `ServiceError -> ApiErrorDto` mapping (`INVALID_INPUT`, `STORAGE_ERROR`, `SIMULATION_ERROR`, `NOT_IMPLEMENTED`) for `check_template` and `save_template` against stub `TaskTemplateService`. Traces to *Checking a task template through the `check_template` IPC command* and *Saving a task template through the `save_template` IPC command*.
3. **Frontend API & pure model (`ynwa-app/src/api/templates.test.ts`, `src/editor/tasksModel.test.ts`):**
   - `checkTemplate` and `saveTemplate` invoke exact Tauri command names and payload shapes. Traces to *Consuming team editor contracts exclusively through `src/api/`*.
   - `sortTemplatesByName` (Cyrillic alphabetical order including `Ё`/`Е` and `id` tie-break), `filterTemplatesForModal` ordering, `countTemplateUsages` across all 11x7 slots (including 0 and multiple slots), `validateTemplateName` (blank, whitespace, case-insensitive Cyrillic/Latin duplicate, self-exclusion on edit, valid), and `upsertTemplate` (insert and replace). Traces to *Templates tab lists all templates sorted by name...* and *Template Picker modal filters templates by group...*.
4. **Frontend component tests (`TasksEditorPane.test.ts`, `TaskPickerModal.test.ts`, `TemplateEditorModal.test.ts`, `EditorScreen.test.ts`):**
   - `TasksEditorPane.test.ts`: 3 tabs (`play`, `setpiece`, `templates`), template count, alphabetical order, category badges, usage counter visibility (`0` hidden vs `> 0` shown), expand/collapse description pills, `+ Создать` and `✎` callbacks, absence of delete controls. Traces to *Play and Set-Piece task tabs...* and *Templates tab lists all templates sorted by name...*.
   - `TaskPickerModal.test.ts`: alphabetical sorting by `name` in filtered and unfiltered views. Traces to *Template Picker modal filters templates by group...*.
   - `TemplateEditorModal.test.ts`: create vs edit initialization, inline blank/duplicate `name` validation blocking save without backend call, category switching on create and edit, "Проверить" independent of `name` validity, diagnostic formatting (`описание:` for `line = 0`, `стр. N:` for `line > 0`), blocking save on compiler errors, saving with warnings, trimming `name`/`description`, stale-response cancellation with deferred promises, and transport error callback preserving draft. Traces to *Creating a template...*, *Editing an existing template...*, and *Handling template check and save transport errors...*.
   - `EditorScreen.test.ts`: opening create/edit modal from "Шаблоны" tab, refreshing `templates` across tabs and `TaskPickerModal` without triggering `saveTeam`, `EditorErrorModal` layering and `Escape` precedence preserving open `TemplateEditorModal`. Traces to *Editing an existing template...* and *Load, template-list, check, and save failures display localized IDE error modals*.
5. **E2E tests (`ynwa-app/e2e/tauri-mock.ts`, `ynwa-app/e2e/team-editor.spec.ts`):**
   - Extend `tauri-mock.ts` with configurable `checkTemplate` and `saveTemplate` mocks (including deferred/error modes and stateful template persistence).
   - End-to-end flows in `team-editor.spec.ts`: browsing "Шаблоны" tab (sorted order, usage counts, expand description), creating a template (testing inline duplicate/blank name error, description-prefix error, fixing code with warning, saving, verifying it appears in "Шаблоны" and "Изменить задание"), editing an existing template (changing name/group/description and seeing live reflection in player cards), and recovering from a `saveTemplate` transport error without losing modal edits.

