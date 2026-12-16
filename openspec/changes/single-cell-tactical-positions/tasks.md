# Tasks

## 1. Single-Cell `GridCell` Parsing and Center Calculation in `ynwa-core`

- [x] 1.1 (Red) Add parameterized unit tests in `ynwa-core` for bounded single-cell parsing (`GridCell::from_grid_notation`), asserting valid cells (`"A1"`, `"m22"`, `"Z40"`) succeed while multi-cell ranges (`"A1:B2"`, `"M1:N1"`, `"A1:A1"`), malformed labels (`""`, `"A0"`, `"1A"`), and out-of-bounds cells (`"AA1"`, `"A41"`) return `Err`, and unit tests asserting `GridCell::center` matches `Region::new(cell, cell).center`. Confirm tests fail.
- [x] 1.2 (Green) Implement `GridCell::from_grid_notation` and `GridCell::center` in `ynwa-core/src/region.rs` and confirm tests pass.

## 2. Replace `PlayerDef::regions` with `PlayerDef::tactical_positions: HashMap<String, GridCell>` and Update `context.me.tactical_positions` in `ynwa-core`

- [x] 2.1 (Red) Update `ynwa-core` game initialization tests to expect `GameBuilder::with_stage(GameStage::Play)` to spawn players at `tactical_positions["basic"].center()` and panic when `"basic"` is missing, and update `ScriptedDecisionMaker::build_context` tests to expect `context.me.tactical_positions` as `{<key>: {x, y, z}}` in Team Orientation (with no `me.regions` or `display_notation`). Confirm tests fail.
- [x] 2.2 (Green) Replace `PlayerDef::regions: HashMap<String, Region>` with `PlayerDef::tactical_positions: HashMap<String, GridCell>`, rename `REGION_START_POSITION` (`"start"`) to `TACTICAL_POSITION_BASIC` (`"basic"`) in `ynwa-core/src/game.rs` and `ynwa-core/src/lib.rs`, update `ScriptedDecisionMaker::build_context` to emit `me.tactical_positions` via `cell.center()` + `Self::position_to_json`, and update internal test builders/tests in `ynwa-core`. Confirm `cargo test -p ynwa-core` passes.

## 3. Update `core.lua`, `stdlib.lua`, and `ynwa-script-tests`

- [x] 3.1 (Red) Update `ynwa-script-tests` helpers (`PlayerDef::new` with `HashMap<String, GridCell>` and `TACTICAL_POSITION_BASIC`) and `stdlib_functions.rs` tests to expect `my_tactical_positions()` returning `{<key>: {x, y, z}}` and `run_to_{start,attack,defence}_position` / `default_goalkeeper_cover_position` consuming `{x, y, z}`. Confirm tests fail.
- [x] 3.2 (Green) Replace `my_regions()` with `my_tactical_positions()` in `ynwa-scripts/preambles/core.lua`, and update `ynwa-scripts/preambles/stdlib.lua` (`local run_to_tactical_position`, `run_to_{start,attack,defence}_position`, `default_goalkeeper_cover_position`) to read point `{x, y, z}` directly. Confirm `cargo test -p ynwa-script-tests` passes.

## 4. Enforce Single-Cell Positions and Mandatory `basic` Key in `ynwa-football` and `ynwa-repository`

- [x] 4.1 (Red) Add unit tests in `ynwa-football` asserting that: (a) multi-cell ranges in `[play_positions]` or `[set_piece_positions]` return `Err`; (b) missing `basic`, `attack`, or `defence` in `[play_positions]` returns `Err`; (c) `"kick off opp"` is not registered under `"start"`. Confirm tests fail.
- [x] 4.2 (Green) Update `ynwa-football/src/lib.rs` to parse `[play_positions]` and `[set_piece_positions]` via `GridCell::from_grid_notation`, flip `Team::B` via `GridCell::flip_orientation`, validate `PLAY_POSITION_KEYS` (`basic`, `attack`, `defence`), and remove the `"kick off opp"` -> `"start"` alias. Update `ynwa-football/src/game_manager.rs` to read `tactical_positions.get(key)` and wrap as `Decision::Run(DecisionTarget::Region(Region::new(*cell, *cell)))`. Update `ynwa-football`, `ynwa-repository`, and `ynwa-integration-testing` unit tests to use `GridCell` / `TACTICAL_POSITION_BASIC` and include `basic` in `[play_positions]`. Confirm `cargo test -p ynwa-football -p ynwa-repository` passes.

## 5. Migrate Teams, Template, Integration Scenarios, and User Docs

- [x] 5.1 Update `tactical.toml` in `teams/*`, `context/user-docs/template/`, and `ynwa-integration-testing/scenarios/` to replace multi-cell entries (e.g. `"M1:N1"` -> `"M1"`, `"M5:N5"` -> `"M5"`) and add `basic` to `[play_positions]`.
- [x] 5.2 In the template goalkeeper `context/user-docs/template/players/01/{team_has_ball,team_has_set_piece}.fs`, replace `decision: run_to_defence_position` with `decision: run_to region M1:N1` to preserve the former run target (the single-cell profile can no longer express the multi-cell region).
- [x] 5.3 Update `context/user-docs/scripting_player.md` and `context/user-docs/team_tactics_authoring_guide.md` to document single-cell tactical positions, mandatory `basic` play position, removal of the `"start"` alias, and the hardcoded-region pattern for preserving multi-cell run targets.
- [x] 5.4 Run full workspace checks (`cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`) and confirm zero errors or warnings.

