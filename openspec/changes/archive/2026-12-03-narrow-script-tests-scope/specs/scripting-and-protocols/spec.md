# Spec Delta

## MODIFIED Requirements

### Requirement: Script Testing Infrastructure (`ynwa-script-tests`)

`ynwa-script-tests` SHALL provide deterministic mini-game harnesses (forcing immediate decisions without waiting for `PlayerReactionSystem` timers) that execute the real `core.lua` and `stdlib.lua` against the Lua engine and assert the exact `Decision` and `reason` they produce, including `make_decision()` dispatch routing, the per-function standard-library coverage required of `stdlib.lua`, and the `Team::A`/`Team::B` symmetry of stdlib actions and helpers. It MUST NOT re-test decision JSON parsing or Rust-side team coordinate orientation (covered by `ynwa-core` unit tests and `ynwa-integration-testing` scenarios), and MUST NOT contain a `scenarios/` directory of team sets.

#### Scenario: Timer-bypassed decision assertions
- **WHEN** `ynwa-script-tests` integration tests run
- **THEN** they evaluate the real `core.lua` and `stdlib.lua` deterministically in a single `DecisionSystem` step without reaction-timer delays, and assert exact `Decision`/`reason` outputs, per-function standard-library coverage, and `Team::A`/`Team::B` symmetry of stdlib actions and helpers
