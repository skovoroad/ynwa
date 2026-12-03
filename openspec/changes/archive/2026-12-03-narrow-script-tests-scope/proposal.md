# Proposal

## Why

`ynwa-script-tests` has drifted from its original purpose. It now mixes its unique value — executing the real `core.lua` and `stdlib.lua` against the real Lua engine with exact `Decision`/`reason` assertions — with coverage already owned by `ynwa-core` unit tests and `ynwa-integration-testing` scenarios, plus a dead `scenarios/` directory. Narrowing it to its unique niche removes redundant maintenance while preserving the only layer that verifies the authored Lua preambles end-to-end.

## What Changes

- Narrow `ynwa-script-tests` to **Lua preamble contract tests**: execute the real `core.lua` and `stdlib.lua`, assert exact `Decision` and `reason`, keep the per-function standard-library coverage required by `scripting-and-protocols`, keep the `Team::A`/`Team::B` symmetry tests for stdlib actions and helpers, and verify `make_decision()` dispatch routing.
- Remove coverage from `ynwa-script-tests` that duplicates other layers:
  - JSON -> `Decision` parsing tests (stop/cell/region/point/kick) — already owned by `ynwa-core` `decision_parser` unit tests and `decision_targets_*` scenarios. (`target_type = "ball"` was already removed from the parser; the remaining test asserting `"ball"` is rejected moves to `ynwa-core`.)
  - Rust-side team coordinate orientation tests in `team_orientation.rs` — already owned by `ynwa-core` `scripted_decision_maker` orientation tests and `decision_symmetry_*` scenarios. The five stdlib-level symmetry tests in the same file are kept.
  - Context-structure assertions — already owned by the `scripting-and-protocols` context-schema requirement and `scripted_decision_maker` context tests.
- Delete the dead `ynwa-script-tests/scenarios/` directory (no test references it).
- Officially assign the "visual review in `ynwa-player`" role to `ynwa-integration-testing/scenarios/<name>/teams/`, which already use the standard on-disk team layout.
- Renaming `ynwa-script-tests` was considered and is **out of scope**: this change keeps the existing crate and folder layout unchanged.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `scripting-and-protocols`: narrow the `Script Testing Infrastructure (ynwa-script-tests)` requirement to Lua preamble contract testing; drop the visual scenario-set responsibility and the JSON-parsing/Rust-side-orientation re-testing responsibilities while keeping the `Team::A`/`Team::B` stdlib-symmetry responsibility.
- `integration-testing`: designate `ynwa-integration-testing/scenarios/<name>/teams/` as the canonical on-disk team sets for visual review in `ynwa-player`.

## Impact

- `ynwa-script-tests`: removes redundant/duplicate tests and the `scenarios/` directory; keeps the Lua preamble contract tests, the per-function standard-library coverage, and the stdlib symmetry tests. No crate or dependency-graph changes.
- `ynwa-integration-testing`: gains explicit ownership of the visual-review scenario sets (the data already exists).
- No changes to `ynwa-core`, `ynwa-football`, `ynwa-decisions`, `ynwa-player`, or the workspace dependency graph.
- Specs updated: `scripting-and-protocols`, `integration-testing`.
