## MODIFIED Requirements

### Requirement: TeamRepository Contract and Filesystem Team Layout

`ynwa-repository` SHALL provide `FsTeamStorage::new(base)` (strict 11×7 production mode) and `FsTeamStorage::new_partial(base)` (explicit partial-fixture mode for tests allowing `1..=11` players and defaulting omitted `<HandlerKind>.fs` files to `decision: stop`), plus `FsCompiledTeamRepository` compiling FootballScript teams via `ynwa-fs-compiler` into `TeamRecord`. `LuaFixtureTeamRepository` SHALL NOT exist; every repository path compiles FootballScript.

#### Scenario: Player TOML schemas, tactical squad numbers, and custom play regions
- **WHEN** `FsCompiledTeamRepository` loads a FootballScript team directory (in strict or partial-fixture mode)
- **THEN** `meta.toml` (when present) provides `display_name: String` (or `TeamRecord::display_name` defaults to `team_id`), `static.toml` provides non-empty `name: String` and `u32` rates (`reaction_rate`, `speed_rate`, `tackle_rate`, `shot_power`, `shot_accuracy` in `10..=100`), `tactical.toml` provides `number: u32`, optional `[play_positions]`, and `[set_piece_positions]`, and `<HandlerKind>.fs` files compile into the player's Lua script

#### Scenario: Missing player `script.lua` fails team loading
- **WHEN** strict `FsTeamStorage::new(base)` loads a player directory that omits any of the 7 required `<HandlerKind>.fs` files
- **THEN** `load_team` returns `Err(...)` naming the missing `.fs` file
- **AND** in explicit partial-fixture mode (`FsTeamStorage::new_partial(base)`), omitted `<HandlerKind>.fs` files default to `decision: stop` while `1..=11` players are permitted

#### Scenario: FsTeamStorage lists, loads, and saves FootballScript team directories
- **WHEN** a caller saves a 11×7 `FsTeamData` (including uncompilable FootballScript draft text) via `FsTeamStorage::save_team`, lists available teams via `list_teams`, and loads it back via `load_team`
- **THEN** `list_teams` returns every team's `id` and `display_name` sorted by `id`, `load_team` round-trips all attributes, positions, `preamble.fs`, and 77 handler `.fs` files without running the compiler, and invalid static attributes (`name` empty or rate outside `10..=100`), invalid `team_id`, or missing required files return descriptive `Err(...)`

#### Scenario: FsCompiledTeamRepository loads and compiles a FootballScript team directory
- **WHEN** `FsCompiledTeamRepository::load_team(team_id)` loads a FootballScript team directory via `FsTeamStorage` containing `preamble.fs` and 11 players (`1..=11`, or `1..=11` in explicit partial-fixture mode) each with `static.toml`, `tactical.toml`, and `<HandlerKind>.fs` files
- **THEN** it compiles the team via `ynwa-fs-compiler` (`assemble_team` in strict mode, `assemble_partial_team` in partial-fixture mode) and returns `Ok(TeamRecord)` with ready-to-run Lua preamble and compiled player scripts; missing files, invalid player counts/numbers, or FootballScript compilation errors return `Err(...)` with descriptive diagnostics

