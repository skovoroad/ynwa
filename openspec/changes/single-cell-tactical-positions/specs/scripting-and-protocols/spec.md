## MODIFIED Requirements

### Requirement: TeamRepository Contract and Filesystem Team Layout

`ynwa-repository` SHALL provide `FsTeamStorage::new(base)` (strict 11×7 production mode) and `FsTeamStorage::new_partial(base)` (explicit partial-fixture mode for tests allowing `1..=11` players and defaulting omitted `<HandlerKind>.fs` files to `decision: stop`), plus `FsCompiledTeamRepository` compiling FootballScript teams via `ynwa-fs-compiler` into `TeamRecord`. `LuaFixtureTeamRepository` SHALL NOT exist; every repository path compiles FootballScript. Every `tactical.toml` MUST declare single-cell (`GridCell`) positions for mandatory `[play_positions]` (`basic`, `attack`, `defence`) and `[set_piece_positions]` (or `"on_ball"` on `own` keys), and `"kick off opp"` MUST NOT be aliased as `"start"`.

#### Scenario: Player TOML schemas, tactical squad numbers, and custom play regions
- **WHEN** `FsCompiledTeamRepository` loads a FootballScript team directory (in strict or partial-fixture mode)
- **THEN** `meta.toml` (when present) provides `display_name: String` (or `TeamRecord::display_name` defaults to `team_id`), `static.toml` provides non-empty `name: String` and `u32` rates (`reaction_rate`, `speed_rate`, `tackle_rate`, `shot_power`, `shot_accuracy` in `10..=100`), `tactical.toml` provides `number: u32`, `[play_positions]` with mandatory single-cell keys `basic`, `attack`, and `defence`, and `[set_piece_positions]` with single-cell keys (or `"on_ball"` on the 4 `own` keys), and `<HandlerKind>.fs` files compile into the player's Lua script
- **AND** `"kick off opp"` is stored only under `"kick off opp"` and is not registered under `"start"`

#### Scenario: Multi-cell range or missing `basic` play position in `tactical.toml` fails loading
- **WHEN** a team directory contains a `tactical.toml` with a multi-cell range (such as `"M1:N1"` or `"A1:B2"`) in `[play_positions]` or `[set_piece_positions]`, or omits `basic`, `attack`, or `defence` in `[play_positions]`
- **THEN** team loading / validation returns a descriptive `Err(...)` naming the player and invalid or missing key

#### Scenario: Missing player `script.lua` fails team loading
- **WHEN** strict `FsTeamStorage::new(base)` loads a player directory that omits any of the 7 required `<HandlerKind>.fs` files
- **THEN** `load_team` returns `Err(...)` naming the missing `.fs` file
- **AND** in explicit partial-fixture mode (`FsTeamStorage::new_partial(base)`), omitted `<HandlerKind>.fs` files default to `decision: stop` while `1..=11` players are permitted

#### Scenario: FsTeamStorage lists, loads, and saves FootballScript team directories
- **WHEN** a caller saves a 11×7 `FsTeamData` (including uncompilable FootballScript draft text) via `FsTeamStorage::save_team`, lists available teams via `list_teams`, and loads it back via `load_team`
- **THEN** `list_teams` returns every team's `id` and `display_name` sorted by `id`, `load_team` round-trips all attributes, single-cell positions (`basic`, `attack`, `defence`, and set-piece keys), `preamble.fs`, and 77 handler `.fs` files without running the compiler, and invalid static attributes (`name` empty or rate outside `10..=100`), invalid `team_id`, or missing required files return descriptive `Err(...)`

#### Scenario: FsCompiledTeamRepository loads and compiles a FootballScript team directory
- **WHEN** `FsCompiledTeamRepository::load_team(team_id)` loads a FootballScript team directory via `FsTeamStorage` containing `preamble.fs` and 11 players (`1..=11`, or `1..=11` in explicit partial-fixture mode) each with `static.toml`, `tactical.toml`, and `<HandlerKind>.fs` files
- **THEN** it compiles the team via `ynwa-fs-compiler` (`assemble_team` in strict mode, `assemble_partial_team` in partial-fixture mode) and returns `Ok(TeamRecord)` with ready-to-run Lua preamble and compiled player scripts; missing files, invalid player counts/numbers, or FootballScript compilation errors return `Err(...)` with descriptive diagnostics
