# Proposal

## Why

Managing player behavior directly through raw FootballScript handlers creates a high barrier to entry for players who want to configure tactics without writing code. Introducing a dedicated task-template domain crate (`ynwa-tasks`), filesystem template library storage, and initial base templates establishes the backend foundation for task-based team authoring without breaking existing `*.fs` team storage or simulation flows.

## What Changes

- Add a new workspace crate `ynwa-tasks` (depending only on `ynwa-fs-compiler` among workspace crates) implementing:
  - Domain types `TaskTemplate` (`id`, `name`, `group: TaskGroup::Play | SetPiece`, `description`, `code`), `Task` (`Templated { template_id, params }` | `InlineCode { code }`), `PlayerTasks`, and `TeamTasks`, reusing `HandlerKind`, `AnalysisConfig`, and `Diagnostic` from `ynwa-fs-compiler`.
  - Description placeholder parser extracting `{let <name> = <default>}` declarations and `{<name>}` references without rejecting unknown `{...}` placeholders.
  - `let`-prefix assembly (`let <name> = <value>`) with parameter override resolution (ignoring extra keys, falling back to template defaults) and diagnostic span line/offset compensation (shifting diagnostics in `code` by prefix lines/bytes and zeroing span positions for errors and warnings originating inside the prefix).
  - Standalone validation for templates (`validate_template`, requiring non-blank `name` and allowing empty `code`) and inline code (`validate_inline_code`), plus 7-handler player compilation and strict/partial-roster team compilation (`compile_team`, `compile_partial_team`) returning Lua scripts and collecting roster, unknown-template, and compiler diagnostics.
- Extend `ynwa-repository` (adding dependency on `ynwa-tasks`) with:
  - `TaskTemplateStorage` for pure filesystem persistence of `templates/<template_id>.toml` (`list_templates`, `load_template`, `save_template`, validating ASCII `[a-z0-9_-]` `template_id` and non-blank `name`, without delete or compiler coupling).
  - TOML DTOs for `templates/<template_id>.toml` (`TaskTemplateTomlDto`) and `players/<NN>/tasks.toml` (`TasksTomlDto` with all 7 handler sections mandatory and tagged enum `TaskEntryDto` omitting empty `params`), leaving existing `FsTeamStorage` (`*.fs`) and `FsCompiledTeamRepository` intact until the next change.
- Populate `templates/` with the 24 base task templates (21 play + 3 set-piece) from `context/arch/tasks.md` using readable English `snake_case` IDs (cleaning minor Russian description typos) and verify their loading and clean compilation (0 errors, 0 warnings) via an integration test in `ynwa-repository`.

## Capabilities

### New Capabilities
- `task-templates`: Defines the `ynwa-tasks` task/template domain model, description placeholder parsing, `let`-prefix assembly and diagnostic compensation, template/inline/team compilation contracts, `TaskTemplateStorage` filesystem persistence, `templates/<id>.toml` and `tasks.toml` TOML schemas, and validation of the built-in template library.
  - Adds acceptance scenarios:
    - `Parsing description placeholders and references`
    - `Assembling let-prefix with parameter overrides and defaults`
    - `Compensating diagnostic spans for code and let-prefix diagnostics`
    - `Validating a valid template and rejecting blank name or invalid code`
    - `Validating inline code with optional current player context`
    - `Compiling a full 11x7 team of templated and inline tasks`
    - `Compiling a partial test roster of 1..=11 players with all 7 tasks each`
    - `Collecting roster, unknown-template, and compiler errors across a team`
    - `Listing, loading, and saving task templates on disk`
    - `Rejecting invalid template IDs and blank template names in storage`
    - `Serializing and deserializing tasks.toml with mandatory 7 handler sections`
    - `All built-in templates in templates/ load and compile cleanly`

### Modified Capabilities
- `architecture`: Add `ynwa-tasks` to the acyclic Cargo workspace dependency graph (`ynwa-tasks -> ynwa-fs-compiler`; `ynwa-repository -> ynwa-core, ynwa-fs-compiler, ynwa-tasks`).
  - Modifies scenario: `Prohibiting reverse dependencies across layers`
  - Adds scenario: `Task template crate depends only on compiler crate`

## Impact

- Root `Cargo.toml` (adds `ynwa-tasks` workspace member).
- New crate `ynwa-tasks/`.
- `ynwa-repository/` (`Cargo.toml`, `dto.rs`, new `task_template_storage.rs`, `template_id.rs`, unit and integration tests).
- New top-level directory `templates/` containing 24 `*.toml` task template files.
- No changes to existing `teams/*.fs`, `FsTeamStorage`, `FsCompiledTeamRepository`, `ynwa-core`, `ynwa-football`, `ynwa-app-service`, `ynwa-app`, or integration test scenarios.

