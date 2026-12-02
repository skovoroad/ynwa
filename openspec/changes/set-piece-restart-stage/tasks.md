# Tasks

## 1. `GameStage::Restart(String)` and Core Systems (`ynwa-core`)

- [ ] 1.1 Red: add unit tests in `ynwa-core` covering `GameStage::Restart` serde round-trip, `PlayerReactionSystem` and `BallPossessionSystem` being no-ops in `Restart(_)`, `DecisionSystem` executing only the taker (`DecisionState::Requested`) in `Restart(_)` and falling back to nearest-teammate `Decision::Kick` + `last_error` on `Run`/`Stop`/`Err`, and `ScriptedDecisionMaker` serializing `context.game.stage == "restart"`; run `cargo test -p ynwa-core` and confirm they fail
- [ ] 1.2 Green: add `GameStage::Restart(String)` in `ynwa-core/src/game.rs`, update `PlayerReactionSystem`, `BallPossessionSystem`, `DecisionSystem`, and `ScriptedDecisionMaker`; run `cargo test -p ynwa-core` and confirm they pass

## 2. Lua Restart Dispatch and `default_set_piece_kick` (`core.lua`, `stdlib.lua`)

- [ ] 2.1 Red: add tests in `ynwa-script-tests/tests/stdlib_functions.rs` and `dispatch_tests.rs` verifying `default_set_piece_kick(reason?)` passes to the nearest teammate (excluding self) and `make_decision()` in `Restart` dispatches `player_play.i_have_set_piece` -> `team_play.i_have_set_piece` -> `default_set_piece_kick`; run `cargo test -p ynwa-script-tests` and confirm they fail
- [ ] 2.2 Green: add internal `is_restart_stage()` in `ynwa-scripts/preambles/core.lua` and `default_set_piece_kick(reason?)` + `Restart` dispatch in `ynwa-scripts/preambles/stdlib.lua`; run `cargo test -p ynwa-script-tests` and confirm they pass

## 3. Initial Kick-Off & `Setup -> Restart -> Play` Lifecycle (`ynwa-football`)

- [ ] 3.1 Red: add/update tests in `ynwa-football` asserting that `FootballWorldBuilder::build()` sets `restart_team == Some(Team::A)` for default `Setup("kick off")` and that `FootballGameManager` transitions `Setup(reason) -> Restart(reason)` (granting possession and `DecisionState::Requested` only to the taker) -> `Play` (waking all players once `possessed_by` becomes `None`); run `cargo test -p ynwa-football` and confirm they fail
- [ ] 3.2 Green: set `restart_team = Some(Team::A)` for initial `Setup("kick off")` in `ynwa-football/src/lib.rs` and implement `Setup -> Restart -> Play` in `ynwa-football/src/game_manager.rs`; run `cargo test -p ynwa-football` and confirm they pass

## 4. Viewer, Team Preambles, Template, and Full Verification

- [ ] 4.1 Red/Green: add `GameStage::Restart` UI label test in `ynwa-player/src/ui_tests.rs` and update `GameStage` matches in `ynwa-player/src/main.rs` and UI formatting; run `cargo test -p ynwa-player` and confirm it passes
- [ ] 4.2 Add explicit `i_have_set_piece` handlers to `team_play` (`default_set_piece_kick`) and `goalkeeper_play` (`default_goalkeeper_with_ball`) in all teams under `teams/` and in `context/user-docs/template/preamble.lua`
- [ ] 4.3 Run full workspace verification (`cargo test`, `cargo clippy --workspace --all-targets`, `cargo fmt --check`) and confirm zero warnings or failures

