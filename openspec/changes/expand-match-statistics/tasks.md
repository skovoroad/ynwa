# Tasks

## 1. Sport-Agnostic Player Motion Telemetry in `ynwa-core`

- [ ] 1.1 Red: write failing parameterized unit tests in `ynwa-core/src/systems/motion_telemetry_tests.rs` covering `MotionTelemetrySystem` accumulating planar `PlayerState::telemetry.play_distance` strictly in `GameStage::Play` (diagonal XZ + non-zero Y velocity, `Setup`, `Restart`, `dt <= 0.0`), `Setup -> Play` `last_update` advancement (no stale `Setup` duration leaked into first `Play` tick), zero velocity, multi-player independence, empty roster, `GameState` serde round-trip in SI meters, untouched `player_stats`/`team_stats`, and `from_timestamp` mid-match snapshot resumption parity.
- [ ] 1.2 Green: add `PlayerTelemetry { pub play_distance: Length }` to `PlayerState` in `ynwa-core/src/game.rs`, implement `MotionTelemetrySystem` in `ynwa-core/src/systems/motion_telemetry.rs`, and export it from `ynwa-core/src/systems/mod.rs` so 1.1 passes.

## 2. Play Time, Set-Piece Stoppages, and Pass Attribution

- [ ] 2.1 Red: write failing parameterized unit tests in `ynwa-football/src/tests/statistics_tests.rs` covering `play_time` (across `Play`/`Setup`/`Restart`, duplicate `Play`, `Setup` when closed, mid-interval `now`, and empty journal), set-piece stoppages for both teams (`corner`, `throw in`, `goal kick`, ignoring `kick off`, unknown reason, `restart_team = None`), pass reason matching (`"pass_to_#9"`, `"cross | pass_to_#9"`, `"pass_ahead_to_#9"`, `"kick_to_..."`, `None`), intermediate `PossessionChange(None)` preserving `pending_pass`, consecutive `pass_to_` decisions, passer self-pickup exclusion, out-of-bounds `player_index` safety, and `timestamp > now` cutoff across all new counters.
- [ ] 2.2 Green: update `TeamStats`, `MatchStats`, and `StatsAccumulator` in `ynwa-football/src/statistics.rs` (accepting `&[PlayerDef]` in `compute_match_stats`) to compute `play_time`, `corners`, `throw_ins`, `goal_kicks`, custom-reason pass matching, and self-pickup exclusion so 2.1 passes.

## 3. Per-Player Involvement, Passing Network, Goals, and Assists

- [ ] 3.1 Red: write failing parameterized unit tests in `ynwa-football/src/tests/statistics_tests.rs` covering `PlayerStats` for `touches` and physical `possession_time` (direct `i -> j` handoff, idempotent `i -> i`, `PossessionChange(None)`, `KickOutcome` by carrier vs non-carrier, `Setup` close, `now` truncation), `shots`, `passes`, `accurate_passes`, `passes_received` (without incrementing `recoveries`), and `goals`/`assists` for both teams (solo kick goal, carry-in goal without `KickOutcome`, `A -> B -> Goal`, `A -> B -> C -> Goal` crediting only `B`, `A -> B -> A -> Goal` with no self-assist, interrupted possession, defender own goal, and non-goal/unknown/malformed `External` events).
- [ ] 3.2 Green: implement `PlayerStats` tracking for touches, physical possession intervals, passing network, goals, and assists in `ynwa-football/src/statistics.rs` so 3.1 passes.

## 4. Tackles, Dribbles, Recoveries, Turnovers, and Goalkeeper Saves

- [ ] 4.1 Red: write failing parameterized unit tests in `ynwa-football/src/tests/statistics_tests.rs` covering multi-candidate `PossessionContest` with `previous_owner = Some(_)` (both `winner != owner` and `winner == owner`, ensuring paired `PossessionChange` never double-counts `recoveries`), contested loose ball (`previous_owner = None` -> `recoveries += 1`, no tackles/dribbles/turnovers), `Setup -> Restart` handoff exclusion from `recoveries`, out-of-bounds `turnovers` (opponent restart vs same-team restart), and goalkeeper `saves` for both teams (opponent `Shoot` -> GK pickup, outfield interception -> pass to GK, own-team `Shoot` -> own GK pickup, and post-`Setup` GK pickup).
- [ ] 4.2 Green: implement team and player `tackles`, `dribbles`, `recoveries`, `turnovers`, and `saves` derivation in `ynwa-football/src/statistics.rs` so 4.1 passes.

## 5. Per-Match Percentages, Telemetry Translation, and Replay Parity

- [ ] 5.1 Red: write failing parameterized unit tests in `ynwa-football/src/tests/statistics_tests.rs` verifying all 6 team percentages and 4 player percentages across boundary ratios (`0%`, `50%`, `100%`, `0/0 -> 0.0`, `now == 0.0 -> 0.0`, both teams `possession_time == 0.0`) and verifying `apply_match_stats_to_state` translates `PlayerState::telemetry.play_distance` into `player_stats[i]["distance_covered"]` for all players of both teams while preserving `score`; add replay parity assertions in `ynwa-football/src/tests/replay_tests.rs` for full and mid-match resumed replays.
- [ ] 5.2 Green: implement percentage helpers and telemetry-to-`distance_covered` translation in `apply_match_stats_to_state` (`ynwa-football/src/statistics.rs`), and wire `MotionTelemetrySystem` after `PhysicsSystem` in `FootballWorldBuilder` (`ynwa-football/src/lib.rs`) and `create_football_replay_world_from_state` (`ynwa-football/src/replay.rs`) so 5.1 passes.

## 6. Simulator Finalization and Full Verification

- [ ] 6.1 Red: update `ynwa-utils/src/simulator/runner_tests.rs` with failing assertions checking that a finalized match recording's `RecordFooter` carries expanded `team_stats` (absolute + `*_pct`) and `player_stats` (absolute + `distance_covered` + `*_pct`) for all 22 players.
- [ ] 6.2 Green: update `finalize_recording` in `ynwa-utils/src/simulator/runner.rs` to pass `world.game().config().players` and `elapsed_time` into `compute_match_stats` / `apply_match_stats_to_state` so 6.1 passes.
- [ ] 6.3 Run full Rust verification (`cargo test`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`) and confirm zero warnings and all tests green.
