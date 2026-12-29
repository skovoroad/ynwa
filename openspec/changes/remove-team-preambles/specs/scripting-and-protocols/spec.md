## REMOVED Requirements

### Requirement: Team and Player Script Authoring Rules (Layers 3 and 4)
**Reason**: Team-level Lua preambles (Layer 3 `teams/<id>/preamble.lua`) are removed; player scripts are standalone.
**Migration**: Replaced by `Player Script Authoring Rules (Layer 3)`.

## ADDED Requirements

### Requirement: Player Script Authoring Rules (Layer 3)

Layer 3 compiled player scripts (all 7 reaction handlers explicitly defined, no team preamble, no `team_play` / `player_play`) SHALL: (1) use only the user-facing API without `context`/`GAME_DATA`, (2) never override `make_decision()`, (3) never hand-craft `{action=...}`, (4) avoid `get_teammates()`/`get_opponents()` and nested loops, and (5) never read raw `.x`/`.y`/`.z`.

#### Scenario: Partial `player_play` override falling back to `team_play`
- **WHEN** a player script defines legacy `team_play` or `player_play` tables instead of the 7 global handler functions
- **THEN** `make_decision()` ignores `player_play` and `team_play` and raises a missing-handler error rather than falling back to `team_play`

#### Scenario: Explicit standalone 7-handler player script
- **WHEN** a player script explicitly defines all 7 global handler functions (`i_have_ball`, `ball_is_free`, `team_has_ball`, `opponent_has_ball`, `i_have_set_piece`, `team_has_set_piece`, `opponent_has_set_piece`) without a team preamble
- **THEN** `make_decision()` invokes each defined handler directly for its matching state without any fallback chain

#### Scenario: DSL-aligned loop via iterator helpers
- **WHEN** a player script iterates (without nesting) with `each(...)` or `order_by_<key>_<dir>(...)` over `teammates(...)` or `opponents(...)`, and does not call `get_teammates()` or `get_opponents()`
- **THEN** the script complies with Rule (4) and remains compatible with FootballScript transpilation

## MODIFIED Requirements

### Requirement: Lua VM Lifecycle and Stage Gating

At `DecisionEngine::new`, each VM SHALL bind `static_data` **once** to global `GAME_DATA` **before** executing `"{core_preamble}\n{stdlib_preamble}"` **once**, so top-level system preamble code can read `GAME_DATA` at load time. On each `DecisionEngine::make_decision(idx, context)` call, the VM MUST overwrite global `context`, re-execute the player's compiled Lua script, and invoke `make_decision()`. `ScriptedDecisionMaker` SHALL delegate in both `Play` and `Setup(_)`.

#### Scenario: Preamble persistence vs player script re-execution
- **WHEN** `DecisionEngine::make_decision` runs across consecutive ticks for the same player
- **THEN** tables/functions declared in `core.lua` and `stdlib.lua` persist across ticks within that player's VM, while top-level statements in the player's compiled script re-execute on every call before `make_decision()` runs

#### Scenario: `GAME_DATA` available at preamble load time
- **WHEN** `DecisionEngine::new` initializes a player VM whose `stdlib.lua` reads `GAME_DATA` at top level (outside any function)
- **THEN** `GAME_DATA` is already bound in the VM and preamble loading succeeds without `attempt to index a nil value (global 'GAME_DATA')`

### Requirement: Engine Config and `GAME_DATA` JSON Schema

Engine initialization SHALL pass `{"players": [{"script", "static_data"}]}` (without `team_preambles` or `players[].team`) where each player's `static_data` (exposed as `GAME_DATA`) contains `field: {width, length, columns, rows}`, `physics: {max_kick_speed, max_player_speed, avg_player_speed, ball_friction}` sourced from `ynwa-core` constants, and `zones` transformed into that player's team orientation (`Team::B` coordinates and arc angles flipped, while zone keys `<name>` / `<name>_a` / `<name>_b` keep their canonical names).

#### Scenario: Zone JSON representations in `GAME_DATA.zones`
- **WHEN** `Field` zones are serialized into `GAME_DATA.zones`
- **THEN** rectangles serialize as `{"type": "rectangle", "min_x", "max_x", "min_z", "max_z"}`, circles as `{"type": "circle", "center_x", "center_z", "radius"}`, arcs as `{"type": "arc", "center_x", "center_z", "radius", "start_angle", "end_angle"}` in **degrees** (`Team::B` rotates arc angles by 180°: `start_angle = start + 180.0`, `end_angle = end + 180.0`, normalized so `start_angle` falls in `[-180, 180)` and the span is preserved), and points as `{"type": "point", "x", "z", "tolerance": 0.5}`

#### Scenario: Physics constants in `GAME_DATA.physics`
- **WHEN** a player's `GAME_DATA` is initialized
- **THEN** `GAME_DATA.physics` contains `max_kick_speed`, `max_player_speed`, `avg_player_speed`, and `ball_friction` matching the engine's `kick_speed(100)`, `MAX_SPEED_METERS_PER_SECOND`, `AVG_SPEED_METERS_PER_SECOND`, and `BALL_FRICTION_DECELERATION` constants

### Requirement: TeamRepository Contract and Filesystem Team Layout

`ynwa-repository` SHALL provide `FsTeamStorage::new(base)` (strict 11×7 production mode) and `FsTeamStorage::new_partial(base)` (explicit partial-fixture mode for tests allowing `1..=11` players and defaulting omitted `<HandlerKind>.fs` files to `decision: stop`), plus `FsCompiledTeamRepository` compiling FootballScript teams via `ynwa-fs-compiler` into `TeamRecord` (without `preamble.fs` or `TeamRecord.preamble`). `LuaFixtureTeamRepository` SHALL NOT exist; every repository path compiles FootballScript. `team_id` MUST be a non-blank identifier containing only Latin letters, digits, spaces, hyphens, and underscores, and empty player `name` values in `static.toml` SHALL be permitted. Every `tactical.toml` MUST declare single-cell (`GridCell`) positions for mandatory `[play_positions]` (`basic`, `attack`, `defence`) and `[set_piece_positions]` (or `"on_ball"` on `own` keys), and `"kick off opp"` MUST NOT be aliased as `"start"`.

#### Scenario: Player TOML schemas, tactical squad numbers, and custom play regions
- **WHEN** `FsCompiledTeamRepository` loads a FootballScript team directory (in strict or partial-fixture mode)
- **THEN** `meta.toml` (when present) provides `display_name: String` (or `TeamRecord::display_name` defaults to `team_id`), `static.toml` provides `name: String` (empty names permitted) and `u32` rates (`reaction_rate`, `speed_rate`, `tackle_rate`, `shot_power`, `shot_accuracy` in `10..=100`), `tactical.toml` provides `number: u32`, `[play_positions]` with mandatory single-cell keys `basic`, `attack`, and `defence`, and `[set_piece_positions]` with single-cell keys (or `"on_ball"` on the 4 `own` keys), and `<HandlerKind>.fs` files compile into the player's Lua script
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
- **THEN** `list_teams` returns every team's `id` and `display_name` sorted by `id`, `load_team` round-trips all attributes, single-cell positions (`basic`, `attack`, `defence`, and set-piece keys), and 77 handler `.fs` files without reading/writing `preamble.fs` or running the compiler, and invalid static attributes (rate outside `10..=100`), invalid `team_id` (empty, blank, path-traversal, or outside the allowed charset), or missing required files return descriptive `Err(...)`

#### Scenario: FsCompiledTeamRepository loads and compiles a FootballScript team directory
- **WHEN** `FsCompiledTeamRepository::load_team(team_id)` loads a FootballScript team directory via `FsTeamStorage` containing 11 players (`1..=11`, or `1..=11` in explicit partial-fixture mode) each with `static.toml`, `tactical.toml`, and `<HandlerKind>.fs` files (with no `preamble.fs`)
- **THEN** it compiles the team via `ynwa-fs-compiler` (`assemble_team` in strict mode, `assemble_partial_team` in partial-fixture mode) and returns `Ok(TeamRecord)` with compiled player scripts; missing files, invalid player counts/numbers, or FootballScript compilation errors return `Err(...)` with descriptive diagnostics
