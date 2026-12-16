# Tasks

## 1. Add `Decision::Shoot` and Goal-Mouth Aiming in `ynwa-core` and `ynwa-decisions`

- [x] 1.1 (Red) Add unit tests in `ynwa-core/src/tests/action_tests.rs` and `ynwa-core/src/tests/decision_system_tests.rs` for `Decision::Shoot`: (a) deterministic center aim at `temperature = 0.0` for both `Team::A` and `Team::B`; (b) goal-mouth aim sampling within `[min_x + GOAL_POST_MARGIN, max_x - GOAL_POST_MARGIN]` at `temperature = 1.0` before `shot_accuracy` deviation; (c) no-op when caller does not own the ball; (d) `Setup(_)` rejects `Decision::Shoot` with Stop fallback, `Restart(_)` and `Play` accept it without orientation flip. Add `LuaDecision` parsing test for `{action="shoot", reason?}` in `ynwa-decisions`. Confirm tests fail.
- [x] 1.2 (Green) Add `Decision::Shoot` to `ynwa-core`, implement goal-mouth aim sampling and launch in `ActionSystem`, update `DecisionSystem` / `orientation` / `codec` / `journal`, and add `"shoot"` variant to `LuaDecision` in `ynwa-decisions`. Confirm `cargo test -p ynwa-core -p ynwa-decisions` passes.

## 2. Update `stdlib.toml`, `stdlib.lua`, and Compiler/Stdlib Tests

- [x] 2.1 (Red) Update `ynwa-fs-compiler` registry tests and `ynwa-script-tests` to expect `basic_position`, `attack_position`, `defence_position`, `shoot_to_goal`, `kick_to(position)` `1.0` m field margin, `default_goalkeeper_with_ball` fallback to `Decision::Shoot`, and `nil` / absence for the 8 retired actions (`run_to_{start,attack,defence}_position`, `kick_to_opponent_goal`, `pass_{ahead,behind,left,right}_to`). Confirm tests fail.
- [x] 2.2 (Green) Update `ynwa-scripts/stdlib.toml` and `ynwa-scripts/preambles/stdlib.lua` (implementing `basic_position`/`attack_position`/`defence_position` directly over `my_tactical_positions()`, removing retired actions and `local run_to_tactical_position`, updating `default_goalkeeper_cover_position` missing-`"defence"` fallback to `stop("no_defence_position")`, and keeping internal `local` forward-lead helper for `default_set_piece_kick` and `default_goalkeeper_with_ball`). Confirm `cargo test -p ynwa-fs-compiler -p ynwa-script-tests` passes.

## 3. Migrate Teams, Template, Integration Scenarios, and User Docs

- [x] 3.1 Update all FootballScript files in `teams/*`, `context/user-docs/template/`, and `ynwa-integration-testing/scenarios/` to use `run_to basic_position / attack_position / defence_position`, `shoot_to_goal`, and `kick_to position_{ahead,behind,left,right}(...)` instead of the retired actions.
- [x] 3.2 Update `context/user-docs/footballscript_guide.md`, `context/user-docs/scripting_player.md`, and `context/user-docs/team_tactics_authoring_guide.md` to document the simplified standard library (and verify all guide examples + template with `ynwa-fsc check`), and review `context/football-script/dsl-spec.md` to ensure all examples and terminology stay consistent.
- [x] 3.3 Run full workspace checks (`cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`) and confirm zero errors or warnings.

