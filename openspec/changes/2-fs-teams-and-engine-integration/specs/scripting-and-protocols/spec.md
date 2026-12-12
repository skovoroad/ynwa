## MODIFIED Requirements

### Requirement: TeamRepository Contract and Filesystem Team Layout

`ynwa-repository` SHALL provide `FsTeamStorage::new(base)` for listing, loading, and saving FootballScript team directories (`<base>/<team_id>/{meta.toml, preamble.fs, players/<NN>/{static.toml, tactical.toml, <7 HandlerKind>.fs}}` without invoking the compiler), and two filesystem `ynwa_core::repository::TeamRepository` implementations: (1) `FsCompiledTeamRepository::new(storage, config)` compiling a team from `FsTeamStorage` via `ynwa-fs-compiler` into `TeamRecord`; and (2) `LuaFixtureTeamRepository::new(base)` for raw-Lua integration-test fixture directories (`<base>/<team_id>/preamble.lua`, optional `meta.toml`, and `players/<NN>/{static.toml, tactical.toml, script.lua}`).

#### Scenario: Player TOML schemas, tactical squad numbers, and custom play regions
- **WHEN** `LuaFixtureTeamRepository` loads a raw-Lua fixture team directory
- **THEN** `meta.toml` (when present) provides `display_name: String` (or `TeamRecord::display_name` defaults to `team_id`), `static.toml` provides non-empty `name: String` and `u32` rates (`reaction_rate`, `speed_rate`, `tackle_rate`, `shot_power`, `shot_accuracy` in `10..=100`), `tactical.toml` provides `number: u32`, optional `[play_positions]`, and `[set_piece_positions]`, and `script.lua` provides the player's Lua script string

#### Scenario: Missing player `script.lua` fails team loading
- **WHEN** `LuaFixtureTeamRepository` loads a fixture directory where a player directory omits `script.lua`
- **THEN** `load_team` returns `Err(...)` naming the missing `script.lua`

#### Scenario: FsTeamStorage lists, loads, and saves FootballScript team directories
- **WHEN** a caller saves a 11×7 `FsTeamData` (including uncompilable FootballScript draft text) via `FsTeamStorage::save_team`, lists available teams via `list_teams`, and loads it back via `load_team`
- **THEN** `list_teams` returns every team's `id` and `display_name` sorted by `id`, `load_team` round-trips all attributes, positions, `preamble.fs`, and 77 handler `.fs` files without running the compiler, and invalid static attributes (`name` empty or rate outside `10..=100`), invalid `team_id`, or missing required files return descriptive `Err(...)`

#### Scenario: FsCompiledTeamRepository loads and compiles a FootballScript team directory
- **WHEN** `FsCompiledTeamRepository::load_team(team_id)` loads a FootballScript team directory via `FsTeamStorage` containing `preamble.fs` and 11 players (`1..=11`) each with `static.toml`, `tactical.toml`, and all 7 `<HandlerKind>.fs` files
- **THEN** it compiles the team via `assemble_team` and returns `Ok(TeamRecord)` with ready-to-run Lua preamble and 11 player scripts; missing files, invalid player counts/numbers, or FootballScript compilation errors return `Err(...)` with descriptive diagnostics
