# Proposal

## Why

Replay determinism today rests on two unenforced assumptions: (1) a `GameState` field may be excluded from step-by-step replay equivalence only because no system in the replay world reads it, and (2) the replay world contains exactly the systems that reproduce physics from journaled events. Neither assumption is pinned. The equivalence assertion is also duplicated across `ynwa-football/src/test_utils.rs` and `ynwa-integration-testing/tests/replay.rs`, and the `recording-and-replay` spec's "observable fields" list already disagrees with what the tests actually compare (`player_stats`, `decision`, `decision_reason` are claimed but never step-checked). A future change that adds a replay system or reads an excluded field would silently break lockstep replay with no test failing.

## What Changes

- **Document the exclusion invariant**: a `GameState` field may be excluded from replay equivalence only when no system in the replay world consumes it. Applied concretely to `ball_state.possession_cooldown_until` (introduced by `owner-tackle-contest`), which `BallPossessionSystem` alone reads and the replay world omits.
- **Pin the replay-world composition**: add `System::name()` (defaulting to `std::any::type_name::<Self>()`) and `World::system_names()`, then add a test asserting the football replay world's systems are exactly `[ReplaySetupBallPlacer, ReplayDriver, PhysicsSystem]` in execution order. The test is a canary: any intentional change to the composition must update it.
- **Consolidate the equivalence helper**: extract one `assert_observably_equivalent(expected, actual)` into `ynwa-core`, reused by the football lockstep tests and the integration replay test, and align the spec's observable-field list to what it actually compares.
- **Align the spec with enforced reality**: remove `player_stats` from the step-by-step match list (they are footer-only) and move `decision`/`decision_reason` into the excluded internal-coordination set alongside `is_ready`, `last_error`, `last_decision_time`, and `possession_cooldown_until`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `recording-and-replay`:
  - `Replay Pipeline and Observable State Equivalence Contract`: state the exclusion invariant, require a single shared equivalence helper, and correct the observable vs excluded field lists.
  - New requirement `Replay World System Composition`: the replay world SHALL run exactly `ReplaySetupBallPlacer`, `ReplayDriver`, and `PhysicsSystem`, and a test SHALL pin this composition.

## Impact

- `ynwa-core`: `system.rs` (`System::name`), `world.rs` (`World::system_names`), new `replay_equivalence.rs` (shared assertion helper), `game.rs` (doc comment on `possession_cooldown_until`), `lib.rs` (export the new module).
- `ynwa-football`: `replay.rs` (composition is the pin target), `test_utils.rs` (delegate `assert_equivalent` to the core helper), a new composition test in `tests/replay_tests.rs`.
- `ynwa-integration-testing`: `tests/replay.rs` (delegate to the core helper).
- Builds on `owner-tackle-contest` and must be applied after it (the excluded `possession_cooldown_until` field must already exist).
