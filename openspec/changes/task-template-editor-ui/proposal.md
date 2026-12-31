# Proposal

## Why

Teams now use task templates (`templates/*.toml`) as the primary way to configure player behavior, and the Team Editor already supports selecting templates and editing their parameter values. However, users still cannot inspect the full template library, create new reusable templates, or edit existing templates inside the desktop application without editing TOML files on disk by hand. This change completes Stage 1 of the task-based play migration (`context/arch/task-based-play.md`, Change 5) by exposing template validation and persistence in the application service and Tauri IPC layers and adding the "Шаблоны" tab and Create/Edit Template modal to the Team Editor.

## What Changes

- Extend `TaskTemplateService` (`FsTaskTemplateService` in `ynwa-app-service`) with two async operations:
  - `check_template(request)` accepting `{ description, code }` and returning service-owned `CheckTemplateResult { errors, warnings }` of `CodeDiagnostic`, delegating compilation and span compensation (`line = 0, col = 0` for `{let ...}` prefix diagnostics; 1-based lines relative to `code` otherwise) to `ynwa-tasks::validate_template`.
  - `save_template(request)` accepting `{ id: Option<String>, name, group, description, code }` and returning the persisted `TaskTemplate`: trims `name` and `description`, enforces non-blank `name`, case-insensitive uniqueness of `name` across the library (excluding the template's own `id` on update), existence of `id` on update (`Some(id)`), and clean compilation via `ynwa-tasks::validate_template` (allowing compiler warnings, rejecting compiler errors as `ServiceError::InvalidInput`), generating a lowercase UUID v4 `id` when `id` is `None`.
- Expose async `check_template` and `save_template` Tauri IPC commands and DTOs in `ynwa-app/src-tauri` backed by `AppState.template_service`, and add typed `checkTemplate` and `saveTemplate` helpers in `ynwa-app/src/api/templates.ts` and `ynwa-app/src/api/types.ts`.
- Add the third "Шаблоны" tab to the Team Editor center pane (`TasksEditorPane.svelte`) showing the total template count, `+ Создать` button, and all templates sorted alphabetically by `name` (`localeCompare('ru')`, `id` tie-break) with category badges (`Игра` / `Стандарт`), current-team slot usage count (`· N сл.` when `N > 0`), expandable formatted description preview, and `✎` edit action (no delete button in Stage 1).
- Apply the same alphabetical-by-`name` sorting to the template list in `TaskPickerModal.svelte` so both template lists present a consistent order independent of UUID identifiers.
- Add the Create/Edit Template modal (`TemplateEditorModal.svelte`) with name input (with inline validation for blank and duplicate names), category toggle (`Игра` | `Стандарт`, editable on both create and update), description textarea with `{let ...}` parameter syntax, `FootballScriptEditor` with reusable side `HelpInspectorSections`, collapsible diagnostics drawer (`описание: ...` for `line = 0`, `стр. N: ...` for `line > 0`), "Проверить" (`checkTemplate`), and "Сохранить" (inline name validation -> `checkTemplate` -> block on compiler errors -> `saveTemplate` -> refresh `templates` in `EditorScreen`, keeping warnings non-blocking).
- Add unit tests across `ynwa-app-service`, `ynwa-app/src-tauri`, and `ynwa-app`, plus Playwright E2E coverage in `ynwa-app/e2e/team-editor.spec.ts`.

## Capabilities

### New Capabilities
<!-- None: extends the existing `desktop-app` capability. -->

### Modified Capabilities
- `desktop-app`:
  - **Adds requirement** `Async Task Template Check and Save Service` with scenarios:
    - `Checking template description and code returns compensated errors and warnings`
    - `Creating a new template generates a UUID, trims fields, and persists valid code`
    - `Updating an existing template preserves its id and allows changing group`
    - `Rejecting invalid, blank, duplicate-name, uncompilable, or nonexistent-id template saves`
  - **Modifies requirement** `IPC Task-Based Team Editor Commands and Frontend API` to add scenarios `Checking a task template through the check_template IPC command` and `Saving a task template through the save_template IPC command`, and update `Consuming team editor contracts exclusively through src/api/`.
  - **Modifies requirement** `Team Editor Tasks Pane and Task Selection Modal` to update scenarios `Play and Set-Piece task tabs display player-scoped headers and 7 situation cards` (adding the "Шаблоны" tab to the tab bar) and `Template Picker modal filters templates by group, preserves current template visibility, and keeps params on re-select` (alphabetical sorting by `name`).
  - **Adds requirement** `Team Editor Templates Library Tab and Template Editor Modal` with scenarios:
    - `Templates tab lists all templates sorted by name with category badges, usage counts, and expandable descriptions`
    - `Creating a template validates name inline, checks code with description-prefix diagnostics, blocks save on errors, allows warnings, and refreshes the editor library`
    - `Editing an existing template updates its name, group, description, and code across the open team editor`
    - `Handling template check and save transport errors without discarding the modal draft`
  - **Modifies requirement** `Team Editor Auto-Save Lifecycle and Modals` to update scenario `Load, template-list, check, and save failures display localized IDE error modals` to include `checkTemplate` and `saveTemplate` failures.

## Impact

- **Backend (`ynwa-app-service`):** `Cargo.toml` adds `uuid` (`v4` feature); `contracts.rs`, `lib.rs`, `fs_task_template_service.rs`, and `fs_task_template_service_tests.rs` add `check_template` and `save_template` while preserving the strict service-owned boundary (no re-exports from `ynwa-tasks` or `ynwa-repository`).
- **Tauri shell (`ynwa-app/src-tauri`):** `dto.rs`, `commands.rs`, `lib.rs`, `dto_tests.rs`, and `commands_tests.rs` expose `check_template` and `save_template` commands and DTOs.
- **Frontend (`ynwa-app`):** `src/api/types.ts`, `src/api/templates.ts`, `src/editor/tasksModel.ts`, `src/i18n/ru.ts`, `src/styles/editor.css`, `src/components/EditorScreen.svelte`, `src/components/TasksEditorPane.svelte`, `src/components/TaskPickerModal.svelte`, new `src/components/TemplateEditorModal.svelte`, plus unit tests, `e2e/tauri-mock.ts`, and `e2e/team-editor.spec.ts`.
- **Unchanged layers:** `ynwa-tasks`, `ynwa-repository` (`TaskTemplateStorage`), `ynwa-fs-compiler`, `ynwa-core`, `ynwa-football`, `openspec/specs/task-templates/spec.md`, and `openspec/specs/architecture/spec.md` require no changes.

