# Proposal

## Why

Before tuning tactical balance across the template formations (`4-4-2`, `3-5-2`, `4-3-3`), the existing per-team match statistics (8 counters plus `score`) lack visibility into stoppages, play time, turnovers/recoveries, goalkeeper saves, and individual player involvement. Collecting sport-agnostic player motion telemetry in `ynwa-core` and materializing expanded `team_stats` and `player_stats` (storing both absolute counts and per-match percentages in `RecordFooter`) in `ynwa-football` lets batch analysis detect under-involved ("invisible") and over-involved players early, while keeping absolute values intact for exact tournament-wide aggregation.

## What Changes

- Add sport-agnostic player motion telemetry in `ynwa-core`:
  - Add `PlayerTelemetry { play_distance: Length }` to `PlayerState` (serialized in SI meters as part of `GameState`, never writing to `StatSet`).
  - Add `MotionTelemetrySystem` (`new()` and `from_timestamp(last_update)`) in `ynwa-core::systems` to accumulate planar `play_distance` during `GameStage::Play` after `PhysicsSystem` without enlarging the journal or coupling `ynwa-core` to sport statistics keys.
- Wire `MotionTelemetrySystem` after `PhysicsSystem` in both `FootballWorldBuilder` (live) and `create_football_replay_world_from_state` (replay) in `ynwa-football`.
- Expand `ynwa-football` match statistics derivation (`compute_match_stats` and `apply_match_stats_to_state`) to cover:
  - Additional per-team metrics: `play_time`, `corners`, `throw_ins`, `goal_kicks`, `recoveries`, `turnovers`, `saves`.
  - Per-player metrics written into `GameState::player_stats` (indexed 1:1 with `GameConfig::players`): `touches`, `possession_time`, `goals`, `assists`, `shots`, `passes`, `accurate_passes`, `passes_received`, `tackles`, `successful_tackles`, `dribbles`, `successful_dribbles`, `recoveries`, `turnovers`, `saves`, plus `distance_covered` translated from `PlayerState::telemetry.play_distance`.
  - Derived per-match percentage fields stored alongside absolute counters in `RecordFooter` (`possession_pct`, `play_time_pct`, `pass_accuracy_pct`, `tackle_success_pct`, `dribble_success_pct`, `shot_conversion_pct` for teams; `pass_accuracy_pct`, `tackle_success_pct`, `dribble_success_pct`, `shot_conversion_pct` for players).
- Fix pass-reason matching so passes carrying custom script `because "..."` reasons (`"<custom> | pass_to_#N"`) are counted and self-pickups by the passer are excluded from `accurate_passes` / `passes_received`.
- Update `ynwa-utils` (`ynwa-simulator`) to pass the match `GameConfig::players` and `elapsed_time` into statistics materialization before journal finalization so both `team_stats` and `player_stats` are persisted in `RecordFooter`.

## Capabilities

### New Capabilities

_(None — all requirements belong to the existing `core-simulation` and `match-statistics` capabilities.)_

### Modified Capabilities

- `core-simulation`:
  - **Modifies** `Configurable World Step Execution and Live Simulation Ordering` to place `MotionTelemetrySystem` after `PhysicsSystem` in the live match pipeline.
  - **Adds** `Player Motion Telemetry System` defining `PlayerState::telemetry` (`PlayerTelemetry { play_distance: Length }`) and `MotionTelemetrySystem` accumulating planar displacement during `GameStage::Play` without touching `StatSet`.
- `match-statistics`:
  - **Modifies** `Match Statistics Derivation` to compute expanded per-team metrics (`play_time`, `corners`, `throw_ins`, `goal_kicks`, `recoveries`, `turnovers`, `saves`), count passes with custom `because` reasons while excluding self-pickups, and derive per-match percentage metrics alongside absolute counters.
  - **Adds** `Player Match Statistics Derivation` covering `touches`, `possession_time`, `goals`, `assists`, `shots`, `passes`, `accurate_passes`, `passes_received`, `tackles`, `successful_tackles`, `dribbles`, `successful_dribbles`, `recoveries`, `turnovers`, `saves`, and per-player percentages.
  - **Modifies** `Match Statistics Footer Persistence` so `apply_match_stats_to_state` translates `PlayerState::telemetry.play_distance` into `player_stats["distance_covered"]` alongside all journal-derived team/player absolute counters and percentage keys while preserving `score`.

### Spec Scenarios Added or Modified

- `core-simulation`:
  - **Modified**: `Pre-step elapsed_time visibility and pipeline composability` (covers the 7-system live pipeline ending with `MotionTelemetrySystem`).
  - **Added**:
    - `MotionTelemetrySystem accumulates planar play_distance during Play only`
    - `MotionTelemetrySystem never writes to player_stats`
    - `Resumed MotionTelemetrySystem matches continuous telemetry accumulation`
- `match-statistics`:
  - **Modified**: `Passes count pass_to decisions` (covers custom `because` prefix `"<reason> | pass_to_#N"`), `Accurate pass is received by the same team` (excludes self-pickup by passer), `Footer carries final match statistics` (covers expanded `team_stats`, `player_stats`, `distance_covered` translated from `PlayerState::telemetry.play_distance`, and percentage keys).
  - **Added**:
    - `Play time sums Play stage intervals and excludes Setup and Restart`
    - `Set-piece stoppage counts attribute corners, throw-ins, and goal kicks to restarting team`
    - `Team recoveries and turnovers count loose-ball pickups, interceptions, and possession losses`
    - `Goalkeeper saves count goalkeeper pickups following opponent shots`
    - `Per-match percentage metrics use approved formulas and yield zero on zero denominator`
    - `Player touches and physical possession time track individual ball involvement`
    - `Player goals and assists attribute scoring and the preceding accurate pass`
    - `Player passes, accurate passes, and passes received track individual passing network`
    - `Player tackles, dribbles, recoveries, turnovers, and saves track individual actions`
    - `Replay matches live distance_covered from initial state and mid-match snapshots`

## Impact

- Affected crates:
  - `ynwa-core` (`src/game.rs`, `src/systems/mod.rs`, new `src/systems/motion_telemetry.rs`, unit tests).
  - `ynwa-football` (`src/statistics.rs`, `src/lib.rs`, `src/replay.rs`, unit/integration/replay tests).
  - `ynwa-utils` (`src/simulator/runner.rs`, `runner_tests.rs`).
- `ynwa-core` remains strictly sport-agnostic: `MotionTelemetrySystem` writes only to typed `PlayerState::telemetry` (`uom::si::f32::Length`) and never touches football statistics keys.
- `RecordFooter` JSON schema remains structurally unchanged (`team_stats` and `player_stats` `StatSet` maps gain new numeric keys); `PlayerState` gains `telemetry` serialized in SI meters.
