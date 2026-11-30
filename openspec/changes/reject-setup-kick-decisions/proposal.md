# Proposal

## Why

Once `DecisionSystem` invokes Lua scripts during `GameStage::Setup(_)` (`scripted-setup-decisions`), a user script can return a non-positioning action (currently `Decision::Kick`, or any future non-positioning `Decision` variant) inside a set-piece handler. Because `FootballGameManager` only marks a player ready upon reaching `Decision::Stop`, such a decision stalls `Setup` indefinitely. Enforcing an explicit allowlist of positioning decisions (`Decision::Run(_)` and `Decision::Stop`) during `Setup(_)` — falling back to `Decision::Stop` with `last_error` for anything else — prevents `Setup` from hanging and stays safe as new `Decision` variants are added.

## What Changes

- Update `DecisionSystem::update` (`ynwa-core/src/systems/decision/decision_system.rs`) to enforce a `Setup(_)` decision allowlist: only `Decision::Run(_)` and `Decision::Stop` are accepted during `GameStage::Setup(_)`. Any other `Decision` variant (currently `Decision::Kick`) records a descriptive `last_error`, assigns `Decision::Stop` (`decision_processed = false`, `needs_decision = false`, `last_decision_time = timestamp`), and emits `JournalEvent::DecisionAssigned { decision: Stop, reason: None }`.
- Update `core-simulation` (`Decision System Arrival Check and Setup Guard` — adds `Non-positioning decision rejected during Setup with Stop fallback` scenario).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `core-simulation`:
  - `Decision System Arrival Check and Setup Guard`: restricts `Setup(_)` script decisions to the allowlist `Decision::Run(_) | Decision::Stop`, rejecting any other variant (such as `Decision::Kick`) with `last_error` and a `Decision::Stop` fallback (adds `Non-positioning decision rejected during Setup with Stop fallback` scenario).

## Impact

- `ynwa-core/src/systems/decision/decision_system.rs` and its unit tests.
- No `ynwa-football`, `ynwa-scripts`, or team config changes.
- Depends on `scripted-setup-decisions`.
