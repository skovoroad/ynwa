# Tasks

## 1. `run_to_position` Action

- [x] 1.1 Red: add tests in `ynwa-script-tests/tests/stdlib_functions.rs` covering `run_to_position(pos, reason?)` for interior targets, custom reason composition (`"custom | run_to_position(x,z)"`), and zero-margin boundary clamping (`[0, W] x [0, L]`); run `cargo test -p ynwa-script-tests --test stdlib_functions` and confirm they fail
- [x] 1.2 Green: implement `run_to_position(pos, reason?)` in `ynwa-scripts/preambles/stdlib.lua` using `clamp_to_field(pos, 0.0)` and `compose_reason`; run `cargo test -p ynwa-script-tests --test stdlib_functions` and confirm they pass

## 2. Directional Position Offset Queries

- [x] 2.1 Red: add parameterized tests in `ynwa-script-tests/tests/stdlib_functions.rs` for `position_ahead`, `position_behind`, `position_left`, and `position_right` (interior shifts, composability with `run_to_position`/`distance`, and clamping at all four field edges); run `cargo test -p ynwa-script-tests --test stdlib_functions` and confirm they fail
- [x] 2.2 Green: implement `position_ahead`, `position_behind`, `position_left`, and `position_right` in `ynwa-scripts/preambles/stdlib.lua`; run `cargo test -p ynwa-script-tests --test stdlib_functions` and confirm they pass

## 3. Team A / Team B Symmetry & Verification

- [x] 3.1 Red/Green: add Team A vs Team B orientation symmetry tests in `ynwa-script-tests/tests/team_orientation.rs` for all four directional helpers combined with `run_to_position`; run `cargo test -p ynwa-script-tests --test team_orientation` and confirm they pass
- [x] 3.2 Run full verification (`cargo test`, `cargo clippy --workspace --all-targets`, `cargo fmt --check`) and confirm zero warnings or failures

