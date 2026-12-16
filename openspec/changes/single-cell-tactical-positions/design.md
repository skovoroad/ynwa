# Design

## Context

`tactical.toml` currently stores `[play_positions]` (`attack`, `defence`) and `[set_piece_positions]` (8 mandatory keys) as arbitrary `HashMap<String, String>` entries parsed into `Region` via `Region::from_grid_notation` in `ynwa-football/src/lib.rs`. During conversion into `PlayerDef`, `"kick off opp"` is also duplicated into `regions["start"]` (`REGION_START_POSITION`), which `GameBuilder::with_stage(GameStage::Play)` uses for initial player placement.

This change prepares the data model for exposing tactical positions as `position` globals in FootballScript (in `simplify-stdlib-actions`) and for point-based tactical board UIs. See `proposal.md` for motivation.

## Goals / Non-Goals

**Goals:**
- Enforce single-cell (`GridCell`) notation for every `[play_positions]` and `[set_piece_positions]` entry (other than `"on_ball"` on the 4 `own` set-piece keys).
- Make the single-cell invariant unrepresentable to violate in Rust by replacing `PlayerDef::regions: HashMap<String, Region>` with `PlayerDef::tactical_positions: HashMap<String, GridCell>`.
- Replace `context.me.regions: {<key>: {min_x, max_x, min_z, max_z, display_notation}}` with `context.me.tactical_positions: {<key>: {x, y, z}}` in Team Orientation, and update internal `core.lua` (`my_tactical_positions()`) and `stdlib.lua` consumers accordingly.
- Make `basic`, `attack`, and `defence` mandatory in `[play_positions]`.
- Replace `REGION_START_POSITION = "start"` with `TACTICAL_POSITION_BASIC = "basic"` and remove the implicit `"kick off opp"` -> `"start"` alias.
- Keep `Region` and `area` completely intact for FootballScript `region A1:B2` literals, named field zones, `is_in_area`, `Decision::Run(Region)`, and integration-test `final_state` checks.

**Non-Goals:**
- Changing FootballScript `stdlib.toml` globals/actions or removing `run_to_{start,attack,defence}_position` (handled in `simplify-stdlib-actions`).
- Introducing multi-cell per-player tactical regions (if ever needed later, they should be a separate typed field such as `tactical_regions: HashMap<String, Region>` rather than mixing points and areas in one map).

## Decisions

### 1. Single-cell `GridCell` type in `PlayerDef::tactical_positions` and team loading
- **Decision:** Add `GridCell::from_grid_notation(s: &str, dims: GridDimensions) -> Result<GridCell, RegionError>` (rejecting any string containing `:`, including degenerate `"A1:A1"`, as well as malformed or out-of-bounds cell notations) and `GridCell::center(&self, dims: GridDimensions, field_width_meters: f32) -> Point3D` in `ynwa-core::region`. Replace `PlayerDef::regions: HashMap<String, Region>` with `PlayerDef::tactical_positions: HashMap<String, GridCell>` in `ynwa-core::game`. In `ynwa-football/src/lib.rs`, parse all `[play_positions]` and `[set_piece_positions]` values (except `"on_ball"`) via `GridCell::from_grid_notation` and flip `Team::B` cells via existing `GridCell::flip_orientation`. In `ynwa-football/src/game_manager.rs`, convert the setup target cell into `Decision::Run(DecisionTarget::Region(Region::new(*cell, *cell)))`.
- **Rationale:** Makes invalid multi-cell tactical positions unrepresentable in the core domain model (project rule 9) while keeping `Region` intact for FootballScript `region A1:B2` literals and `DecisionTarget::Region`. Wrapping the setup cell in `Region::new(*cell, *cell)` inside `FootballGameManager` preserves identical `Setup` movement, journal `DecisionAssigned` payloads, and `ynwa-player` grid notation display.
- **Alternative considered:** Keeping `PlayerDef::regions: HashMap<String, Region>` and enforcing single-cell only at TOML load time. Rejected because it leaves the invariant unenforced in `ynwa-core`, forces artificial `(min + max) / 2` averaging in Lua, and mixes point-valued tactical positions with rectangular areas.

### 2. Point-valued `context.me.tactical_positions` in Lua
- **Decision:** In `ScriptedDecisionMaker::build_context` (`ynwa-core/src/systems/decision/scripted_decision_maker.rs`), replace `me.regions: {<key>: {min_x, max_x, min_z, max_z, display_notation}}` with `me.tactical_positions: {<key>: {x, y, z}}`, computing each cell's center via `cell.center(grid_dims, field_width)` and transforming it into Team Orientation via the existing `Self::position_to_json` helper. Drop `display_notation` (unused by `stdlib.lua` and all teams). In `core.lua`, replace internal `my_regions()` with `my_tactical_positions()`. In `stdlib.lua`, replace `local run_to_region_obj` with `local run_to_tactical_position`, update `run_to_{start,attack,defence}_position` to read `my_tactical_positions()`, and simplify `default_goalkeeper_cover_position` to use `defence.z`.
- **Rationale:** Every Lua consumer of tactical positions needs only a point `{x, y, z}` (matching `my_position()` and `ball_position()`). Reusing `position_to_json` eliminates ~35 lines of manual rectangle bounds calculation and `Team::B` rectangle flipping in `scripted_decision_maker.rs` and lets `simplify-stdlib-actions` expose `basic_position` / `attack_position` / `defence_position` directly without midpoint math.

### 3. Mandatory `[play_positions]` keys (`basic`, `attack`, `defence`)
- **Decision:** Add `PLAY_POSITION_KEYS = &["basic", "attack", "defence"]` and `validate_play_position_keys` in `ynwa-football/src/lib.rs` (mirroring `SET_PIECE_KEYS` and `validate_set_piece_keys`).
- **Rationale:** Guarantees that every loaded football team has all three play positions before a match starts, so `GameBuilder::with_stage(GameStage::Play)` and future `basic_position` / `attack_position` / `defence_position` stdlib globals can rely on their presence.

### 4. Replacing `"start"` with `"basic"` in `ynwa-core`
- **Decision:** Rename `REGION_START_POSITION` (`"start"`) to `TACTICAL_POSITION_BASIC` (`"basic"`) in `ynwa-core/src/game.rs` (and re-export in `ynwa-core/src/lib.rs`), remove the `"kick off opp"` -> `"start"` alias in `ynwa-football/src/lib.rs`, and update `GameBuilder::with_stage(GameStage::Play)` (and `Restart(_)`) to spawn players at `tactical_positions["basic"].center()`.
- **Rationale:** Follows project rule 11 (no backward-compatibility shims). `"kick off opp"` is a defensive set-piece position and does not represent a player's neutral open-play position.

### 5. Goalkeeper `"M1:N1"` / `"M5:N5"` migration
- **Decision:** Replace `"M1:N1"` with `"M1"` and `"M5:N5"` with `"M5"` in the goalkeeper template `context/user-docs/template/players/01/tactical.toml` (the only remaining multi-cell goalkeeper entries). `teams/*/players/01/tactical.toml` and `ynwa-integration-testing` scenario goalkeepers are already single-cell and only need `basic` added. Set `basic` equal to `defence` for goalkeepers (e.g. `"M1"` in the template) and choose balanced `basic` cells (between `defence` and `attack`, or equal to `defence` for deep defenders) for outfield players.
- **Decision:** Preserve the goalkeeper's run-to-defence behavior exactly. `run_to_defence_position` targets the region center on both axes, so collapsing `defence = "M1:N1"` to `"M1"` would shift the target by half a cell in X. In the template goalkeeper's `team_has_ball.fs` and `team_has_set_piece.fs`, replace `decision: run_to_defence_position` with the explicit former region `decision: run_to region M1:N1`. This mirrors `teams/coventry/players/01/*.fs`, which already hardcodes former multi-cell regions next to a single-cell profile.
- **Rationale:** `default_goalkeeper_cover_position` only uses `defence`'s Z coordinate and clamps `ball.x` to the goal posts, so `"M1"` behaves identically to `"M1:N1"` there and no change is needed. `attack = "M5:N5"` is not consumed by any goalkeeper handler, so collapsing it to `"M5"` loses no behavior.

## Risks / Trade-offs

- **Risk:** Existing unit/integration tests that construct `PlayerDef::new` with `HashMap<String, Region>` and `REGION_START_POSITION` (`"start"`) will fail to compile until updated.
  - **Mitigation:** All 34 Rust files calling `PlayerDef::new` already reference `REGION_START_POSITION` and require editing for the `"start"` -> `"basic"` rename; switching their maps from `Region` to `GridCell` happens in the same pass and simplifies test builders.
- **Risk:** `stdlib.lua`'s `run_to_start_position` still references `my_tactical_positions()["start"]` until `simplify-stdlib-actions` removes it.
  - **Mitigation:** Since no team in `teams/` uses `run_to_start_position`, this only affects `ynwa-script-tests`'s unit test for `run_to_start_position` (which constructs its own test positions); `simplify-stdlib-actions` removes `run_to_start_position` immediately after.

## Test Strategy

| Test | Location | Traces to |
|---|---|---|
| Parameterized `GridCell` bounded notation parsing (`from_grid_notation`): valid single cells (`"A1"`, `"m22"`, `"Z40"`), rejected multi-cell ranges (`"A1:B2"`, `"M1:N1"`, `"A1:A1"`), malformed (`""`, `"A0"`, `"1A"`), out-of-bounds (`"AA1"`, `"A41"`); plus `GridCell::center` matches `Region::new(c, c).center` | `ynwa-core/src/region.rs` (`*_tests.rs`) | `coordinate-system` / *Rejecting malformed, inverted, or out-of-bounds TOML grid notation* |
| `GameBuilder::with_stage(GameStage::Play)` spawns players at `tactical_positions["basic"].center()` and panics if `"basic"` is missing | `ynwa-core/src/tests/game_tests.rs` | `core-simulation` / *Immediate initial ball pickup readiness and selective spec override* |
| `ScriptedDecisionMaker::build_context` serializes `context.me.tactical_positions` as `{x, y, z}` matching `cell.center()` for `Team::A` and `flip_point_orientation(cell.center())` for `Team::B`, with no `me.regions` or `display_notation` | `ynwa-core/src/systems/decision/scripted_decision_maker.rs` tests | `scripting-and-protocols` / *Exact `context` fields, `display_notation`, and kick ownership retention* |
| `core.lua` exposes `my_tactical_positions()` (not `my_regions()`); `stdlib.lua` `run_to_{start,attack,defence}_position` and `default_goalkeeper_cover_position` read `{x, y, z}` from `my_tactical_positions()` | `ynwa-script-tests/tests/stdlib_functions.rs` | `scripting-and-protocols` / *Layer 1 `core.lua` function catalog*, *Layer 2 `stdlib.lua` utilities, actions, and `make_decision()` dispatch* |
| Team loading rejects multi-cell range in `[play_positions]` or `[set_piece_positions]` and rejects missing `basic` / `attack` / `defence`; stores `"kick off opp"` without creating `"start"` alias, and flips single-cell `Team::B` positions symmetrically | `ynwa-football/src/lib.rs` tests | `scripting-and-protocols` / *Player TOML schemas, tactical squad numbers, and custom play regions*, *Multi-cell range or missing `basic` play position in `tactical.toml` fails loading* |
| `FsTeamStorage` round-trips `basic`, `attack`, `defence` single-cell positions | `ynwa-repository/src/fs_team_storage_tests.rs` | `scripting-and-protocols` / *FsTeamStorage lists, loads, and saves FootballScript team directories* |
| Full workspace verification (`cargo test`, `cargo clippy`, `cargo fmt --check`) including all `teams/` and `ynwa-integration-testing` scenarios | Workspace CI | All modified scenarios |

