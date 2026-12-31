# Design

## Context

See `proposal.md` for motivation. After Change 3 (`task-based-team-editor`), the entire loading and compilation pipeline in `ynwa-integration-testing` (`ScenarioLoader` + `FsCompiledTeamRepository` + `FsTeamStorage::new_partial` + `TaskTemplateStorage`) already expects `players/<NN>/tasks.toml` with all 7 handler sections and validates it via `loader_tests.rs` against `tests/fixtures/{valid,failing}`.

An audit of `ynwa-integration-testing/scenarios/` established the exact migration baseline:
- 106 scenario directories, 384 player directories, 2,688 `*.fs` files.
- Every player directory already has all 7 handler `*.fs` files (0 omitted, 0 empty), valid zero-padded squad numbers in `01..=11` matching `tactical.toml`, and skill rates in `10..=100` (8 scenarios have non-step-10 rates, which `TeamLoadMode::PartialFixture` intentionally permits).
- Across all 2,688 files there are 48 unique handler bodies (104 files multiline) and zero occurrences of `\r`, `\`, `"""`, or `'''`.
- `tests/scenarios.rs::run_all_scenarios` and `tests/replay.rs::recorded_scenario_replays_equivalently` are the only two `#[ignore = "pending migrate-integration-scenarios"]` tests in the workspace.

## Goals / Non-Goals

**Goals:**
- Losslessly convert every `ynwa-integration-testing/scenarios/<name>/teams/<team>/players/<NN>/*.fs` set into `tasks.toml` conforming strictly to `ynwa-repository`'s `TasksTomlDto` schema.
- Re-enable both ignored integration tests so all 106 scenarios and the lockstep replay test execute on every `cargo test` run.
- Bring `openspec/specs/integration-testing/spec.md` and `ynwa-integration-testing/src/lib.rs` doc comments into alignment with the task-based layout.

**Non-Goals:**
- Converting scenario handlers into template references (`kind = "template"`): scenarios test core kinematics, rules, and stdlib independently of the template library.
- Changing `ynwa-repository`, `ynwa-tasks`, `ynwa-fs-compiler`, `ynwa-player`, or `ynwa-app` production code or serialization formats.
- Changing scenario expectations, initial states, player attributes, or simulation determinism.

## Decisions

### 1. Represent all migrated scenario handlers as `kind = "code"`
Each of the 7 handler sections in a scenario player's `tasks.toml` uses:
- `kind = "code"`
- `code = '''...'''`

*Rationale:* Scenarios verify deterministic engine, rule, and stdlib contracts and must not silently change if template definitions evolve in `templates/`. Because `FsCompiledTeamRepository` lazily loads templates only when `Task::Templated` entries are present, all-inline scenarios also avoid coupling to `templates/` contents during test runs.
*Alternative considered:* Mapping recurring handler bodies onto `templates/*.toml`. Rejected because it introduces unnecessary coupling between engine regression tests and the user-facing template library.

### 2. Preserve standard `TasksTomlDto` schema with TOML literal strings (`'''...'''`)
Generated `tasks.toml` files emit the 7 sections in canonical `HandlerKind::ALL` order (`i_have_ball`, `ball_is_free`, `team_has_ball`, `opponent_has_ball`, `team_has_set_piece`, `opponent_has_set_piece`, `i_have_set_piece`), using TOML 1.0 literal strings:
- Single-line handler body: `code = '''<body without trailing newline>'''`
- Multi-line handler body:
  ```toml
  code = '''
  <lines>
  '''
  ```
*(In TOML 1.0, a newline immediately following the opening `'''` is trimmed, and the body preserves exact source semantics without escaping double quotes in `because "..."` clauses.)*

*Rationale:* Matches the existing `tests/fixtures/{valid,failing}/.../tasks.toml` and `teams/derby/.../tasks.toml` conventions while deserializing cleanly through the unchanged production `TasksTomlDto` (`toml::from_str`). Zero `*.fs` files contain `'''`, so the conversion is guaranteed unambiguous and lossless.
*Alternative considered:* Serializing via `toml::to_string(&TasksTomlDto)` with escaped `\"` and `\n`. Rejected for human readability in git diffs and manual scenario inspection; both forms parse into identical `Task::InlineCode` values in `TasksTomlDto`.

### 3. Remove obsolete `ynwa-player` direct-load requirement from `integration-testing` spec
Instead of adding partial-fixture loading support to `ynwa-player`, remove Requirement `Scenario Team Sets as Canonical Visual Review Data` from `integration-testing`.

*Rationale:* `ynwa-player` enforces strict 11-player rosters via `FsTeamStorage::new` and is planned for simplification toward replay-only playback (or retirement). Visual inspection of integration scenarios already works via `./tools/replay.sh ~/.ynwa/scenarios/<name>.jsonl` (covered by Requirement `Deterministic Execution, Script Error Fail-Fast, Tolerances, and Artifacts`).

### 4. Architecture and boundary check
No crate dependencies, public traits, DTOs, or module boundaries change. All edits remain strictly inside `ynwa-integration-testing` (scenario fixtures, integration test files, crate doc comment) and `openspec/specs/integration-testing/spec.md`.

## Test strategy

All behavior in this change is verified through the existing `ynwa-integration-testing` unit and integration harnesses, tracing directly to `integration-testing` spec requirements:

| Test / Verification | Scope & Boundary Covered | Traces to Spec Requirement / Scenario |
| --- | --- | --- |
| `ynwa-integration-testing/tests/scenarios.rs::run_all_scenarios` (un-ignored) | End-to-end loading, FootballScript compilation via `ynwa-tasks` (`compile_partial_team`), deterministic execution, and journal/final-state verification of all 106 migrated scenarios | `Scenario Directory Layout and {team, number} Player Resolution` -> `Team loading and tactical number uniqueness validation`; `Deterministic Execution, Script Error Fail-Fast, Tolerances, and Artifacts` |
| `ynwa-integration-testing/tests/replay.rs::recorded_scenario_replays_equivalently` (un-ignored) | Lockstep step-by-step equivalence between live scenario run of `stdlib_kick_to_goal` (loaded from `tasks.toml`) and disk `.jsonl` replay | `Deterministic Execution, Script Error Fail-Fast, Tolerances, and Artifacts` -> `Stop satisfaction, comparison tolerances, accumulated diffs, and replay artifact` |
| Existing `loader::tests::{missing_tasks_toml_fails_the_load, missing_handler_section_fails_the_load, football_script_compile_error_fails_the_load, custom_templates_path_is_used_for_templated_tasks, loads_scenario_directory_into_world}` | Negative boundaries for partial-fixture `tasks.toml` loading (missing file, any of 7 omitted sections, compile error, custom/absent templates path) | `Scenario Directory Layout and {team, number} Player Resolution` -> `Team loading and tactical number uniqueness validation` |
| Filesystem cleanliness check (`find ynwa-integration-testing/scenarios -name '*.fs'` returns 0; `tasks.toml` count == 384) | Ensures no legacy `*.fs` files remain anywhere in the repository | `Scenario Directory Layout and {team, number} Player Resolution` |
| Workspace regression check (`cargo test`, `cargo clippy --workspace --all-targets`, `cargo fmt --check`) | Ensures zero warnings, zero ignored scenario tests, and no workspace regressions (frontend unchanged; no `ynwa-app` files touched) | Project verification discipline |

## Risks / Trade-offs

- **Formatting subtle newline differences in multiline `code` values** -> Mitigation: FootballScript lexer ignores leading/trailing whitespace and newlines, and running all 106 scenarios plus the lockstep replay test immediately verifies identical compiled Lua behavior across every single scenario.
- **Large git diff (384 created + 2,688 deleted files)** -> Mitigation: Perform the conversion with a deterministic one-off script (not committed to the repo) that validates every generated file via TOML parsing and asserts exact handler counts before deleting `*.fs` files.

## Migration Plan

1. Remove `#[ignore = "pending migrate-integration-scenarios"]` from `tests/scenarios.rs` and `tests/replay.rs` and run `cargo test -p ynwa-integration-testing` to confirm red failures (missing `tasks.toml` across all 106 scenarios).
2. Convert all 384 scenario player directories under `ynwa-integration-testing/scenarios/` from 7 `*.fs` files to `tasks.toml` (`kind = "code"`) and remove the 2,688 `*.fs` files.
3. Update the crate-level doc comment in `ynwa-integration-testing/src/lib.rs` to describe the task-based `tasks.toml` layout.
4. Run full verification (`cargo test`, `cargo clippy --workspace --all-targets`, `cargo fmt --check`) and confirm 0 remaining `*.fs` files and 0 ignored scenario tests.

