# Tasks

## 1. Baseline Benchmark and Backend Service (`ynwa-app-service`)

- [x] 1.1 Record the pre-change frontend playback benchmark baseline via `npx --prefix ynwa-app vitest bench --run --reporter=verbose` and note throughput numbers for post-change comparison.
- [x] 1.2 Red: Add `CheckTemplateRequest`, `CheckTemplateResult`, `SaveTemplateRequest`, and `TaskTemplateService::{check_template, save_template}` stubs (`todo!()`) in `ynwa-app-service/src/contracts.rs`, `lib.rs`, and `fs_task_template_service.rs`, and write failing unit tests in `ynwa-app-service/src/fs_task_template_service_tests.rs` covering `check_template` (valid, empty code, warnings, code error with 1-based line compensation, `{let ...}` prefix error with `0:0`) and `save_template` (create with UUID v4 and trimmed fields into existing or missing directory, create with warnings, update preserving `id` and changing `group` / case-only self-rename, and rejections for blank name, case-insensitive duplicate name, invalid/nonexistent `id`, uncompilable code/prefix, and storage failures leaving disk untouched). Verify `cargo test -p ynwa-app-service fs_task_template_service` fails (red).
- [x] 1.3 Green: Add `uuid = { version = "1", features = ["v4"] }` to `ynwa-app-service/Cargo.toml`, extract `code_diagnostic` into a shared private module `ynwa-app-service/src/diagnostics.rs` used by both `local_simulation_service.rs` and `fs_task_template_service.rs`, and implement `FsTaskTemplateService::check_template` and `FsTaskTemplateService::save_template`. Verify `cargo test -p ynwa-app-service` passes (green).

## 2. Tauri IPC Commands and DTOs (`ynwa-app/src-tauri`)

- [x] 2.1 Red: Add `CheckTemplateRequestDto`, `CheckTemplateResultDto`, `SaveTemplateRequestDto`, `TaskGroupDto -> TaskGroup` conversions, and `check_template` / `save_template` command stubs (`todo!()`) in `ynwa-app/src-tauri/src/dto.rs` and `commands.rs` (updating `NoTemplates` / stub services in `commands_tests.rs`), and write failing unit tests in `dto_tests.rs` and `commands_tests.rs` covering DTO serialization round-trips, command delegation, and exhaustive `ServiceError -> ApiErrorDto` mapping (`INVALID_INPUT`, `STORAGE_ERROR`, `SIMULATION_ERROR`, `NOT_IMPLEMENTED`). Verify `cargo test --manifest-path ynwa-app/src-tauri/Cargo.toml` fails (red).
- [x] 2.2 Green: Implement `check_template`, `check_template_for_state`, `save_template`, and `save_template_for_state` in `ynwa-app/src-tauri/src/commands.rs` and register `commands::check_template` and `commands::save_template` in `ynwa-app/src-tauri/src/lib.rs`. Verify `cargo test --manifest-path ynwa-app/src-tauri/Cargo.toml` passes (green).

## 3. Frontend API Client and Pure Template Model (`ynwa-app`)

- [x] 3.1 Red: Declare `CheckTemplateRequest`, `CheckTemplateResult`, and `SaveTemplateRequest` in `ynwa-app/src/api/types.ts`, add stub exports `checkTemplate` and `saveTemplate` in `ynwa-app/src/api/templates.ts`, and write failing tests in `ynwa-app/src/api/templates.test.ts` verifying exact IPC command names and payloads. Verify `npx --prefix ynwa-app vitest run src/api/templates.test.ts` fails (red).
- [x] 3.2 Green: Implement `checkTemplate` and `saveTemplate` in `ynwa-app/src/api/templates.ts`. Verify `npx --prefix ynwa-app vitest run src/api/templates.test.ts` passes (green).
- [x] 3.3 Red: Write failing unit tests in `ynwa-app/src/editor/tasksModel.test.ts` for `sortTemplatesByName` (Russian alphabetical order including `Ё`/`Е` and `id` tie-break), alphabetical sorting in `filterTemplatesForModal`, `countTemplateUsages` across all 11x7 player slots, `validateTemplateName` (blank, whitespace, case-insensitive Cyrillic/Latin duplicate, self-exclusion on edit, valid), and `upsertTemplate` (insert and replace). Verify `npx --prefix ynwa-app vitest run src/editor/tasksModel.test.ts` fails (red).
- [x] 3.4 Green: Implement `sortTemplatesByName`, `countTemplateUsages`, `validateTemplateName`, and `upsertTemplate` in `ynwa-app/src/editor/tasksModel.ts` and sort results inside `filterTemplatesForModal`. Verify `npx --prefix ynwa-app vitest run src/editor/tasksModel.test.ts` passes (green).

## 4. "Шаблоны" Tab and Sorted `TaskPickerModal` (`ynwa-app`)

- [x] 4.1 Red: Add Russian i18n entries for the "Шаблоны" tab and template editor modal in `ynwa-app/src/i18n/ru.ts`, and update/add failing unit tests in `ynwa-app/src/components/TasksEditorPane.test.ts` and `ynwa-app/src/components/TaskPickerModal.test.ts` verifying 3 tabs (`play`, `setpiece`, `templates`), template count, alphabetical order in both views, category badges (`Игра`/`Стандарт`), usage counts (`· N сл.` hidden at 0, shown when `> 0`), expandable formatted descriptions with parameter pills, `+ Создать` and `✎` callbacks, and absence of delete controls. Verify `npx --prefix ynwa-app vitest run src/components/TasksEditorPane.test.ts src/components/TaskPickerModal.test.ts` fails (red).
- [x] 4.2 Green: Implement the "Шаблоны" tab in `ynwa-app/src/components/TasksEditorPane.svelte` and add its styles in `ynwa-app/src/styles/editor.css` (and verify `TaskPickerModal.svelte` renders templates in `name`-sorted order via `filterTemplatesForModal`). Verify `npx --prefix ynwa-app vitest run src/components/TasksEditorPane.test.ts src/components/TaskPickerModal.test.ts` passes (green).

## 5. Create/Edit Template Modal and `EditorScreen` Integration (`ynwa-app`)

- [x] 5.1 Red: Create a minimal stub `ynwa-app/src/components/TemplateEditorModal.svelte` and write failing unit tests in `ynwa-app/src/components/TemplateEditorModal.test.ts` covering create vs edit initialization, inline blank and case-insensitive duplicate `name` validation blocking save without backend calls, editable `Игра | Стандарт` toggle, "Проверить" independent of `name` validity, diagnostic formatting (`описание:` for `line = 0`, `стр. N:` for `line > 0`), blocking save on compiler errors, saving with non-blocking warnings and trimmed `name`/`description`, stale-response cancellation with deferred promises, and transport error routing preserving the open draft. Verify `npx --prefix ynwa-app vitest run src/components/TemplateEditorModal.test.ts` fails (red).
- [x] 5.2 Green: Implement `ynwa-app/src/components/TemplateEditorModal.svelte` (reusing `FootballScriptEditor` and `HelpInspectorSections`) and its styles in `ynwa-app/src/styles/editor.css`. Verify `npx --prefix ynwa-app vitest run src/components/TemplateEditorModal.test.ts` passes (green).
- [x] 5.3 Red: Write failing integration tests in `ynwa-app/src/components/EditorScreen.test.ts` covering opening the Create and Edit template modals from the "Шаблоны" tab, updating `templates` across tabs and `TaskPickerModal` after `saveTemplate` without invoking `saveTeam`, and displaying `EditorErrorModal` on `checkTemplate` / `saveTemplate` failures while keeping `TemplateEditorModal` open and preserving `Escape` z-order. Verify `npx --prefix ynwa-app vitest run src/components/EditorScreen.test.ts` fails (red).
- [x] 5.4 Green: Wire `TemplateEditorModal`, `onCreateTemplate`, `onEditTemplate`, `upsertTemplate`, error handling, and `Escape` precedence in `ynwa-app/src/components/EditorScreen.svelte`. Verify `npx --prefix ynwa-app vitest run src/components/EditorScreen.test.ts` passes (green).

## 6. E2E Tests and Full Verification

- [x] 6.1 Red: Extend `ynwa-app/e2e/tauri-mock.ts` with configurable `checkTemplate` and `saveTemplate` handlers (supporting stateful template storage, deferred promises, and error injection) and update/add failing Playwright E2E tests in `ynwa-app/e2e/team-editor.spec.ts` covering the 3-tab bar, "Шаблоны" tab sorting/usage/expansion, creating a template (inline name validation, `{let ...}` prefix error, saving with warning, verifying appearance in "Шаблоны" and "Изменить задание"), editing an existing template (changing name/group/description and verifying live reflection on player cards), and recovering from a `saveTemplate` transport error without losing modal edits. Verify `npm --prefix ynwa-app run test:e2e -- e2e/team-editor.spec.ts` fails where new flows are not yet wired or passes once wired.
- [x] 6.2 Green: Complete any remaining mock/UI polish so all Playwright E2E tests pass via `npm --prefix ynwa-app run test:e2e`.
- [x] 6.3 Run the full verification suite and confirm zero warnings, zero failures, and no playback throughput regression vs task 1.1:
  - `cargo fmt --all -- --check` and `cargo fmt --manifest-path ynwa-app/src-tauri/Cargo.toml -- --check`
  - `cargo clippy --workspace --all-targets -- -D warnings` and `cargo clippy --manifest-path ynwa-app/src-tauri/Cargo.toml --all-targets -- -D warnings`
  - `cargo test --workspace` and `cargo test --manifest-path ynwa-app/src-tauri/Cargo.toml`
  - `npm --prefix ynwa-app run check`
  - `npm --prefix ynwa-app test`
  - `npx --prefix ynwa-app vitest bench --run --reporter=verbose` (compare against 1.1 baseline)
  - `npm --prefix ynwa-app run test:e2e`

