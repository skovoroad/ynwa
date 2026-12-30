# Tasks

## 1. Scaffold `ynwa-tasks` Crate and Domain Model

- [x] 1.1 Create the `ynwa-tasks` crate (`ynwa-tasks/Cargo.toml` depending only on `ynwa-fs-compiler`, registered in root `Cargo.toml`) with `model.rs` defining `TaskGroup`, `TaskTemplate`, `Task`, `PlayerTasks`, `TeamTasks`, `CompiledPlayerScript`, and `CompiledTeam`, plus stubs (`todo!()`) for `placeholders.rs`, `expand.rs`, and `compile.rs`. Verify `cargo check -p ynwa-tasks` succeeds.

## 2. Description Placeholder Parser (`ynwa-tasks::placeholders`)

- [x] 2.1 Red: Write parameterized unit tests in `ynwa-tasks/src/placeholders_tests.rs` covering empty string, plain text, Cyrillic/UTF-8 around placeholders, `{let name = default}` declarations (numbers, regions, `teammates[...]`, `teammates[9, 10]`, whitespace/tab variants, values containing `=`), adjacent and boundary placeholders without empty `Text("")`, repeated `{name}` references, unknown `{other}`, near-miss `let` forms (`{letter}`, `{let_x = 1}`, `{let 123 = 5}`, `{let x}`, `{let = 5}`), empty default `{let x = }`, duplicates, empty/whitespace braces `{}`, stray `}`, unclosed `{`, and stray `{` preceding a valid `{let ...}`. Verify `cargo test -p ynwa-tasks placeholders` fails (red).
- [x] 2.2 Green: Implement `parse_description` and `extract_params` in `ynwa-tasks/src/placeholders.rs`. Verify `cargo test -p ynwa-tasks placeholders` passes (green).

## 3. Prefix Assembly and Diagnostic Span Compensation (`ynwa-tasks::expand`)

- [x] 3.1 Red: Write parameterized unit tests in `ynwa-tasks/src/expand_tests.rs` covering default-only expansion, parameter overrides, empty-string overrides (`""` overriding default), ignored extra keys, no-parameter templates (`prefix_lines == 0`), empty `code` with prefix, multi-byte UTF-8 and CRLF (`\r\n`) byte/line counting, multi-line parameter values, and `compensate_diagnostic` for identity (zero prefix), exact boundary (`raw_line == prefix_lines` -> `0:0` vs `raw_line == prefix_lines + 1` -> `line = 1`), deeper `code` lines, single/multi-line prefix spans, boundary-straddling spans, and EOF span without `offset` underflow. Verify `cargo test -p ynwa-tasks expand` fails (red).
- [x] 3.2 Green: Implement `expand_template_source` and `compensate_diagnostic` in `ynwa-tasks/src/expand.rs`. Verify `cargo test -p ynwa-tasks expand` passes (green).

## 4. Template, Inline Code, Player, and Team Compilation (`ynwa-tasks::compile`)

- [x] 4.1 Red: Write unit tests in `ynwa-tasks/src/compile_tests.rs` for `PlayerTasks` 7-slot indexing, `validate_template` (valid template, empty `code`, blank/whitespace `name` alone with warnings and alongside a code error, syntax and multi-error semantic failures in `code` with compensated lines, syntax/stdlib-conflict/duplicate errors in prefix with `0:0` spans, warnings in `code` and prefix, `AnalysisConfig.grid` forwarding, and `TemplateValidationError::Display`), and `validate_inline_code` (valid code, empty code, `current_player` self-in-`teammates` warning, syntax and semantic errors). Verify `cargo test -p ynwa-tasks compile` fails (red).
- [x] 4.2 Green: Implement `TemplateValidationError`, `validate_template`, and `validate_inline_code` in `ynwa-tasks/src/compile.rs`. Verify `validate_template` and `validate_inline_code` tests in `cargo test -p ynwa-tasks compile` pass (green).
- [x] 4.3 Red: Add unit tests in `ynwa-tasks/src/compile_tests.rs` for `compile_team` and `compile_partial_team` covering valid 11x7 mixed templated/inline teams (asserting all 7 Lua handlers and overridden parameter values in output), valid partial `1..=11` rosters (no `MissingPlayer`), unsorted input player ordering, all 4 `RosterError` variants + `code()`/`Display`, deterministic collection of `RosterError` + `UnknownTemplate` + compensated compiler errors (including empty/broken parameter overrides) without mixing warnings into `Err`, and preservation of `code` and prefix warnings (including self-in-`teammates`) in `Ok`. Verify `cargo test -p ynwa-tasks compile` fails on the new team tests (red).
- [x] 4.4 Green: Implement `RosterError`, `TaskDiagnosticLocation`, `TeamTaskDiagnostic`, `compile_team`, and `compile_partial_team` in `ynwa-tasks/src/compile.rs`. Verify `cargo test -p ynwa-tasks` passes completely (green).

## 5. `TaskTemplateStorage` and `tasks.toml` DTOs in `ynwa-repository`

- [x] 5.1 Add `ynwa-tasks` dependency to `ynwa-repository/Cargo.toml` and scaffold stubs (`todo!()`) for `template_id.rs`, `task_template_storage.rs`, and the new DTO types in `dto.rs`. Verify `cargo check -p ynwa-repository` succeeds.
- [x] 5.2 Red: Write parameterized unit tests in `ynwa-repository/src/template_id_tests.rs` covering valid (`a-z`, `0-9`, `-`, `_`) and invalid (`""`, whitespace, uppercase, path traversal, dots, non-ASCII) template IDs. Verify `cargo test -p ynwa-repository template_id` fails (red).
- [x] 5.3 Green: Implement `validate_template_id` in `ynwa-repository/src/template_id.rs`. Verify `cargo test -p ynwa-repository template_id` passes (green).
- [x] 5.4 Red: Write unit tests in `ynwa-repository/src/task_template_storage_tests.rs` covering `save_template` (including auto-creating missing `base` directory and overwrite updates), `load_template`, `list_templates` (empty dir, deterministic sorting, ignoring non-`.toml` files and `*.toml/` subdirectories, failing on missing base dir or stray invalid-ID `.toml` file), and rejection of invalid `template_id`, blank/whitespace `name`, `FsStorageError::Storage` I/O failure (e.g. `base` is a regular file), missing files, invalid `group`, unknown TOML fields, and malformed TOML. Verify `cargo test -p ynwa-repository task_template_storage` fails (red).
- [x] 5.5 Green: Implement `TaskGroupDto`, `TaskTemplateTomlDto` (with `deny_unknown_fields`) in `ynwa-repository/src/dto.rs` and `TaskTemplateStorage` in `ynwa-repository/src/task_template_storage.rs` (exported from `ynwa-repository/src/lib.rs`). Verify `cargo test -p ynwa-repository task_template_storage` passes (green).
- [x] 5.6 Red: Write unit tests in `ynwa-repository/src/tasks_dto_tests.rs` covering round-trip serialization/deserialization of `TasksTomlDto` <-> `PlayerTasks` (templated with multiple sorted params, without params, explicit `params = {}`, and inline code including empty `code = ""`), verifying empty `[<handler>.params]` omission and parameterized rejection when any of the 7 mandatory handler sections is missing, `kind` is unknown, required variant fields are missing, or unknown fields/extra sections are present. Verify `cargo test -p ynwa-repository tasks_dto` fails (red).
- [x] 5.7 Green: Implement `TaskEntryDto` (tagged enum with `deny_unknown_fields`) and `TasksTomlDto` (7 mandatory handler fields with `deny_unknown_fields`) with `PlayerTasks` conversion in `ynwa-repository/src/dto.rs`. Verify `cargo test -p ynwa-repository` passes completely (green).

## 6. Built-in Base Templates (`templates/*.toml`) and Integration Test

- [x] 6.1 Red: Write the integration test `ynwa-repository/tests/builtin_templates.rs` that loads all templates from workspace `../templates/` via `TaskTemplateStorage::list_templates`, asserts the discovered set is non-empty, validates every discovered template with `ynwa_tasks::validate_template` against the default `26x40` `AnalysisConfig` expecting `Ok(warnings)` with zero warnings, and compiles every discovered template via `compile_partial_team` asserting successful compilation and non-empty Lua output. Verify `cargo test -p ynwa-repository --test builtin_templates` fails (red).
- [x] 6.2 Green: Populate `templates/` with all 24 `<snake_case_id>.toml` base templates from `context/arch/tasks.md` (with the minor Russian description typos cleaned). Verify `cargo test -p ynwa-repository --test builtin_templates` passes (green).

## 7. Workspace Verification

- [x] 7.1 Run full Rust verification: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`, and confirm `ynwa-tasks` workspace dependency isolation (`cargo metadata` / `cargo tree -p ynwa-tasks --depth 1` shows only `ynwa-fs-compiler` among workspace crates).

