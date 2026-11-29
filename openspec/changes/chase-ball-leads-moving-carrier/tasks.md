# Tasks

## 1. Reproduce the lag with a failing test

- [ ] 1.1 Red: add a `ynwa-script-tests` test (and any needed helper) that runs `chase_ball` while the ball is possessed by a moving opponent, and asserts the returned `Run(Point)` target lies ahead of `ball_position()` along the owner's velocity (not equal to the snapshot). Verify `cargo test -p ynwa-script-tests --test stdlib_functions` fails only on this new test.

## 2. Lead the moving ball carrier

- [ ] 2.1 Green: add an internal `ball_owner_velocity()` helper in `ynwa-scripts/preambles/stdlib.lua` and update `chase_ball` to lead with the owner's velocity (`t_est = min(distance/AVG_PLAYER_SPEED, MAX_LEAD_TIME)`, no friction term) when the ball is possessed and the owner is moving; keep the free-ball and stationary fallbacks. Verify `cargo test -p ynwa-script-tests --test stdlib_functions` passes, including the existing `chase_ball` lead tests.

## 3. Verification

- [ ] 3.1 Run `cargo test --workspace`, `cargo clippy --workspace --all-targets`, and `cargo fmt --check` and confirm all pass with no warnings.

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- This change modifies the same `Engine Preamble Layer Boundaries` requirement as the in-flight `recalibrate-speed-and-shot-power` change; apply/archive this one only after that change has been synced/archived, and re-sync this delta against the updated main spec to avoid reverting that change's `pass_to`/`kick_to_position` edits.
