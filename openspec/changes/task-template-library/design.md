# Design

## Context

See `proposal.md` for motivation and scope. Following Change 1 (`remove-team-preambles`), `ynwa-fs-compiler` compiles standalone FootballScript handlers without preambles or `block`/`use`, while `ynwa-fs-compiler::team`, `ynwa-repository::FsTeamStorage` (`*.fs`), and `FsCompiledTeamRepository` remain active until Change 3 switches teams to `tasks.toml`.

## Goals / Non-Goals

**Goals:**
- Introduce `ynwa-tasks` as a thin, pure-logic crate over `ynwa-fs-compiler` for task templates, description placeholder extraction, `let`-prefix expansion, diagnostic span compensation, and single-template / inline-code / player / team compilation.
- Add pure filesystem persistence for `templates/<id>.toml` (`TaskTemplateStorage`) and TOML DTOs for `templates/<id>.toml` and `tasks.toml` in `ynwa-repository`.
- Populate `templates/` with the 24 base templates from `context/arch/tasks.md` and validate all of them via an integration test.
- Preserve all existing `*.fs` team loading, simulation, tests, and desktop UI behavior unchanged.

**Non-Goals:**
- Switching `FsTeamStorage` or `FsCompiledTeamRepository` from `*.fs` to `tasks.toml` (Change 3).
- Removing `ynwa-fs-compiler::team` (Change 3).
- Adding `ynwa-app-service` contracts, Tauri IPC commands, or Svelte UI components (Changes 3 and 5).
- Template deletion, public/private template separation, typed `ParamValue`, or strict placeholder/literal validation (deferred beyond stage 1).

## Decisions

### 1. Reuse `ynwa-fs-compiler` core types across `ynwa-tasks` boundary

`ynwa-tasks` directly uses `ynwa_fs_compiler::codegen::HandlerKind`, `ynwa_fs_compiler::sema::AnalysisConfig`, and `ynwa_fs_compiler::diagnostics::Diagnostic` in its public API instead of wrapping them in parallel duplicate types.

- **Rationale:** `ynwa-tasks` is a thin layer above `ynwa-fs-compiler`. Reusing `Diagnostic` preserves the full structured `DiagnosticKind` enum needed for future localization, avoids duplicating `HandlerKind` and `GridDimensions`, and keeps `AnalysisConfig` injectable in unit tests. Isolation of engine/compiler/task types from client shells remains enforced at the `ynwa-app-service` boundary.
- **Alternatives considered:** Fully encapsulating `ynwa-fs-compiler` behind `ynwa-tasks`-owned `TaskHandler`, `GridDimensions`, and flattened string diagnostics — rejected because it introduces type duplication and discards structured `DiagnosticKind` fields.

### 2. `ynwa-tasks` module layout and data model

Keep `ynwa-tasks` simple, data-driven, and split by cohesive responsibility:

- `model.rs`:
  - `TaskGroup { Play, SetPiece }`
  - `TaskTemplate { id: String, name: String, group: TaskGroup, description: String, code: String }`
  - `Task`: enum `Templated { template_id: String, params: BTreeMap<String, String> }` | `InlineCode { code: String }` (using `BTreeMap` for deterministic serialization ordering)
  - `PlayerTasks`: squad `number: u32` + `[Task; 7]` indexed by `HandlerKind::index()` (same constructor pattern as `PlayerSource::new(number, build)`), ensuring all 7 handler slots are always present by construction.
  - `TeamTasks { players: Vec<PlayerTasks> }`
  - `CompiledPlayerScript { number: u32, script: String }` and `CompiledTeam { player_scripts: Vec<CompiledPlayerScript> }`
- `placeholders.rs`:
  - `DescriptionPart`: enum `Text(String)` | `Param { name: String, default_value: String }` | `Ref { name: String }`
  - `parse_description(description: &str) -> Vec<DescriptionPart>`: scans `{...}` spans without nesting. If another `{` appears before a closing `}`, the earlier `{` and intervening characters stay in `Text` and scanning restarts at the newer `{`; unclosed `{` and stray `}` stay in `Text`. Empty or whitespace-only braces (`{}`, `{   }`) stay in `Text` rather than emitting `Ref("")`. For non-empty trimmed inner text, if it starts with `let` followed by ASCII whitespace, an ASCII identifier `[A-Za-z_][A-Za-z0-9_]*`, optional whitespace, and `=`, emits `Param { name, default_value: rhs.trim() }` (splitting on the first `=`); otherwise emits `Ref { name: inner }`. Unknown `{...}` never fail parsing.
  - `extract_params(description: &str) -> Vec<TemplateParam>` convenience helper returning `(name, default_value)` pairs in declaration order (preserving duplicates so `ynwa-fs-compiler` reports `DuplicateVariable`).
- `expand.rs`:
  - `ExpandedSource { source: String, prefix_lines: u32, prefix_bytes: usize }`
  - `expand_template_source(description: &str, code: &str, overrides: &BTreeMap<String, String>) -> ExpandedSource`: builds `let <name> = <value>\n` for each declared parameter (using `overrides.get(&name)` if present, else `default_value`; ignoring extra keys in `overrides`), counts actual newlines (`prefix_lines`) and UTF-8 bytes (`prefix_bytes`) in the prefix (correctly handling multi-line values), and concatenates `prefix + code`.
  - `compensate_diagnostic(mut diagnostic: Diagnostic, prefix_lines: u32, prefix_bytes: usize) -> Diagnostic`: shifts `span.start` and `span.end` independently — if `pos.line <= prefix_lines`, zeros `(offset = 0, line = 0, col = 0)`; otherwise subtracts `prefix_lines` from `line` and `prefix_bytes` from `offset` (preserving `col`).
- `compile.rs`:
  - `TemplateValidationError`: enum `BlankName` | `Compiler(Diagnostic)` (implementing `Display`).
  - `validate_template(template: &TaskTemplate, config: &AnalysisConfig) -> Result<Vec<Diagnostic>, Vec<TemplateValidationError>>`: checks `!template.name.trim().is_empty()`, expands with empty overrides, parses and runs `check_handler(&program, config, None)`, compensates both errors and warnings, and returns `Ok(warnings)` or `Err(errors)` (collecting `BlankName` alongside any compiler errors). Empty `code` is permitted (matching `ynwa-fs-compiler`).
  - `validate_inline_code(code: &str, config: &AnalysisConfig, current_player: Option<u32>) -> Result<Vec<Diagnostic>, Vec<Diagnostic>>`: parses and runs `check_handler(&program, config, current_player)`.
  - `RosterError`: `Empty`, `NumberOutOfRange { number }`, `DuplicateNumber { number }`, `MissingPlayer { number }`.
  - `TaskDiagnosticLocation { player: u32, handler: HandlerKind }`.
  - `TeamTaskDiagnostic`: enum `Source { location, diagnostic }` | `UnknownTemplate { location, template_id }` | `Roster(RosterError)`.
  - `compile_team(team: &TeamTasks, templates: &HashMap<String, TaskTemplate>, config: &AnalysisConfig) -> Result<(CompiledTeam, Vec<TeamTaskDiagnostic>), Vec<TeamTaskDiagnostic>>` (strict 1..=11 roster) and `compile_partial_team(...)` (1..=11 distinct players, all 7 handlers required per player). Validates roster without skipping handler checks; resolves each task (expanding templated tasks or taking inline code), compiles all 7 handlers per player with `Some(player_number)`, compensates spans on templated tasks, and emits Lua via `emit_handler`.

### 3. Preserve prefix errors and warnings with zeroed spans (never panic)

Both compiler errors and compiler warnings originating inside the generated `let`-prefix (`line <= prefix_lines`) are kept and returned in `Result` with zeroed `Position { offset: 0, line: 0, col: 0 }`.

- **Rationale:** On stage 1, users manually type `{let ...}` in the template editor and edit parameter text inputs on player task cards. Panicking would crash the template editor or match runner; dropping prefix errors would yield `Err(vec![])` without generated Lua. Zeroing the span avoids inventing temporary prefix-location types while preserving exact `Diagnostic` messages and allowing UI/CLI callers to distinguish prefix diagnostics (`line == 0`) from `code` diagnostics (`line >= 1`).

### 4. `TaskTemplateStorage` and `tasks.toml` DTOs in `ynwa-repository`

- `template_id.rs`: `validate_template_id(id: &str) -> Result<(), String>` enforces non-empty ASCII characters limited to lowercase letters, digits, hyphens, and underscores (`a..=z`, `0..=9`, `-`, `_`) — preventing path traversal, uppercase collisions, and spaces in filenames.
- `dto.rs` additions (keeping DTOs separate from domain types, with `#[serde(deny_unknown_fields)]` on `TaskTemplateTomlDto`, `TaskEntryDto`, and `TasksTomlDto` so typos or extraneous sections fail deserialization loudly):
  - `TaskGroupDto` (`play` | `setpiece`, `#[serde(rename_all = "lowercase")]`).
  - `TaskTemplateTomlDto { name: String, group: TaskGroupDto, description: String, code: String }`.
  - `TaskEntryDto`: internally tagged enum `#[serde(tag = "kind", rename_all = "snake_case")]`:
    - `Template { template: String, #[serde(default, skip_serializing_if = "BTreeMap::is_empty")] params: BTreeMap<String, String> }`
    - `Code { code: String }`
  - `TasksTomlDto`: 7 mandatory fields (`i_have_ball`, `ball_is_free`, `team_has_ball`, `opponent_has_ball`, `i_have_set_piece`, `team_has_set_piece`, `opponent_has_set_piece`), all `TaskEntryDto` (no `Option`), with conversion helpers to/from `PlayerTasks`.
- `task_template_storage.rs`:
  - `TaskTemplateStorage::new(base: impl Into<PathBuf>)`
  - `list_templates(&self) -> Result<Vec<TaskTemplate>, String>`: reads `*.toml` files in `base`, derives `id` from file stem, validates `template_id`, ignores non-`.toml` entries / subdirectories, sorts by `id`.
  - `load_template(&self, id: &str) -> Result<TaskTemplate, String>`: validates `id`, reads `<base>/<id>.toml`.
  - `save_template(&self, template: &TaskTemplate) -> Result<(), FsStorageError>`: validates `template.id` and non-blank `template.name` (`FsStorageError::InvalidInput`), ensures `base` directory exists, writes `<base>/<id>.toml` (`FsStorageError::Storage`). Pure I/O — does not invoke `ynwa-tasks` compilation and does not provide deletion.

### 5. Base template library (`templates/*.toml`)

Materialize all 24 base templates from `context/arch/tasks.md` (fixing minor Russian description typos: `оборонуяющуюся` / `обороняющуюся` -> `оборонительную`, `атакущую` -> `атакующую`):

- **Play (21):** `press_or_attack`, `press_or_defend`, `press_within_radius_or_defend`, `pass_nearest_from_list`, `pass_first_free_or_nearest`, `pass_free_ahead_or_attack`, `pass_free_ahead_or_shoot_from_box`, `run_to_zone_and_shoot`, `run_to_penalty_area_and_shoot`, `goalkeeper_with_ball_default`, `goalkeeper_cover_position`, `goalkeeper_without_ball_default`, `run_to_defence`, `run_to_attack`, `pass_forward_ahead_or_shoot_from_box`, `chase_or_shift_by_ball`, `shift_attack_or_defence_by_ball`, `press_in_holding_zone`, `dribble_to_zone_and_pass`, `pass_nearest_ahead_or_nearest`, `run_to_shooting_zone_or_pass_under_pressure`.
- **Set-piece (3):** `set_piece_default_kick`, `take_set_piece_if_closest`, `hold_basic_position`.

## Risks / Trade-offs

- **Temporary duplication of team assembly between `ynwa-fs-compiler::team` and `ynwa-tasks::compile`** -> Accepted for one change so Change 2 leaves all existing `*.fs` teams, tests, and UI unbroken; `ynwa-fs-compiler::team` is removed immediately in Change 3.
- **Unvalidated string parameters in `Task::Templated`** -> Accepted stage-1 compromise; broken overrides fail cleanly with `Result::Err` during team compilation instead of panicking.
- **`TasksTomlDto` requiring all 7 handler sections** -> Means Change 3 will drop the omitted-handler fallback in `FsTeamStorage::new_partial` (while keeping partial `1..=11` player rosters); existing 106 integration scenarios already provide all 7 handlers.

## Test strategy

All unit tests live in separate `*_tests.rs` files included via `#[cfg(test)] #[path = "..."] mod tests;` (plus an integration test in `ynwa-repository/tests/`), targeting full branch and edge-case coverage of all new code:

1. **`ynwa-tasks/src/placeholders_tests.rs`** (traces to `Description Placeholder Parsing`):
   - Parameterized tests covering: empty description `""`, plain text only, Cyrillic/multi-byte UTF-8 text around placeholders, single and multiple `{let name = value}` declarations (numbers, regions, `teammates[...]`, `teammates[9, 10]`, whitespace/tab variants, values containing `=` like `a == b`), adjacent placeholders (`{let a = 1}{let b = 2}`) and placeholders at exact start/end without empty `Text("")`, repeated `{name}` references, unknown `{other}` placeholders, near-miss `let` forms (`{letter}`, `{let_x = 1}`, `{let 123 = 5}`, `{let x}`, `{let = 5}`), empty default `{let x = }`, duplicate `{let x = 1} ... {let x = 2}`, empty/whitespace braces (`{}`, `{   }`), stray `}`, unclosed `{`, and unclosed `{` preceding a valid `{let x = 1}`.
2. **`ynwa-tasks/src/expand_tests.rs`** (traces to `Prefix Assembly and Diagnostic Span Compensation`):
   - Prefix generation: defaults only, partial overrides, empty-string override (`params["x"] = ""` emitting `let x = \n` instead of falling back to default), extra unknown override keys ignored, no-parameter template (`prefix_lines == 0`, `prefix_bytes == 0`), empty `code` with non-empty prefix, multi-byte UTF-8 string values and CRLF (`\r\n`) verifying exact UTF-8 `prefix_bytes` and `prefix_lines`, and multi-line parameter values.
   - Span compensation: identity when `prefix_lines == 0`, exact boundary between last prefix line (`raw_line == prefix_lines` -> `0:0, offset = 0`) and first `code` line (`raw_line == prefix_lines + 1` -> `line = 1, offset = raw - prefix_bytes`), deeper `code` lines preserving `col`, single- and multi-line prefix diagnostics, spans straddling prefix/code boundaries, and EOF span on empty `code` (no `offset` underflow).
3. **`ynwa-tasks/src/compile_tests.rs`** (traces to `Task Template and Task Domain Model`, `Template and Inline Code Validation`, `Player and Team Task Compilation`):
   - `PlayerTasks`: all 7 `HandlerKind::ALL` slots store and return distinct tasks independently without collision.
   - `validate_template`: valid template with params and back-refs, valid template with empty `code`, blank/whitespace `name` alone (including when `code` has warnings — must still return `Err([BlankName])`) and alongside a code error (both returned), syntax error (`parse`) and multiple semantic errors (`check_handler`) in `code` with compensated 1-based lines, syntax (`{let x = }`) and semantic (`{let distance = 5}`, duplicate `{let x = 1} {let x = 2}`) errors in prefix with `0:0` spans, warning in `code` (shifted line) and unused-param warning in prefix (`0:0`), `AnalysisConfig.grid` forwarding (`region` valid on `26x40`, `RegionOutOfBounds` on `10x10`), and `TemplateValidationError::Display` formatting for every variant.
   - `validate_inline_code`: valid code, empty code, self-in-`teammates[...]` warning with `Some(player)` vs none with `None`, syntax and multi-error semantic failures.
   - `compile_team` & `compile_partial_team`: valid 11x7 mixed templated/inline team asserting all 7 `function <handler>()` blocks and overridden parameter values in generated Lua; valid partial rosters (`1..=11` players, verifying no `MissingPlayer` error); unsorted input player order producing deterministically sorted `CompiledTeam` and `Err(diagnostics)`; all 4 `RosterError` variants (`Empty`, `NumberOutOfRange` for `0` and `12`, `DuplicateNumber`, `MissingPlayer` in strict mode) plus `RosterError::code()` and `Display`; combined collection of roster errors + `UnknownTemplate` + compensated compiler errors (including broken/empty parameter overrides) without leaking warnings from other valid handlers into `Err`; warnings from both `code` and `let`-prefix (including self-in-`teammates` for `Some(player_number)`) preserved in `Ok((compiled, warnings))` in deterministic order.
4. **`ynwa-repository/src/template_id_tests.rs`** (traces to `Rejecting invalid template IDs and blank template names in storage`):
   - Parameterized valid (`press_or_attack`, `a-1_b`, `0`) and invalid (`""`, `"  "`, `"Upper"`, `"has space"`, `"../escape"`, `"a/b"`, `"a\\b"`, `"name.toml"`, non-ASCII) template IDs.
5. **`ynwa-repository/src/task_template_storage_tests.rs`** (traces to `Filesystem Task Template Storage and TOML Schemas`):
   - Save + load + overwrite round-trip for `Play` and `SetPiece` templates; auto-creating a missing `base` directory on `save_template`; `list_templates` on empty directory (`Ok(vec![])`), deterministic sorting by `id`, ignoring non-`.toml` files and subdirectories named `*.toml/`; error handling on non-existent base directory for `list_templates`, invalid `template_id` (both load/save and stray `BadId.toml` in directory during `list_templates`), blank/whitespace `name`, `FsStorageError::Storage` I/O write failure (e.g. `base` is an existing regular file), missing template file, invalid `group` value, unknown TOML field, and malformed TOML.
6. **`ynwa-repository/src/tasks_dto_tests.rs`** (traces to `Serializing and deserializing tasks.toml with mandatory 7 handler sections`):
   - Round-trip serialization/deserialization of `TasksTomlDto` <-> `PlayerTasks` mixing `kind = "template"` (with multiple params verifying deterministic key order, without params, and with explicit `params = {}`) and `kind = "code"` (including empty `code = ""`); asserting `[<handler>.params]` is absent from serialized TOML when `params` is empty; parameterized rejection when any of the 7 mandatory handler sections is missing, when `kind` is unknown, when required variant fields (`template` / `code`) are missing, or when unknown fields or extra sections are present.
7. **`ynwa-repository/tests/builtin_templates.rs`** (traces to `All built-in templates in templates/ load and compile cleanly` and `Task template crate depends only on compiler crate`):
   - Loads the real workspace `../templates/` directory via `TaskTemplateStorage::list_templates` and asserts the discovered list is non-empty, validates every discovered template with `ynwa_tasks::validate_template` against `26x40` `AnalysisConfig` asserting `Ok(warnings)` with `warnings.is_empty()`, and compiles every discovered template through `compile_partial_team` asserting success and non-empty generated Lua output.

