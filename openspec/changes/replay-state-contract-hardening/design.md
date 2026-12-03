# Design

## Context

The replay world is built in exactly one place — `ynwa-football/src/replay.rs::create_football_replay_world_from_state` — and runs three systems in order: `ReplaySetupBallPlacer`, `ReplayDriver`, `PhysicsSystem`. `World.systems` is private and `System` is an un-named trait object (`Box<dyn System>`), so nothing can currently inspect which systems a world contains. The step-by-step equivalence assertion is duplicated in `ynwa-football/src/test_utils.rs::assert_equivalent` and `ynwa-integration-testing/tests/replay.rs::assert_equivalent`, and they already diverge from the `recording-and-replay` spec (which claims `player_stats`, `decision`, and `decision_reason` match at every step even though no test checks them). This change runs after `owner-tackle-contest`, so `ball_state.possession_cooldown_until` already exists and is already excluded from replay equivalence.

See `proposal.md` for motivation.

## Goals / Non-Goals

**Goals:**
- Make the exclusion invariant explicit and auditable.
- Give the replay world an introspectable system list and pin it with a canary test.
- Collapse the two tolerance-based equivalence assertions into one shared helper and make the spec match it.

**Non-Goals:**
- Not changing which physical fields are compared beyond dropping the already-excluded `possession_cooldown_until` and the never-enforced `decision`/`decision_reason`/`player_stats`.
- Not restructuring `create_football_replay_world` to return a typed world instead of `World`.
- Not adding `decision`/`decision_reason` to the equivalence check (their live vs replay lifecycle timing is not guaranteed identical; they stay excluded).

## Decisions

### 1. Document the exclusion invariant at the field and at the helper

Add a doc comment on `BallState::possession_cooldown_until` in `ynwa-core/src/game.rs`: it is internal, consumed only by `BallPossessionSystem` (which the replay world omits), and MUST NOT be read by `PhysicsSystem`, `ReplaySetupBallPlacer`, or `ReplayDriver`. The general rule lives in the new `replay_equivalence` module doc comment: a `GameState` field may be excluded from step-by-step equivalence only when no replay-world system reads it.

Rationale: the code comment guards the concrete field; the module doc states the reusable criterion. This is cheaper than a runtime guard and survives code review.

Alternative considered: enforce the invariant mechanically (e.g., deny-listing field reads per system). Rejected — the systems read struct fields directly, so there is no single interception point, and adding one would be over-engineering (YAGNI).

### 2. Pin composition via `System::name()` + `World::system_names()`

Add `fn name(&self) -> &'static str` to the `System` trait with a default `{ std::any::type_name::<Self>() }`, and `World::system_names(&self) -> Vec<&'static str>` returning the names in execution order. Add a test in `ynwa-football/src/tests/replay_tests.rs` asserting the replay world's `system_names()` equals `[type_name::<ReplaySetupBallPlacer>(), type_name::<ReplayDriver>(), type_name::<PhysicsSystem>()]`.

Rationale: a defaulted trait method means none of the eight existing `impl System` blocks change. Using `type_name` keeps the pinned list self-maintaining under renames and self-documenting (no hand-written string literals). The test is still a manual canary: adding a fourth system fails it, and the spec (`Replay World System Composition`) records that an intentional change must update it.

Alternative considered: return a typed `ReplayWorld` struct with named system fields so composition is enforced by construction. Rejected — it would change the public return type consumed by `ynwa-player` and several tests, and duplicate `World::step`; heavier than the risk it removes.

Alternative considered: only a spec note with no test. Rejected — the user asked for the test; the note alone would not fail loudly.

### 3. One shared equivalence helper in `ynwa-core`

Add `ynwa-core/src/replay_equivalence.rs` exporting `pub fn assert_observably_equivalent(expected: &GameState, actual: &GameState)` plus private `close`/`close_point`/`close_velocity` helpers and a private `TOLERANCE = 1e-4`. The function compares exactly: `elapsed_time`, `stage`, `restart_position`, `restart_team`, `team_stats`, `player_states[i].{position, velocity}`, and `ball_state.{position, velocity, possessed_by, last_possessing_team}`. Export it from `ynwa-core/src/lib.rs`. `ynwa-football/src/test_utils.rs::assert_equivalent` and `ynwa-integration-testing/tests/replay.rs::assert_equivalent` become thin delegations (or are replaced at call sites by the core function).

Rationale: `GameState` comparison is sport-agnostic and `ynwa-core` is the only crate both consumers already depend on. The two current copies are near-identical tolerance checks; keeping one removes the drift that already let the spec and tests disagree.

The `ynwa-core/src/tests/replay_tests.rs::assert_same_physical_state` helper stays as-is: it asserts exact equality between two replays (determinism), not tolerance-based live-vs-replay equivalence, so it is a different contract.

## Risks / Trade-offs

- [The canary test must be updated on intentional composition changes] → The spec states this as a SHALL; the failing test is the reminder.
- [A future change reads an excluded field in a replay system and no test catches it] → The doc comments make the invariant visible at the exact read site; the composition test catches the common "added a system" case.
- [The shared helper is `pub` and compiled into non-test builds] → It is small and doc-marked as a replay-contract assertion; no feature-flag plumbing is worth the complexity.
- [The spec now lists `decision`/`decision_reason`/`player_stats` as excluded, narrowing the stated contract] → This matches what is actually enforced; broadening enforcement to `decision` is a separate, riskier change and is explicitly out of scope.

## Migration Plan

None. No data or public API is affected beyond the new `System::name`/`World::system_names` additions and the new helper module.

## Test strategy

| Test | Boundary / edge case | Traces to |
|---|---|---|
| `ynwa-football` — replay world `system_names()` equals `[ReplaySetupBallPlacer, ReplayDriver, PhysicsSystem]` | composition pinned, in order | `Replay World System Composition` |
| `ynwa-football` lockstep + `ynwa-integration-testing` replay tests keep passing after delegating to the shared helper | the consolidated observable-field list reproduces live-vs-replay equivalence | `Replay Pipeline and Observable State Equivalence Contract` |
| `ynwa-core` replay determinism tests still pass (exact `assert_same_physical_state`) | the separate exact-equality contract is untouched | `Replay Pipeline and Observable State Equivalence Contract` |
| `ynwa-core` `system.rs` / `world.rs` — `name()` default returns `type_name::<Self>()` and `system_names()` reports insertion order | introspection API behaves for any system set | `Replay World System Composition` |
