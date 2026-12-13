# Design

## Context

`DecisionTarget` currently has three variants (`Point(Point3D)`, `GridCell(GridCell)`, `Region(Region)`). Neither FootballScript nor `stdlib.lua` ever produces `DecisionTarget::GridCell` (single-cell FootballScript `region M20` lowers to `DecisionTarget::Region(Region::new(M20, M20))`), and `movement.rs` already resolves `DecisionTarget::GridCell(cell)` by constructing `Region::new(*cell, *cell)`. See `proposal.md` for motivation.

## Goals / Non-Goals

**Goals:**
- Remove `DecisionTarget::GridCell` and Lua `target_type = "cell"` cleanly across `ynwa-core`, `ynwa-decisions`, `ynwa-player`, and `ynwa-integration-testing`.
- Keep `GridCell` as the grid coordinate type for `Region` and `tactical.toml`.

**Non-Goals:**
- Changing FootballScript `region M20` syntax or lowering (it already lowers to `Region(M20, M20)`).

## Decisions

### 1. Remove `DecisionTarget::GridCell` directly (no compatibility shim)
- **Decision:** Delete `DecisionTarget::GridCell` from `ynwa-core::game::DecisionTarget`, remove `"cell"` handling in `decision_parser.rs`, remove `DecisionTarget::GridCell` arms from `movement.rs`, `decision/mod.rs`, `decision/util.rs`, `ynwa-player/src/ui.rs`, and `ynwa-integration-testing` (`dto.rs` / `compare.rs`).
- **Rationale:** Matches project rule #11 (no backward compatibility required). Removing the unused variant simplifies every `DecisionTarget` match across the workspace.

### 2. `PlaceholderDecisionMaker` targets single-cell `Region`
- **Decision:** Update `PlaceholderDecisionMaker::make_decision` in `ynwa-core/src/systems/decision/decision_system.rs` to return `Decision::Run(DecisionTarget::Region(Region::new(cell, cell)))`.
- **Rationale:** Preserves identical runtime movement behavior with zero `DecisionTarget::GridCell` dependency.

## Risks / Trade-offs

- **Risk:** Numerous unit tests in `ynwa-core` and `ynwa-football` construct `DecisionTarget::GridCell` as a convenient dummy target.
  - **Mitigation:** Replace those test fixtures with `DecisionTarget::Region(Region::new(cell, cell))` (or a small test helper) without weakening any assertion.

## Test Strategy

| Test | Location | Traces to |
|---|---|---|
| `decision_parser` rejects `{action="run", target_type="cell", target="A1"}` as an unknown `target_type` | `ynwa-core` / `ynwa-decisions` parser tests | `scripting-and-protocols` / *Removed `"ball"` target_type rejected* |
| `PlaceholderDecisionMaker` returns `Decision::Run(DecisionTarget::Region(_))` with identical top-left and bottom-right cells | `ynwa-core/src/tests/decision_system_tests.rs` | `core-simulation` / *Rate-limited script error isolation and default stub* |
| `ActionSystem` / `movement` tests cover `DecisionTarget::Point` and `DecisionTarget::Region` (including 1×1 single-cell `Region`) | `ynwa-core/src/tests/movement_tests.rs`, `action_tests.rs` | `core-simulation` / *Run velocity resolution for static targets* |
| `ynwa-integration-testing` DTO/compare tests reject `{ kind = "cell", ... }` and cover `point` and `region` matchers | `ynwa-integration-testing/src/tests/dto_tests.rs`, `compare_tests.rs` | `integration-testing` / *Per-`type` optional and required fields in `[[expect.journal]]`* |
| Full workspace verification (`cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`) | Workspace CI | All modified scenarios |

