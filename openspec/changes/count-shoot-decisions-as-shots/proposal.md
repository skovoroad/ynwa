# Proposal

## Why

The `simplify-stdlib-actions` change replaced the `kick_to_opponent_goal` action with `Decision::Shoot`, but the shots counter in `ynwa-football` still only counts `Decision::Kick` entries whose reason starts with `"kick_to_goal"`. As a result every shot produced by `shoot_to_goal` (and the `default_goalkeeper_with_ball` fallback) is invisible to match statistics, and the UI shows `Shots: 0 : 0` throughout a match.

## What Changes

- Count `Decision::Shoot` as a shot in `ynwa-football/src/statistics.rs` for the deciding player's team, regardless of the attached `reason`, because the `Shoot` decision is by itself an unambiguous shot attempt.
- Stop counting `Decision::Kick` with a `"kick_to_goal"`-prefixed reason as a shot. After `simplify-stdlib-actions` nothing emits that reason, and `Decision::Shoot` is the sole shot mechanism; hand-written scripts should return `Decision::Shoot` to shoot.
- Add a `match-statistics` spec scenario that defines shot counting for `Decision::Shoot`, and drop the obsolete `kick_to_goal` shot scenario from the *Match Statistics Derivation* requirement. Update `ynwa-football/src/tests/statistics_tests.rs` accordingly.

## Capabilities

### New Capabilities

<!-- none -->

### Modified Capabilities

- `match-statistics`: The *Match Statistics Derivation* requirement gains a scenario counting `Decision::Shoot` as a shot and drops the obsolete scenario counting `kick_to_goal`-reasoned `Kick` decisions as shots.

## Impact

- Affected crate: `ynwa-football` (`statistics.rs`, `tests/statistics_tests.rs`).
- Affected spec: `openspec/specs/match-statistics/spec.md`.
- Observers: `ynwa-player` renders `team_stats.shots` from `compute_match_stats`, so the UI shots counter becomes correct with no UI change.
