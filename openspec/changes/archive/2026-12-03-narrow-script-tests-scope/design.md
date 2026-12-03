# Design

## Context

`ynwa-script-tests` is a test-only crate (`src/lib.rs` exists solely so integration tests can import its helpers). Its tests live in `tests/basic_scripts.rs`, `tests/dispatch_tests.rs`, `tests/stdlib_functions.rs`, and `tests/team_orientation.rs`. It loads the real preambles from `<workspace>/ynwa-scripts/preambles/{core,stdlib}.lua` via relative `CARGO_MANIFEST_DIR` paths, plus team fixtures from `fixtures/`. A `scenarios/` directory holds four `goal_kick_team*` team sets that no test references.

The same concerns are also covered elsewhere:

- `ynwa-core/src/systems/decision/decision_parser.rs` unit tests cover JSON -> `Decision` parsing (stop/cell/point/kick/region/reason).
- `ynwa-core/src/systems/decision/scripted_decision_maker.rs` unit tests cover context building, region/zone `GAME_DATA`, and team orientation.
- `ynwa-integration-testing` scenarios cover parsing end-to-end (`decision_targets_*`), team symmetry (`decision_symmetry_*`), and full physical runs.

Since this change was authored, `remove-ball-decision-target` removed `target_type = "ball"` (so `ynwa-script-tests` now has `test_run_to_ball_target_type_is_rejected` instead of the old run-to-ball parsing tests), `fill-stdlib-test-gaps` added the `scripting-and-protocols` per-function standard-library coverage requirement and grew `stdlib_functions.rs` to 75 tests, and several stdlib changes added five `Team::A`/`Team::B` symmetry tests to `team_orientation.rs`. These decisions reflect that current state.

## Goals / Non-Goals

**Goals:**

- Reduce `ynwa-script-tests` to tests that only the real-preamble layer can provide.
- Remove the `scenarios/` directory and the duplicated parsing/orientation/context tests.
- Keep (and where needed, backfill) coverage so no behavior regresses.

**Non-Goals:**

- Do not rename `ynwa-script-tests` or change the crate/folder composition.
- Do not move preamble loading to a data crate or change how `core.lua`/`stdlib.lua` are read.
- Do not modify `ynwa-core`, `ynwa-football`, `ynwa-decisions`, or `ynwa-player` behavior (only add unit tests in `ynwa-core` where removal would otherwise leave a gap).

## Decisions

### 1. Keep boundary: "Lua preamble contract tests"

Keep a test only if it executes the real `core.lua` or `stdlib.lua` and asserts an exact `Decision`/`reason`, a pure-function boundary, or `make_decision()` dispatch routing.

- **Keep all of** `tests/dispatch_tests.rs` (15 tests) — `make_decision()` state routing across `Play`/`Setup`/`Restart` and `player_play` over `team_play`.
- **Keep all of** `tests/stdlib_functions.rs` (75 tests) — the per-function `core.lua`/`stdlib.lua` coverage required by `scripting-and-protocols`.
- **Keep the stdlib-level symmetry tests in** `tests/team_orientation.rs` (5 tests): `chase_ball` lead, `pass_to` lead, directional position helpers, corner side, and `kick_to_region` `Team::A`/`Team::B` symmetry — they execute the real `stdlib.lua` and assert exact symmetric decisions, which no Rust-side test can.
- **Keep from** `tests/basic_scripts.rs`: `test_kick_if_ball_owner` (uses `am_i_ball_owner`/`ball_owner`) and `test_get_opponent_goal_returns_valid_zone` (uses `get_opponent_goal`).

### 2. Remove list

- From `tests/team_orientation.rs`: the six Rust-side coordinate orientation tests (`test_team_a_cell_unchanged`, `test_team_b_cell_flipped`, `test_team_a_region_unchanged`, `test_team_b_region_flipped`, `test_team_b_point_flipped`, `test_team_b_stop_unchanged`) — already covered by `scripted_decision_maker.rs` orientation tests and the `decision_symmetry_*`/`decision_targets_*_team_b` scenarios. The five stdlib-level symmetry tests stay.
- From `tests/basic_scripts.rs`: the JSON -> `Decision` parsing tests (`test_stop_decision`, `test_run_to_cell_decision`, `test_run_to_region_decision`, `test_run_to_point_decision`, `test_kick_decision`) and the context-shape tests (`test_context_structure`, `test_ball_owner_team_context`), which directly access `context` and duplicate `scripted_decision_maker.rs`. (`test_run_to_ball_target_type_is_rejected` is not deleted here — it moves to `ynwa-core`, see Decision 4.)
- `scenarios/` (4 directories) — delete; unreferenced by any test.

### 3. Consolidate surviving `basic_scripts.rs` tests

After removal, `basic_scripts.rs` holds the two preamble-function tests plus `test_run_to_ball_target_type_is_rejected`. Move the two preamble-function tests into `tests/stdlib_functions.rs` (which already mixes `core.lua` and `stdlib.lua` function tests), move `test_run_to_ball_target_type_is_rejected` into `ynwa-core`'s `decision_parser` unit tests, and delete `tests/basic_scripts.rs`. Result: `dispatch_tests.rs` + `stdlib_functions.rs` + `team_orientation.rs` (symmetry only), matching the narrowed role.

### 4. Close the coverage gaps removal would otherwise create

Removing the parsing/context tests would silently drop two boundary checks. Backfill them in `ynwa-core` as part of this change:

- Unknown `target_type` rejection (`"ball"`) — `target_type = "ball"` was removed from the parser by `remove-ball-decision-target`, and `ynwa-script-tests`'s `test_run_to_ball_target_type_is_rejected` is the only test asserting it. Move that assertion into a `decision_parser.rs` unit test so the `scripting-and-protocols` scenario "Removed `"ball"` target_type rejected" stays covered without `ynwa-script-tests` re-testing parsing.
- Complete context schema (`context.me.*`, `teammates`, `opponents`, `ball.*`, `game.*`) — add a `scripted_decision_maker.rs` unit test asserting the full field set, replacing the direct-`context`-access Lua tests. Existing `scripted_decision_maker.rs` tests cover individual fields (game stage/restart/reason, region boundaries, ball owner team, velocity orientation) but not the complete schema in one place.

### 5. Remove now-unused helpers

After the removals, prune helper functions from `src/lib.rs` that no test references (expected: `create_test_game_with_script` and `create_test_game_with_script_and_stage`). Keep `load_test_script`, `request_decisions_for_all`, `deterministic_rng`, and the preamble-loading helpers that the surviving tests use. Verify `cargo clippy` is clean (dead code would fail it).

## Test strategy

- `decision_parser.rs` unknown-`target_type` rejection test -> `scripting-and-protocols` scenario "Removed `\"ball\"` target_type rejected".
- `scripted_decision_maker.rs` complete context schema test -> `scripting-and-protocols` "Per-Decision `context` JSON Schema and Semantics" exact-fields scenario.
- Kept `ynwa-script-tests` tests trace to the `scripting-and-protocols` requirements they already cover: dispatch tests to `make_decision()` routing, `stdlib_functions.rs` to "Standard Library Test Coverage", and the five symmetry tests to the `Team::A`/`Team::B` symmetry scenarios (directional position offsets, `kick_to_region`, corner side, `chase_ball`/`pass_to` lead targeting).

## Risks / Trade-offs

- [Removing the `"ball"`-rejection/context tests loses coverage] -> Backfill the equivalent `decision_parser.rs` (unknown `target_type` rejection) and `scripted_decision_maker.rs` (complete context schema) unit tests (Decision 4).
- [Pruning helpers may remove something still referenced] -> Run `cargo test -p ynwa-script-tests` and `cargo clippy --workspace` after the edit; any unused helper is caught as a dead-code warning.
- [Spec drift while narrowing] -> This change updates `scripting-and-protocols` and `integration-testing` in lockstep with the code, so the spec and the crate agree on the narrowed role.
