# Design

## Context

`ynwa-football/src/statistics.rs` derives shots from `JournalEvent::DecisionAssigned` entries that match `Decision::Kick { .. }` and carry a reason starting with `"kick_to_goal"`. After `simplify-stdlib-actions`, `shoot_to_goal` returns `Decision::Shoot` (reason `"shoot_to_goal"` or `"<custom> | shoot_to_goal"`), so no shot is counted and `ynwa-player` renders `Shots: 0 : 0`. See proposal.md - Why.

## Goals / Non-Goals

**Goals:**
- Count every `Decision::Shoot` as exactly one shot for the deciding player's team.
- Leave the existing `Decision::Kick` + `"kick_to_goal"` counting intact.

**Non-Goals:**
- No changes to how `Decision::Shoot` is produced, parsed, or rendered in the journal/UI.
- No changes to pass, possession, tackle, or dribble counting.

## Decisions

### 1. Count shots by `Decision::Shoot` variant, not by reason
- **Decision:** In `StatsAccumulator::observe`, add a `JournalEvent::DecisionAssigned` arm for `decision: Decision::Shoot` that increments `shots` for `team`, leaving the existing `Decision::Kick` arm unchanged.
- **Rationale:** `Decision::Shoot` is by construction an unambiguous shot attempt — it has no target or speed to interpret — so the reason string (which may be composed with a custom prefix) is irrelevant and fragile as a discriminator.
- **Alternatives considered:** Require the reason to start with `"shoot_to_goal"` and count only then. Rejected: the composed reason may be `"clear | shoot_to_goal"`, so prefix matching would still be needed and would add no information over the enum variant.

### 2. Retain the existing `kick_to_goal` Kick path
- **Decision:** Keep the `KICK_TO_GOAL_REASON` branch that counts `Decision::Kick` entries with a `"kick_to_goal"`-prefixed reason.
- **Rationale:** A hand-written (non-stdlib) script may still return a goal-directed `Decision::Kick`; counting it remains a valid shot and keeps this change scoped strictly to the reported bug rather than also removing adjacent behavior.

## Risks / Trade-offs

- **Risk:** A single `DecisionAssigned` could, in principle, match both shot arms and double-count. → **Mitigation:** `Decision::Kick` and `Decision::Shoot` are distinct enum variants, so each event matches at most one arm.
- **Risk:** `Decision::Shoot` becomes countable in stages where it is not an actual shot. → **Mitigation:** `DecisionSystem` rejects `Decision::Shoot` during `Setup` (Stop fallback), so only `Play`/`Restart` assign it; in both cases it is a genuine shot attempt.

## Test Strategy

| Test | Location | Traces to |
|---|---|---|
| `Decision::Shoot` with and without a custom reason increments the team's `shots` exactly once and never the opponent's | `ynwa-football/src/tests/statistics_tests.rs` | `match-statistics` / *Shots count shoot decisions* |
| `Decision::Kick` with a `"kick_to_goal(...)"` reason still increments `shots` | existing `shots_count_kick_to_goal_decisions` | `match-statistics` / *Shots count kick_to_goal decisions* |
| `Decision::Kick` with a `"pass_to_9"` reason still increments passes, not shots | existing `passes_count_pass_to_decisions` | `match-statistics` / *Passes count pass_to decisions* |
