# Tasks

## 1. Sector geometry in `ynwa-core`

- [x] 1.1 Red: declare the `BallControlSector` struct and `pub fn ball_control_sector(state: &BallState) -> Option<BallControlSector>` (body `todo!()`) in `ynwa-core/src/ball_control.rs`, and add unit tests in `ynwa-core/src/tests/ball_control_tests.rs` covering the `None` cases (possessed ball, no `last_possessing_team`, speed `< 1.0` m/s) and the geometry values (apex equals ball position, direction equals normalized planar velocity, `half_angle == max_kick_deviation(50)`, `radius == speed² / 7 + 5.0`). Verify red with `cargo test -p ynwa-core ball_control_sector`.
- [x] 1.2 Green: implement `ball_control_sector` and refactor `ball_control_team` to reuse it for the free-ball case. Verify `cargo test -p ynwa-core ball_control` passes (new sector tests plus all existing `ball_control_team` tests unchanged).

## 2. Sector overlay in `ynwa-player`

- [x] 2.1 Red: add a `sector_outline` stub and a `#[cfg(test)] #[path = "renderer_tests.rs"] mod tests;` block in `ynwa-player/src/renderer.rs`, and write `ynwa-player/src/renderer_tests.rs` asserting a closed field-space polyline for an axis-aligned direction and for a non-axis direction with a fixed `segments` count. Verify red with `cargo test -p ynwa-player sector_outline`.
- [x] 2.2 Green: implement `sector_outline` and `draw_ball_control_sector`, and call the latter from `render_field` after `draw_corner_flags` and before `draw_players`. Verify `cargo test -p ynwa-player sector_outline` passes and `cargo build -p ynwa-player` succeeds.

## 3. Regression and visual verification

- [x] 3.1 Run `cargo test`, `cargo clippy --all-targets`, and `cargo fmt --check` across the workspace; verify zero failures and zero warnings.
- [x] 3.2 Run `./tools/replay.sh ~/.ynwa/scenarios/ball_control_retained_pass_team_a.jsonl` and confirm the pale-gray sector outline appears while the free ball rolls with a teammate in the sector, and disappears once the ball is possessed or stops.

## 4. Opt-in CLI flag `--show-ball-control-sector`

- [x] 4.1 Red: declare `pub show_ball_control_sector: bool` on `Cli`, temporarily initialized to `false` in `parse`, and add tests in `ynwa-player/src/cli_tests.rs` asserting the default is `false`, `--show-ball-control-sector` sets it to `true`, it is accepted with `--replay` and `--record`, and a duplicate is rejected. Verify the non-default cases fail with `cargo test -p ynwa-player cli`.
- [x] 4.2 Green: parse `--show-ball-control-sector` in `cli.rs`, thread the flag through `render_scene` into `render_field`, make `run_replay` receive the `Cli`, and call `draw_ball_control_sector` only when the flag is set. Verify `cargo test -p ynwa-player cli` passes and `cargo build -p ynwa-player` succeeds.
- [x] 4.3 Run `cargo test`, `cargo clippy --all-targets`, and `cargo fmt --check` across the workspace; verify zero failures and zero warnings.
- [x] 4.4 Visually verify `./tools/replay.sh ~/.ynwa/scenarios/ball_control_retained_pass_team_a.jsonl` shows no sector outline by default, and `ynwa-player --replay <file> --show-ball-control-sector` shows it while the ball is in flight.
