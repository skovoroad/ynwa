# Proposal

## Why

Change 3 (`task-based-team-editor`) switched `FsTeamStorage` and `FsCompiledTeamRepository` from per-handler `*.fs` files to `players/<NN>/tasks.toml` and temporarily marked `ynwa-integration-testing`'s two scenario-tree integration tests (`run_all_scenarios` and `recorded_scenario_replays_equivalently`) with `#[ignore]`. Migrating all 106 integration scenarios to `tasks.toml`, re-enabling both tests, and bringing the `integration-testing` specification in sync with the task-based layout restores full end-to-end regression coverage of the simulation engine and standard library.

## What Changes

- Convert all 106 scenario trees under `ynwa-integration-testing/scenarios/` (384 player directories, 2,688 `*.fs` files) from 7 per-handler `*.fs` files per player to `players/<NN>/tasks.toml` using `kind = "code"` sections in canonical `HandlerKind::ALL` order, and delete the obsolete `*.fs` files.
- Remove `#[ignore = "pending migrate-integration-scenarios"]` from `ynwa-integration-testing/tests/scenarios.rs::run_all_scenarios` and `ynwa-integration-testing/tests/replay.rs::recorded_scenario_replays_equivalently`, and update crate-level documentation in `ynwa-integration-testing/src/lib.rs` to reference the task-based `tasks.toml` layout.
- Update the `integration-testing` specification to reflect the task-based `tasks.toml` scenario layout (mandatory 7 handler sections, shared `templates/` path with `ScenarioLoader::with_templates_path`) and **BREAKING** remove the obsolete requirement that partial-fixture scenario `teams/` trees load directly into `ynwa-player` via positional CLI arguments (visual inspection of scenarios uses recorded `.jsonl` replays via `./tools/replay.sh`, and `ynwa-player` is intentionally untouched).

### Added, Modified, and Removed Spec Scenarios

- `integration-testing`:
  - Modified requirement `Scenario Directory Layout and {team, number} Player Resolution`:
    - Modified scenario `Team loading and tactical number uniqueness validation` (switches from `*.fs` handler files with omitted-handler `decision: stop` defaulting to mandatory `players/<NN>/tasks.toml` with all 7 handler sections and optional shared `templates/` resolution via `ScenarioLoader::with_templates_path`).
  - Removed requirement `Scenario Team Sets as Canonical Visual Review Data`:
    - Removed scenario `Visual review of a scenario's team sets` (obsolete because `ynwa-player` enforces strict 11-player rosters and is being simplified toward replay-only use; visual review uses the `.jsonl` recording persisted under Requirement `Deterministic Execution, Script Error Fail-Fast, Tolerances, and Artifacts`).

## Capabilities

### New Capabilities
<!-- None -->

### Modified Capabilities
- `integration-testing`: Update scenario directory layout requirement from per-handler `*.fs` files with omitted-handler defaults to mandatory 7-section `players/<NN>/tasks.toml` with shared `templates/` directory, and remove the obsolete direct-load-into-`ynwa-player` visual review requirement.

## Impact

- **Scenario fixtures**: `ynwa-integration-testing/scenarios/` — 384 new `tasks.toml` files created, 2,688 `*.fs` files deleted; `initial_state.toml`, `scenario.toml`, `final_state.toml`, `static.toml`, `tactical.toml`, and `description.md` remain unchanged.
- **Integration tests and docs**: `ynwa-integration-testing/tests/scenarios.rs`, `ynwa-integration-testing/tests/replay.rs`, `ynwa-integration-testing/src/lib.rs`.
- **No production runtime, repository, compiler, UI, or `ynwa-player` changes**: `FsTeamStorage`, `FsCompiledTeamRepository`, `TasksTomlDto`, and `ScenarioLoader` already implement the task-based partial-fixture contract; crate boundaries in `openspec/specs/architecture/spec.md` are unaffected.

