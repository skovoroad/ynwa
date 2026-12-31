## MODIFIED Requirements

### Requirement: TeamRepository Contract and Filesystem Team Layout

`ynwa-repository` SHALL provide `FsTeamStorage` (`Strict` 11x7 mode enforcing `validate_team_budget` on load/save, and `PartialFixture` 1..=11 mode checking `10..=100` rates) persisting per-player tasks in `players/<NN>/tasks.toml` with all 7 handler sections mandatory in both modes, plus `FsCompiledTeamRepository` taking `FsTeamStorage`, `TaskTemplateStorage`, and `AnalysisConfig` to load referenced templates lazily and compile teams via `ynwa-tasks`.

#### Scenario: Player TOML schemas, tactical squad numbers, and custom play regions
- **WHEN** `FsCompiledTeamRepository` loads a task-based team directory (in strict or partial-fixture mode)
- **THEN** `meta.toml` (when present) provides `display_name: String` and `skill_budget` (defaulting to `team_id` and `None`), `static.toml` provides `name: String` (empty names permitted) and `u32` rates, `tactical.toml` provides `number: u32`, mandatory single-cell `[play_positions]` (`basic`, `attack`, `defence`), and single-cell `[set_piece_positions]` (or `"on_ball"` on `own` keys), and `players/<NN>/tasks.toml` compiles via `ynwa-tasks` into the player's Lua script
- **AND** `"kick off opp"` is stored only under `"kick off opp"` and is not registered under `"start"`

#### Scenario: Multi-cell range or missing `basic` play position in `tactical.toml` fails loading
- **WHEN** a team directory contains a `tactical.toml` with a multi-cell range (such as `"M1:N1"` or `"A1:B2"`) in `[play_positions]` or `[set_piece_positions]`, or omits `basic`, `attack`, or `defence` in `[play_positions]`
- **THEN** team loading / validation returns a descriptive `Err(...)` naming the player and invalid or missing key

#### Scenario: Missing player `script.lua` fails team loading
- **WHEN** `FsTeamStorage::new(base)` or `FsTeamStorage::new_partial(base)` loads a player directory that omits `tasks.toml` or omits any of the 7 required handler sections in `tasks.toml`
- **THEN** `load_team` returns `Err(...)` naming the missing file or section without defaulting omitted handlers to `decision: stop`

#### Scenario: FsTeamStorage lists, loads, and saves FootballScript team directories
- **WHEN** a caller saves an 11x7 `FsTeamData` (with step-10 skills within `skill_budget`, including uncompilable inline code or invalid parameter override drafts) via `FsTeamStorage::save_team`, lists available teams via `list_teams`, and loads it back via `load_team`
- **THEN** `list_teams` returns every team's `id` and `display_name` sorted by `id`, `load_team` round-trips all attributes, single-cell positions, and 11 `players/<NN>/tasks.toml` files without running the compiler, and strict-mode `load_team` / `save_team` reject over-budget teams, non-step-10 skills, invalid `team_id`, `skill_budget` mutations, or missing required files with descriptive `Err(...)`

#### Scenario: FsCompiledTeamRepository loads and compiles a FootballScript team directory
- **WHEN** `FsCompiledTeamRepository::load_team(team_id)` loads a task-based team directory via `FsTeamStorage` and `TaskTemplateStorage` (in strict or partial-fixture mode)
- **THEN** it loads only the unique `template_id`s referenced by the team's `Task::Templated` entries (skipping `templates/` when all tasks are `Task::InlineCode`), compiles the team via `ynwa-tasks` (`compile_team` in strict mode, `compile_partial_team` in partial-fixture mode), and returns `Ok(TeamRecord)` with compiled player scripts; missing `tasks.toml`, unknown `template_id`, corrupted referenced template TOML, invalid player counts/numbers, or FootballScript compilation errors return `Err(...)` with descriptive diagnostics
