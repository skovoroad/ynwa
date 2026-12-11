## MODIFIED Requirements

### Requirement: Team and Player Script Authoring Rules (Layers 3 and 4)

Layer 3 raw-Lua fixture preambles (`preamble.lua`, shared helpers only, no `team_play`) and Layer 4 player scripts (`players/<NN>/script.lua`, all 7 reaction handlers explicitly defined, no `player_play`) used by `LuaFixtureTeamRepository` (and emitted Lua from `ynwa-fs-compiler`) SHALL: (1) use only the user-facing API without `context`/`GAME_DATA`, (2) never override `make_decision()`, (3) never hand-craft `{action=...}`, (4) avoid `get_teammates()`/`get_opponents()` and nested loops, (5) never read raw `.x`/`.y`/`.z`, and (6) define all 7 global handler functions explicitly.

#### Scenario: Partial `player_play` override falling back to `team_play`
- **WHEN** a team script defines legacy `team_play` or `player_play` tables instead of the 7 global handler functions
- **THEN** `make_decision()` ignores `player_play` and `team_play` and raises a missing-handler error rather than falling back to `team_play`

#### Scenario: Explicit 7-handler player script referencing team preamble helpers
- **WHEN** `preamble.lua` defines shared helper functions (e.g. `press_or_defend`, `defender_with_ball`) without `team_play`, and a player's `script.lua` explicitly assigns all 7 handlers (`i_have_ball = defender_with_ball`, `ball_is_free = press_or_defend`, ..., `i_have_set_piece = default_set_piece_kick`)
- **THEN** `make_decision()` invokes each assigned handler directly for its matching state without any fallback chain

#### Scenario: DSL-aligned loop via iterator helpers
- **WHEN** a team preamble iterates (without nesting) with `each(...)` or `order_by_<key>_<dir>(...)` over `teammates(...)` or `opponents(...)`, and does not call `get_teammates()` or `get_opponents()`
- **THEN** the script complies with Rule (4) and remains compatible with FootballScript transpilation

### Requirement: TeamRepository Contract and Filesystem Team Layout

`ynwa-repository` SHALL provide two `ynwa_core::repository::TeamRepository` implementations: (1) `CompiledTeamRepo` wrapping a `TeamStore` and `ynwa-fs-compiler` to resolve a team, load its active tactic version, and compile FootballScript into `TeamRecord`; and (2) `LuaFixtureTeamRepository::new(base)` for raw-Lua integration-test fixture directories (`<base>/<team_id>/preamble.lua`, optional `meta.toml`, and `players/<NN>/{static.toml,tactical.toml,script.lua}`).

#### Scenario: Player TOML schemas, tactical squad numbers, and custom play regions
- **WHEN** `LuaFixtureTeamRepository` loads a raw-Lua fixture team directory
- **THEN** `meta.toml` (when present) provides `display_name: String` (or `TeamRecord::display_name` defaults to `team_id`), `static.toml` provides non-empty `name: String` and `u32` rates (`reaction_rate`, `speed_rate`, `tackle_rate`, `shot_power`, `shot_accuracy` in `10..=100`), `tactical.toml` provides `number: u32`, optional `[play_positions]`, and `[set_piece_positions]`, and `script.lua` provides the player's Lua script string

#### Scenario: Missing player `script.lua` fails team loading
- **WHEN** `LuaFixtureTeamRepository` loads a fixture directory where a player directory omits `script.lua`
- **THEN** `load_team` returns `Err(...)` naming the missing `script.lua`

#### Scenario: CompiledTeamRepo compiles active FootballScript tactic into TeamRecord
- **WHEN** `CompiledTeamRepo::load_team(query)` loads a team from `TeamStore` whose active tactic version is valid FootballScript
- **THEN** it compiles the preamble and all 11×7 handlers via `assemble_team` and returns `Ok(TeamRecord)` with ready-to-run Lua preamble and 11 player scripts; if compilation fails, it returns `Err(...)` with formatted diagnostics
