# Design

## Context

`ynwa-integration-testing` currently loads 108 scenario team directories (1–4 players per team) via `LuaFixtureTeamRepository`, which is the last remaining consumer of raw `preamble.lua` / `script.lua` files in the workspace. Production teams in `teams/` are already authored in FootballScript and loaded via `FsTeamStorage` + `FsCompiledTeamRepository` (strictly 11 players × 7 handler `.fs` files). See `proposal.md` for motivation.

## Goals / Non-Goals

**Goals:**
- Route every integration scenario through `ynwa-fs-compiler` so all match paths in the workspace execute compiled FootballScript.
- Keep production team loading (`FsTeamStorage::new`, `FsCompiledTeamRepository::new`, `assemble_team`) strictly 11×7 with zero chance of accidentally accepting incomplete teams.
- Provide an explicit, type-safe partial-fixture mode for test scenarios (`1..=11` players, omitted `<HandlerKind>.fs` defaulting to `decision: stop`, optional empty `preamble.fs`).
- Remove `LuaFixtureTeamRepository` cleanly once all scenarios are migrated.

**Non-Goals:**
- Changing `stdlib.toml` or `stdlib.lua` (handled in `simplify-stdlib-actions`).
- Removing `DecisionTarget::GridCell` from `ynwa-core` / `ynwa-decisions` (handled in `remove-decision-target-grid-cell`).

## Decisions

### 1. Explicit `TeamLoadMode` enum instead of a boolean flag
- **Decision:** Introduce `enum TeamLoadMode { Strict, PartialFixture }` inside `ynwa-repository`. `FsTeamStorage::new(base)` and `FsCompiledTeamRepository::new(storage, config)` always construct `TeamLoadMode::Strict`. A separate, explicitly named constructor `FsTeamStorage::new_partial(base)` (and `FsCompiledTeamRepository::new_partial(storage, config)` or deriving mode from `storage`) enables `PartialFixture` mode.
- **Rationale:** Matches project code style rule #9 (types over flags; invalid production states unrepresentable). Production callers calling `::new(...)` never even see a boolean parameter and always enforce 11 players + all 7 `.fs` handlers.
- **Partial-fixture defaults:**
  - Roster size: `1..=11` distinct players (empty roster or duplicate/out-of-range numbers still fail).
  - Missing `<HandlerKind>.fs`: defaults to `"decision: stop\n"`.
  - Missing `preamble.fs`: defaults to `""` (empty preamble) so minimal scenarios without shared blocks don't need empty `preamble.fs` files.

### 2. `assemble_partial_team` in `ynwa-fs-compiler`
- **Decision:** Extract shared assembly logic inside `ynwa-fs-compiler/src/team.rs` and expose `assemble_partial_team(&TeamSource, &AnalysisConfig)` alongside `assemble_team(&TeamSource, &AnalysisConfig)`.
- **Rationale:** `assemble_team` keeps its exact 11-player (`1..=11`) validation contract; `assemble_partial_team` accepts `1..=11` distinct players with numbers in `1..=11` while executing identical preamble/handler parsing, semantic checking, warning collection, and Lua codegen.

### 3. Migrating the 108 scenarios
- **86 straightforward scenarios:** Mechanical conversion of `preamble.lua` -> `preamble.fs` (only if non-empty) and non-stop handlers in `script.lua` -> individual `<HandlerKind>.fs` files (omitting `stop` handlers so `PartialFixture` defaults them to `decision: stop`).
- **10 raw-Lua gameplay scenarios** (`ball_control_lost_empty_sector_*`, `kick_off_kick_*`, `kick_off_after_goal_kick_*`, `lead_pass_moving_teammate_*`, `throw_in_kick_*`): Rewrite `{action = "kick", target = {x, z}, speed = ...}` into FootballScript `decision: kick_to region ...` or `decision: kick_to position_ahead(...)` and update expected numeric values in `scenario.toml` / `final_state.toml` if kick speed changes from custom `12.0` to `PASS_SPEED = 17.0`.
- **8 `decision_targets_{stop,run_region,run_point,kick_point}_team_{a,b}` and 2 `decision_symmetry_team_{a,b}`:** Rewrite to FootballScript (`stop`, `run_to region A1:B2`, `run_to position_ahead(...)`, `kick_to region ...`), dropping player `02`'s raw `GridCell` handler from `decision_symmetry_team_{a,b}`.
- **2 `decision_targets_run_cell_team_{a,b}`:** Delete these 2 scenarios (FootballScript never emits `target_type = "cell"`; `DecisionTarget::GridCell` remains unit-tested until `remove-decision-target-grid-cell`).

### 4. Removing `LuaFixtureTeamRepository`
- **Decision:** Delete `ynwa-repository/src/lua_fixture_team_repository.rs`, remove its re-export in `ynwa-repository/src/lib.rs`, and port `ynwa-repository/src/player_tests.rs` to test `FsTeamStorage` / `FsCompiledTeamRepository` (strict and partial-fixture modes).
- **Rationale:** Zero remaining callers in the workspace; eliminates duplicate TOML/team-loading maintenance.

## Risks / Trade-offs

- **Risk:** Updating 10 raw-Lua gameplay scenarios from custom kick speeds (e.g., `12.0` m/s) to `PASS_SPEED` (`17.0` m/s) may shift exact ball arrival timestamps/positions in `scenario.toml` or `final_state.toml`.
  - **Mitigation:** Verify each of the 10 scenarios individually with `YNWA_SCENARIO=<name> cargo test -p ynwa-integration-testing` and confirm the scenario still tests its exact original `description.md` invariant.
- **Risk:** `ynwa-player` visual review of scenario `teams/` directories (required by `integration-testing` spec).
  - **Mitigation:** Ensure `ynwa-player` / `ynwa-simulator` can load scenario `teams/` when pointed at them (or document if `ynwa-player` uses strict vs partial mode).

## Test Strategy

| Test | Location | Traces to |
|---|---|---|
| `assemble_partial_team` succeeds for 1, 2, 4, and 11 players; rejects 0 players, duplicate numbers, and numbers outside `1..=11`; `assemble_team` still rejects < 11 players | `ynwa-fs-compiler/src/team_tests.rs` | `football-script` / *Assembling a partial test roster compiles 1..=11 players with full validation* |
| `FsTeamStorage::new` (strict) rejects < 11 players and missing `.fs` handlers; `FsTeamStorage::new_partial` loads `1..=11` players, defaults omitted `.fs` handlers to `decision: stop`, defaults missing `preamble.fs` to empty, and still rejects invalid `static.toml` / `tactical.toml` / duplicate numbers | `ynwa-repository/src/fs_team_storage_tests.rs`, `ynwa-repository/src/fs_compiled_team_repository_tests.rs` | `scripting-and-protocols` / *TeamRepository Contract and Filesystem Team Layout* |
| `ynwa-integration-testing` loader compiles FootballScript scenario teams in partial-fixture mode and fails fast on FootballScript syntax/semantic errors | `ynwa-integration-testing/src/tests/loader_tests.rs` | `integration-testing` / *Team loading and tactical number uniqueness validation* |
| All 106 migrated scenarios pass end-to-end (`cargo test -p ynwa-integration-testing`) | `ynwa-integration-testing/tests/scenarios.rs` | `integration-testing` / all scenario invariants |
| Full workspace verification (`cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`) | Workspace CI | All modified scenarios |

