# Proposal

## Why

Three public `stdlib.lua` actions (`stop`, `run_to_defence_position`, `run_to_opponent_penalty_area`) still have no direct test in `ynwa-script-tests`, and `run_to_attack_position`'s direct tests assert its `Decision` and `reason` but never the exact `Run(Point)` target. There is no rule requiring standard-library functions to stay covered. (`chase_ball` has since gained direct tests and is no longer part of this change.)

## What Changes

- Add direct `ynwa-script-tests` tests for `stop(reason)`, `run_to_defence_position()`, and `run_to_opponent_penalty_area()`, asserting the exact `Decision`, target, and `reason` each produces, and extend the `run_to_attack_position()` tests to also assert the exact `Run(Point)` target.
- Add a `scripting-and-protocols` requirement that every public `stdlib.lua` function MUST have a co-located test in `ynwa-script-tests`, added and maintained together with any change to that function.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `scripting-and-protocols`: add a standard-library test-coverage requirement.

## Impact

- `ynwa-script-tests/tests/stdlib_functions.rs`: new direct tests only; no production code changes.
- `openspec/specs/scripting-and-protocols/spec.md` (via delta): new coverage requirement.
