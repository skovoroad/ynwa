# task-templates Specification

## Purpose

Defines the task-template domain crate (`ynwa-tasks`), description placeholder parsing, `let`-prefix assembly with diagnostic span compensation, template/inline/team compilation, filesystem template library storage, and TOML serialization schemas for task templates and player task assignments.

## Requirements

### Requirement: Task Template and Task Domain Model

`ynwa-tasks` SHALL model reusable task templates (`TaskTemplate` with `id`, `name`, `group: TaskGroup::Play | SetPiece`, `description`, `code`) and per-slot player tasks (`Task::Templated { template_id, params }` | `Task::InlineCode { code }`), plus 7-slot player and team task collections (`PlayerTasks`, `TeamTasks`). It SHALL reuse `HandlerKind`, `AnalysisConfig`, and `Diagnostic` from `ynwa-fs-compiler`.

#### Scenario: Representing templated and inline player tasks across all 7 handlers
- **WHEN** a `PlayerTasks` collection is constructed for a player squad number with all 7 `HandlerKind` slots
- **THEN** each slot holds either a `Task::Templated` (with `template_id` and parameter overrides map) or a `Task::InlineCode` (with raw FootballScript code), and any slot can be queried by `HandlerKind`

### Requirement: Description Placeholder Parsing

`ynwa-tasks` SHALL parse a template's `description` into ordered segments of plain text, parameter declarations (`{let <ident> = <default>}`), and parameter references (`{<ident>}`). Unknown `{...}` braces or out-of-order references MUST NOT fail parsing or block compilation.

#### Scenario: Parsing description placeholders and references
- **WHEN** a description contains plain text (including Cyrillic UTF-8), `{let press_count = 3}`, `{let targets = teammates[9, 10]}`, a back-reference `{press_count}`, an unknown placeholder `{other}`, empty braces `{}`, or a stray unclosed `{` before a valid `{let ...}`
- **THEN** the parser produces ordered segments preserving exact text (keeping `{}` and stray `{` as plain text), extracts parameter declarations `(press_count, "3")` and `(targets, "teammates[9, 10]")` in declaration order, and keeps `{press_count}` and `{other}` without returning an error

### Requirement: Prefix Assembly and Diagnostic Span Compensation

`ynwa-tasks` SHALL assemble templated FootballScript by prepending one `let <name> = <value>` line per extracted declaration (applying `params` overrides, falling back to defaults, and ignoring extra keys) before `code`. Diagnostics in `code` MUST shift line numbers by prefix line count and byte offsets by prefix byte length; diagnostics inside the prefix MUST be preserved with zeroed position (`0:0`, offset `0`).

#### Scenario: Assembling let-prefix with parameter overrides and defaults
- **WHEN** a template declares `{let press_count = 3}` and `{let zone = region A1:B2}` and a templated task supplies `params = { "press_count": "5", "unused_extra": "99" }`
- **THEN** the assembled FootballScript starts with `let press_count = 5\nlet zone = region A1:B2\n` followed by the template `code`, ignoring `unused_extra`

#### Scenario: Compensating diagnostic spans for code and let-prefix diagnostics
- **WHEN** compiling an assembled template or templated task produces compiler errors or warnings inside `code` and/or inside the `let`-prefix (including multi-line parameter values)
- **THEN** diagnostics inside `code` report 1-based line numbers and byte offsets relative to `code` itself, while errors and warnings inside the `let`-prefix are preserved with `line = 0`, `col = 0`, and `offset = 0`

### Requirement: Template and Inline Code Validation

`ynwa-tasks` SHALL provide standalone validation for a `TaskTemplate` (rejecting a blank `name`, compiling its assembled default `let`-prefix + `code` with `current_player = None`, and allowing empty `code`) and for standalone inline FootballScript code (compiling with an optional `current_player` and allowing empty `code`). Both MUST return non-blocking compiler warnings on success and structured errors on failure.

#### Scenario: Validating a valid template and rejecting blank name or invalid code
- **WHEN** `validate_template` checks a template with a non-blank name and valid code (including empty code) versus a template with a blank name, invalid FootballScript in `code`, or an invalid `{let ...}` default in `description`
- **THEN** the valid template succeeds and returns any compiler warnings (including prefix warnings with zeroed spans), while blank name and compiler errors return structured `Err` diagnostics

#### Scenario: Validating inline code with optional current player context
- **WHEN** `validate_inline_code` checks valid FootballScript (including empty code), code referencing `current_player` inside `teammates[...]`, and syntactically or semantically invalid code
- **THEN** valid code returns `Ok(warnings)` (including self-in-teammates warning when `current_player` matches), and invalid code returns `Err(errors)` without panicking

### Requirement: Player and Team Task Compilation

`ynwa-tasks` SHALL compile a 7-handler player or team (`compile_team` requiring players `1..=11`; `compile_partial_team` allowing `1..=11` distinct players, each with all 7 tasks) against a template map and `AnalysisConfig` into Lua scripts. Roster errors, missing `template_id` references, and compiler errors across all players and handlers MUST be collected without short-circuiting.

#### Scenario: Compiling a full 11x7 team of templated and inline tasks
- **WHEN** `compile_team` compiles 11 players (`1..=11`), each with 7 tasks mixing `Task::Templated` (with and without parameter overrides) and `Task::InlineCode`
- **THEN** it returns `Ok((CompiledTeam, warnings))` containing 11 deterministic Lua player scripts (each defining all 7 global Lua handler functions) ordered by squad number

#### Scenario: Compiling a partial test roster of 1..=11 players with all 7 tasks each
- **WHEN** `compile_partial_team` compiles a team of `N` distinct players (`1 <= N <= 11`, each providing all 7 tasks)
- **THEN** it runs full validation and compilation and returns `Ok((CompiledTeam, warnings))` with `N` compiled player scripts

#### Scenario: Collecting roster, unknown-template, and compiler errors across a team
- **WHEN** a team has roster errors (empty roster, duplicate number, out-of-range number, or missing player in strict mode), a task referencing a missing `template_id`, and tasks with syntax or semantic errors (including broken parameter overrides)
- **THEN** compilation returns `Err` containing all roster errors, unknown-template errors tagged with `(player, handler)`, and compensated compiler errors tagged with `(player, handler)` in deterministic order

### Requirement: Filesystem Task Template Storage and TOML Schemas

`ynwa-repository` SHALL provide `TaskTemplateStorage` for reading and writing `templates/<template_id>.toml` (`list_templates`, `load_template`, `save_template`, without deletion or compilation coupling), validating `template_id` as a non-empty ASCII `[a-z0-9_-]` identifier and `name` as non-blank. It SHALL also define TOML DTOs for `templates/<id>.toml` and `players/<NN>/tasks.toml` with all 7 handler sections mandatory and `[<handler>.params]` omitted when empty.

#### Scenario: Listing, loading, and saving task templates on disk
- **WHEN** templates are saved via `TaskTemplateStorage::save_template` into a templates directory and read back via `load_template` and `list_templates`
- **THEN** each template round-trips `id`, `name`, `group` (`"play"` | `"setpiece"`), `description`, and `code` faithfully, overwriting on update and returning templates sorted deterministically by `id`

#### Scenario: Rejecting invalid template IDs and blank template names in storage
- **WHEN** `load_template` or `save_template` receives an empty, uppercase, whitespace-containing, or path-traversal `template_id` (such as `""`, `"BadId"`, `"a b"`, `"../x"`), or `save_template` receives a blank `name`
- **THEN** storage returns an invalid-input error without reading outside the base directory or writing any file

#### Scenario: Serializing and deserializing tasks.toml with mandatory 7 handler sections
- **WHEN** `TasksTomlDto` serializes and deserializes 7 handler entries mixing `kind = "template"` (with and without `params`) and `kind = "code"`
- **THEN** round-trip preserves all 7 tasks, omits `[<handler>.params]` when `params` is empty, rejects unknown fields or extra sections, and rejects any `tasks.toml` missing one or more of the 7 handler sections

### Requirement: Built-in Base Template Library

The repository SHALL provide a `templates/` directory containing a non-empty set of valid `*.toml` task templates using readable English `snake_case` filenames.

#### Scenario: All built-in templates in templates/ load and compile cleanly
- **WHEN** an integration test loads every template from the workspace `templates/` directory through `TaskTemplateStorage`, validates each with `ynwa-tasks` against the default `26x40` pitch grid, and compiles each into Lua scripts
- **THEN** the `templates/` directory is non-empty, every template present loads cleanly, validates with zero errors and zero warnings, and compiles to non-empty Lua code
