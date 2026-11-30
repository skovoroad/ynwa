# Tasks

## 1. Core `Setup` Script Invocation and `context.game` Extension (`ynwa-core`)

- [ ] 1.1 Red: add unit tests in `ynwa-core` verifying that `DecisionSystem` invokes `DecisionMaker` during `GameStage::Setup(_)` when `needs_decision == true`, skips re-invocation once `current_decision` is `Some(...)`, and rejects `Decision::Kick` in `Setup(_)` by recording `last_error` and assigning `Decision::Stop`; run `cargo test -p ynwa-core` and confirm they fail
- [ ] 1.2 Green: update `DecisionSystem::update` in `ynwa-core/src/systems/decision/decision_system.rs` to allow `DecisionMaker` invocation in `Setup(_)` when `needs_decision == true` and handle `Decision::Kick` rejection with `Stop` fallback; run `cargo test -p ynwa-core` and confirm they pass
- [ ] 1.3 Red: add unit tests in `ynwa-core` verifying that `ScriptedDecisionMaker` executes in `Setup(_)` and serializes `context.game.stage` (`"play"` | `"setup"`) and `context.game.restart_team` (`"A"` | `"B"` | `null`); run `cargo test -p ynwa-core` and confirm they fail
- [ ] 1.4 Green: update `ScriptedDecisionMaker` in `ynwa-core/src/systems/decision/scripted_decision_maker.rs` to allow `Setup(_)` execution and include `stage` and `restart_team` in `context.game`; run `cargo test -p ynwa-core` and confirm they pass

## 2. Lua Preamble Setup Dispatch (`core.lua`, `stdlib.lua`)

- [ ] 2.1 Red: add tests in `ynwa-script-tests/tests/dispatch_tests.rs` verifying `make_decision()` in `Setup` dispatches `"team_has_set_piece"` vs `"opponent_has_set_piece"` with priority `player_play` -> `team_play` -> built-in defaults (`run_to_attack_position` / `run_to_defence_position`) for both `Team::A` and `Team::B`; run `cargo test -p ynwa-script-tests --test dispatch_tests` and confirm they fail
- [ ] 2.2 Green: add internal `is_setup_stage()` and `restart_team()` in `ynwa-scripts/preambles/core.lua` and update `make_decision()` in `ynwa-scripts/preambles/stdlib.lua` with `Setup` dispatch and built-in fallbacks; run `cargo test -p ynwa-script-tests --test dispatch_tests` and confirm they pass

## 3. Fixed vs Floating Set Pieces, Clamping, Push-Out, and Extra Pass (`ynwa-football`)

- [ ] 3.1 Red: update startup validation tests in `ynwa-football` to assert the 8 mandatory fixed `SET_PIECE_KEYS` (4 `own` with `on_ball`, 4 `opp` without `on_ball`) and removal of `"throw in ..."` keys, plus `Touchline` `restart_position` clamping to `[0, W] x [0, L]`; run `cargo test -p ynwa-football` and confirm they fail
- [ ] 3.2 Green: trim `SET_PIECE_KEYS` and `ON_BALL_REQUIRED_KEYS` in `ynwa-football/src/lib.rs` to the 8 fixed keys, remove `"throw in"` key resolution and clamp `Touchline` `restart_position` in `ynwa-football/src/game_manager.rs`, and update `ynwa-football/src/test_utils.rs`; run `cargo test -p ynwa-football` and confirm they pass
- [ ] 3.3 Red: add parameterized tests in `ynwa-football/src/tests/game_manager_tests.rs` for floating `Setup("throw in")`: (a) leaving initial `current_decision == None`, (b) defensive push-out (`R_min = 2.0` m) for violating `Run` targets, violating `Stop` positions, coincident points, and corner clamping fallback, and (c) extra setup pass selecting the closest attacking player (with lowest-index tie-break) when none is within `1.0` m of `restart_position`, holding `Setup` until arrival, and direct `Play` transition when an attacker is already within `1.0` m; run `cargo test -p ynwa-football` and confirm they fail
- [ ] 3.4 Green: implement floating set-piece orchestration (delegation, defensive push-out, and extra taker pass) in `ynwa-football/src/game_manager.rs`; run `cargo test -p ynwa-football` and confirm they pass

## 4. Team Configs, Preambles, Scenarios, and Full Verification

- [ ] 4.1 Remove `"throw in ..."` keys from all `tactical.toml` files under `teams/`, `context/user-docs/template/`, and `ynwa-script-tests/scenarios/`, and add explicit `team_has_set_piece` / `opponent_has_set_piece` handlers to `team_play` and `goalkeeper_play` in each team's `preamble.lua` and `context/user-docs/template/preamble.lua`
- [ ] 4.2 Run full workspace verification (`cargo test`, `cargo clippy --workspace --all-targets`, `cargo fmt --check`) and confirm all tests pass with zero warnings

