# Tasks

## 1. Single-Cell `GridCell` Parsing in `ynwa-core`

- [ ] 1.1 (Red) Add parameterized unit tests in `ynwa-core` for bounded single-cell parsing (`GridCell::from_grid_notation`), asserting valid cells (`"A1"`, `"m22"`, `"Z40"`) succeed while multi-cell ranges (`"A1:B2"`, `"M1:N1"`, `"A1:A1"`), malformed labels (`""`, `"A0"`, `"1A"`), and out-of-bounds cells (`"AA1"`, `"A41"`) return `Err`. Confirm tests fail.
- [ ] 1.2 (Green) Implement `GridCell::from_grid_notation` in `ynwa-core/src/region.rs` and confirm tests pass.

## 2. Replace `REGION_START_POSITION` with `REGION_BASIC_POSITION` in `ynwa-core`

- [ ] 2.1 (Red) Update `ynwa-core` game initialization tests to expect `GameBuilder::with_stage(GameStage::Play)` to spawn players at `regions["basic"].center()` and panic when `"basic"` is missing. Confirm tests fail.
- [ ] 2.2 (Green) Replace `REGION_START_POSITION` (`"start"`) with `REGION_BASIC_POSITION` (`"basic"`) in `ynwa-core/src/game.rs` and update internal test builders/tests in `ynwa-core`. Confirm `cargo test -p ynwa-core` passes.

## 3. Enforce Single-Cell Positions and Mandatory `basic` Key in `ynwa-football` and `ynwa-repository`

- [ ] 3.1 (Red) Add unit tests in `ynwa-football` asserting that: (a) multi-cell ranges in `[play_positions]` or `[set_piece_positions]` return `Err`; (b) missing `basic`, `attack`, or `defence` in `[play_positions]` returns `Err`; (c) `"kick off opp"` is not registered under `"start"`. Confirm tests fail.
- [ ] 3.2 (Green) Update `ynwa-football/src/lib.rs` to parse `[play_positions]` and `[set_piece_positions]` via `GridCell::from_grid_notation`, validate `PLAY_POSITION_KEYS` (`basic`, `attack`, `defence`), and remove the `"kick off opp"` -> `"start"` alias. Update `ynwa-repository` tests to include `basic` in `[play_positions]`. Confirm `cargo test -p ynwa-football -p ynwa-repository` passes.

## 4. Migrate Teams, Template, Integration Scenarios, and User Docs

- [ ] 4.1 Update `tactical.toml` in `teams/*`, `context/user-docs/template/`, and `ynwa-integration-testing/scenarios/` to replace multi-cell entries (e.g. `"M1:N1"` -> `"M1"`, `"M5:N5"` -> `"M5"`) and add `basic` to `[play_positions]`.
- [ ] 4.2 In the template goalkeeper `context/user-docs/template/players/01/{team_has_ball,team_has_set_piece}.fs`, replace `decision: run_to_defence_position` with `decision: run_to region M1:N1` to preserve the former run target (the single-cell profile can no longer express the multi-cell region).
- [ ] 4.3 Update `context/user-docs/scripting_player.md` and `context/user-docs/team_tactics_authoring_guide.md` to document single-cell tactical positions, mandatory `basic` play position, removal of the `"start"` alias, and the hardcoded-region pattern for preserving multi-cell run targets.
- [ ] 4.4 Run full workspace checks (`cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`) and confirm zero errors or warnings.

