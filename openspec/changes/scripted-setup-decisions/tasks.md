# Tasks

## 1. Core `Setup` Script Invocation and `context.game` Extension (`ynwa-core`)

- [ ] 1.1 Red: add/update unit tests in `ynwa-core` verifying that `DecisionSystem` invokes `DecisionMaker` during `GameStage::Setup(_)` when `needs_decision == true`, flips `Team::B` output, clears `needs_decision`, and does not re-invoke on subsequent `Setup` ticks while `current_decision` is `Some(...)`; run `cargo test -p ynwa-core` and confirm they fail.
- [ ] 1.2 Green: remove the early `Setup(_)` bypass in `DecisionSystem::update` (`ynwa-core/src/systems/decision/decision_system.rs`); run `cargo test -p ynwa-core` and confirm they pass.
- [ ] 1.3 Red: add/update unit tests in `ynwa-core` verifying that `ScriptedDecisionMaker` executes in `Setup(_)` and serializes `context.game.stage` (`"play"` | `"setup"`) and `context.game.restart_team` (`"A"` | `"B"` | `null`); run `cargo test -p ynwa-core` and confirm they fail.
- [ ] 1.4 Green: update `ScriptedDecisionMaker` (`ynwa-core/src/systems/decision/scripted_decision_maker.rs`) to allow `Setup(_)` execution and include `stage` and `restart_team` in `context.game`; run `cargo test -p ynwa-core` and confirm they pass.

## 2. Lua Preamble Setup Dispatch (`core.lua`, `stdlib.lua`)

- [ ] 2.1 Red: add tests in `ynwa-script-tests/tests/dispatch_tests.rs` verifying `make_decision()` in `Setup` dispatches `"team_has_set_piece"` vs `"opponent_has_set_piece"` with priority `player_play` -> `team_play` -> built-in defaults (`run_to_attack_position` / `run_to_defence_position`) for both `Team::A` and `Team::B`; run `cargo test -p ynwa-script-tests --test dispatch_tests` and confirm they fail.
- [ ] 2.2 Green: add internal `is_setup_stage()` and `restart_team()` in `ynwa-scripts/preambles/core.lua` and update `make_decision()` in `ynwa-scripts/preambles/stdlib.lua` with `Setup` dispatch and built-in fallbacks; run `cargo test -p ynwa-script-tests --test dispatch_tests` and confirm they pass.

## 3. Workspace Verification

- [ ] 3.1 Run `cargo test --workspace`, `cargo clippy --workspace --all-targets`, and `cargo fmt --check` and confirm all tests pass with no warnings.

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- This change is the prerequisite for `floating-throw-in-handlers` and `reject-setup-kick-decisions`.

