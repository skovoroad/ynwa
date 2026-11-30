# Design

## Context

After `scripted-setup-decisions`, `DecisionSystem` invokes `DecisionMaker` during `GameStage::Setup(_)` whenever `needs_decision == true`. Any non-positioning `Decision` variant (currently `Decision::Kick`, and potentially future action variants) cannot advance `Setup` readiness and would stall `Setup` indefinitely. See `proposal.md` for motivation.

## Goals / Non-Goals

**Goals:**
- Enforce an explicit allowlist of positioning decisions (`Decision::Run(_) | Decision::Stop`) during `GameStage::Setup(_)`.
- Prevent any disallowed decision during `Setup(_)` from stalling convergence, while surfacing the mistake via `player_state.last_error`.

**Non-Goals:**
- Changing decision validation in `GameStage::Play` or future `GameStage::Restart(_)`.
- Changing `on_error` behavior for runtime script `Err(...)` (kept out of scope unless requested).

## Decisions

### 1. Enforce a `Setup(_)` allowlist (`Decision::Run(_) | Decision::Stop`) in `DecisionSystem::update`

In the `Ok((decision, reason))` arm of `DecisionSystem::update`:
- If `is_setup && !matches!(decision, Decision::Run(_) | Decision::Stop)`:
  - Set `player_state.last_error = Some(...)` with a descriptive message.
  - Assign `player_state.current_decision = Some(Decision::Stop)`, `decision_reason = None`, `decision_processed = false`, `needs_decision = false`, `last_decision_time = timestamp`.
  - Emit `JournalEvent::DecisionAssigned { decision: Decision::Stop, reason: None, .. }`.

Rationale: using an allowlist (`Run(_) | Stop`) rather than a denylist (`Kick`) automatically rejects any future non-positioning `Decision` variant in `Setup(_)` without needing to remember to update a blocklist, while keeping `Decision::Stop` legal for players intentionally holding position.

Alternative considered: allow only `Decision::Run(_)` in `Setup(_)`. Rejected — `Decision::Stop` is a valid positioning choice (holding current position, used by scripts and test preambles) and immediately satisfies `Setup` readiness.

## Risks / Trade-offs

- [None beyond normal error visibility] Because `last_error` is populated, `ynwa-integration-testing` fail-fast checks catch accidental non-positioning calls in test scenarios while live matches degrade safely to `Stop` without hanging.

## Migration Plan

None.

## Test strategy

| Test (in `ynwa-core` `decision_system` tests) | Boundary / edge case | Traces to |
|---|---|---|
| Disallowed decision (`Decision::Kick`) during `Setup(_)` is rejected with `Stop` fallback | `DecisionMaker` returns `Kick` in `GameStage::Setup("throw in")` → `last_error.is_some()`, `current_decision == Some(Decision::Stop)`, `decision_processed == false`, `needs_decision == false`, `JournalEvent::DecisionAssigned { decision: Stop, reason: None }` emitted | `Non-positioning decision rejected during Setup with Stop fallback` |
| Allowed decisions (`Decision::Run(_)` and `Decision::Stop`) during `Setup(_)` succeed without error | `DecisionMaker` returns `Run` or `Stop` in `GameStage::Setup(_)` → stored normally with `last_error == None` | `Decision System Arrival Check and Setup Guard` |
| `Decision::Kick` during `Play` remains unaffected | `DecisionMaker` returns `Kick` in `GameStage::Play` → stored normally as `Some(Decision::Kick { .. })` with `last_error == None` | `Decision System Arrival Check and Setup Guard` |
