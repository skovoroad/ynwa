# Tasks

## 1. Core `GameBuilder`

- [x] 1.1 Red: add a `game_builder` unit test in `ynwa-core/src/tests/game_tests.rs` asserting `GameBuilder::new(config, rng).build()` defaults (`Setup("kick off")`, `restart_team: None`, `restart_position: None`), `.with_stage(Play)` yields `Requested` decisions, and `.with_restart_team(Some(Team::A))` sets `state.restart_team`; run `cargo test -p ynwa-core` and confirm it fails to compile (red)
- [x] 1.2 Green: add `GameBuilder` in `ynwa-core/src/game.rs` (struct with `config`/`rng`/`stage`/`restart_team`, `new`, `with_stage`, `with_restart_team`, and `build` that moves the current `with_stage` body), delete `Game::new`/`Game::with_stage`, and migrate every `ynwa-core` call site (`src/tests/*.rs`, `src/systems/integration_tests.rs`, and the inline `#[cfg(test)]` tests in `src/systems/decision/scripted_decision_maker.rs`); run `cargo test -p ynwa-core` and confirm green

## 2. Football crate

- [x] 2.1 Green: migrate `ynwa-football` — `src/lib.rs` `create_game` to a single `GameBuilder::new(config, rng).with_stage(stage).with_restart_team(...).build()` expression with `restart_team = Some(Team::A)` for `Setup("kick off")`, plus `src/replay.rs`, `src/test_utils.rs`, and all `src/tests/*.rs`; run `cargo test -p ynwa-football` and confirm green

## 3. Downstream crates and verification

- [x] 3.1 Green: migrate `ynwa-script-tests/src/lib.rs`, `ynwa-script-tests/tests/team_orientation.rs`, and `ynwa-integration-testing/src/tests/{compare_tests,loader_tests}.rs` to `GameBuilder`; run `cargo test --workspace` and confirm green
- [x] 3.2 Run `cargo clippy --workspace --all-targets` and `cargo fmt --check`; confirm zero warnings and zero formatting diffs
