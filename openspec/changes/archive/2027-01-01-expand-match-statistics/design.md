# Design

## Context

`ynwa-football/src/statistics.rs` currently folds journal events into `MatchStats { team_a: TeamStats, team_b: TeamStats }` with 8 counters per team, materialized into `GameState::team_stats` by `ynwa-utils/src/simulator/runner.rs` before `finish_journal()`. `GameState::player_stats` (parallel `Vec<StatSet>` of length `players.len()`) already exists in `ynwa-core` and is already serialized in `RecordFooter`, but remains empty.

Per `openspec/specs/architecture/spec.md`, `ynwa-core` owns sport-agnostic simulation mechanics and typed `uom` kinematic state, while `ynwa-football` owns football-specific statistics derivation and string-keyed `StatSet` materialization.

## Goals / Non-Goals

**Goals:**
- Add sport-agnostic `PlayerTelemetry { play_distance: Length }` to `PlayerState` and a dedicated `MotionTelemetrySystem` in `ynwa-core` (wired after `PhysicsSystem` in live and replay worlds) that never touches `StatSet`.
- Expand `TeamStats` in `ynwa-football` with `play_time`, `corners`, `throw_ins`, `goal_kicks`, `recoveries`, `turnovers`, `saves`, and per-match percentage helpers (`possession_pct`, `play_time_pct`, `pass_accuracy_pct`, `tackle_success_pct`, `dribble_success_pct`, `shot_conversion_pct`).
- Add `PlayerStats` derived from the journal for all `players.len()` indices (`touches`, `possession_time`, `goals`, `assists`, `shots`, `passes`, `accurate_passes`, `passes_received`, `tackles`, `successful_tackles`, `dribbles`, `successful_dribbles`, `recoveries`, `turnovers`, `saves`, plus per-player percentages), and translate `PlayerState::telemetry.play_distance` into `player_stats["distance_covered"]` in `apply_match_stats_to_state`.
- Fix pass-reason matching for custom `because` reasons (`"<reason> | pass_to_#N"`) and exclude passer self-pickups from accurate passes.

**Non-Goals:**
- Derived tactical/involvement anomaly indices (deferred to a separate task).
- Adding football-specific keys or statistics logic to `ynwa-core`.
- Adding frontend UI stat visualizations in `ynwa-app`.
- Changing tournament aggregation scripts (covered by the follow-up `tournament-statistics-reports` change).

## Decisions

### 1. Clean Separation: Core Motion Telemetry vs Football Statistics
- **Decision**:
  - In `ynwa-core/src/game.rs`: add `#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)] pub struct PlayerTelemetry { pub play_distance: Length }` and field `pub telemetry: PlayerTelemetry` on `PlayerState`.
  - In `ynwa-core/src/systems/motion_telemetry.rs`: add `MotionTelemetrySystem { last_update: f32 }` with `new()` and `from_timestamp(last_update: f32)`. On each step: compute `dt = timestamp - self.last_update`, update `self.last_update = timestamp`, return immediately if `dt <= 0.0` or `!matches!(game.state.stage, GameStage::Play)`, and add `Length::new::<meter>((vx * dt).hypot(vz * dt))` to `player_state.telemetry.play_distance`.
  - In `ynwa-football`: register `MotionTelemetrySystem::new()` after `PhysicsSystem` in `FootballWorldBuilder` and `MotionTelemetrySystem::from_timestamp(last_update)` after `PhysicsSystem` in `create_football_replay_world_from_state`. In `apply_match_stats_to_state`, read `state.player_states[i].telemetry.play_distance.get::<meter>()` and write `"distance_covered"` into `state.player_stats[i]`.
- **Rationale**:
  - Keeps `PhysicsSystem` purely focused on integrating motion without coupling it to `GameStage`.
  - Keeps `ynwa-core` 100% sport-agnostic and free of `StatSet` keys, while remaining extensible for future sport-agnostic motion telemetry (sprint distance, time in motion, etc.).
  - Storing `telemetry` inside `PlayerState` (part of `GameState`) solves `World`'s opaque `Vec<Box<dyn System>>` ownership and makes snapshot serialization (`Game::apply_state`) and mid-match replay resumption (`create_football_replay_world_from_state`) work seamlessly without extra state plumbing.
  - Integrating via `velocity * dt` mirrors `PhysicsSystem` and avoids false distance spikes on position teleports or needing a `prev_positions` cache.
- **Alternatives rejected**:
  - Putting a `DistanceTrackerSystem` inside `ynwa-football` writing directly to `player_stats` (leaks generic kinematic telemetry into football layer and duplicates work for future sports).
  - Storing distances privately inside the `System` struct (unreadable through `World::systems: Vec<Box<dyn System>>` and lost on mid-match snapshots).
  - Logging per-tick positions into `JournalEvent` (bloats `.jsonl` recordings).

### 2. Roster Metadata Passed to `compute_match_stats`
- **Decision**: Update `compute_match_stats(journal: &[JournalEntry], players: &[PlayerDef], now: f32) -> MatchStats`.
- **Rationale**: Per code style rule 11 (no backward compatibility shims needed) and rule 1 (plain structs/functions), passing `&[PlayerDef]` directly gives `StatsAccumulator` exact `players.len()` and lets it identify goalkeepers (`number == 1`) and map `player_index` to `Team` without fragile hardcoded counts.

### 3. Pass Attribution and Custom `because` Reasons
- **Decision**: Match pass decisions when `reason` starts with `"pass_to_"` or contains `" | pass_to_"`. Track `pending_pass: Option<PendingPass { passer_index: usize, team: Team }>` rather than a per-team count.
- **Rationale**: `compose_reason` in `stdlib.lua` formats custom reasons as `"<custom> | pass_to_#N"`. Tracking the specific `passer_index` enables crediting `accurate_passes` to the passer, `passes_received` to the receiver (`receiver != passer`), `turnovers` to the passer on interception or out-of-bounds, and `last_passer_to_player` for `assists`.

### 4. Saves, Goals, Assists, Recoveries, and Turnovers State Machine
- **Decision**: Maintain compact, explicit transient state in `StatsAccumulator`:
  - `open_play: Option<f32>` — opened on `StageChange(Play)`, closed on `StageChange(Setup(_)|Restart(_))` and at `now`.
  - `pending_restart_team: Option<Team>` — set on `RestartSet { restart_team, .. }`; paired with the subsequent `StageChange(Setup(reason))` to increment `corners`, `throw_ins`, or `goal_kicks` for that team (ignoring `"kick off"`).
  - `active_possession: Option<(usize, Team, f32)>` — tracks physical ball carrier and start timestamp; closed on `PossessionChange` to another player / `None`, `KickOutcome` by the carrier, or `StageChange(Setup(_))` and at `now`.
  - `pending_shot: Option<PendingShot { team: Team }>` — set when a player receives `Decision::Shoot` (kept active across `KickOutcome` and an intermediate `PossessionChange { possessed_by: None }`); cleared on `StageChange(Setup(_))`, `Goal`, or `PossessionChange(Some(_))`. If the next `PossessionChange` goes to an opponent player with `number == 1`, credit `saves += 1` to both that goalkeeper and their team.
  - `last_touch_player: Option<usize>`, `last_touch_team: Option<Team>`, and `last_assist_candidate: [Option<(usize, usize)>; 2]` (cleared on any `PossessionChange(Some(_))` or when `Setup` starts): on `External("football_event", Goal(conceding_team))`, `scoring_team = conceding_team.opposite()`. If `last_touch_team == Some(scoring_team)`, credit `goals += 1` to `last_touch_player` and `assists += 1` to `passer` if `last_assist_candidate[scoring_team]` matches `(passer, scorer)` with `passer != scorer`. For an own goal (`last_touch_team != Some(scoring_team)`), credit no `goals` to any player and credit `assists += 1` to `passer` only if `last_assist_candidate[scoring_team]` holds a preceding pass by the scoring team (cleared once a defender takes possession).
  - `skip_recovery_for` and implicit-recovery rollback (for an unjournaled initial `Setup("kick off")`) so a `PossessionChange` emitted immediately after a `PossessionContest` win or a `Setup -> Restart` kickoff handoff does not count as a `recovery`.
  - `turnovers`: credited to the player (and their team) when (a) they lose a `PossessionContest` as `previous_owner`, (b) their `pending_pass` is intercepted by an opponent, or (c) an out-of-bounds `Touchline`/`GoalLine` event awards a restart to the opponent while `last_touch` belonged to that player.

### 5. Per-Match Percentages in `RecordFooter`
- **Decision**: Provide pure helper `pct(numerator: f64, denominator: f64) -> f64` returning `0.0` when `denominator <= 0.0`, else `100.0 * numerator / denominator`. Write absolute counts, `distance_covered` (from `state.player_states[i].telemetry.play_distance`), and `*_pct` keys in `apply_match_stats_to_state(&mut state, &stats, now)` using `state.team_stats[team].get("score")` for team `shot_conversion_pct` and `player.goals` for player `shot_conversion_pct`.

## Risks / Trade-offs

- **Risk: `PossessionContest` + `PossessionChange` ordering in `ynwa-core`**. `core-simulation` specifies `PossessionContest` is emitted immediately before `PossessionChange` in the same tick; `StatsAccumulator` consumes that paired `PossessionChange` so a won tackle is never double-counted as a `recovery`.
- **Risk: `PlayerState` serialization tests in `ynwa-core` / `ynwa-football`**. Adding `telemetry` to `PlayerState` updates `GameState` snapshots; existing unit tests using `PlayerState::default()` stay green automatically, and `assert_states_equal` in `ynwa-football/src/test_utils.rs` should also assert `player_states[i].telemetry.play_distance` parity in replay tests.
- **Risk: `goals` attribution on deflected/own goals**. Without an explicit scorer field on `FootballEvent::Goal`, attribution relies on the last kicking/possessing player in the journal; own goals credit no `goals` to any player and credit an assist only when the scoring team provided the preceding pass.

## Test strategy

Unit and integration tests span `ynwa-core/src/systems/motion_telemetry_tests.rs`, `ynwa-football/src/tests/statistics_tests.rs`, `ynwa-football/src/tests/replay_tests.rs`, and `ynwa-utils/src/simulator/runner_tests.rs`, targeting maximum branch, boundary, and error-path coverage for all new code:

- **Core motion telemetry (`ynwa-core`)** (traces to *MotionTelemetrySystem accumulates planar play_distance during Play only*, *MotionTelemetrySystem never writes to player_stats*, *Resumed MotionTelemetrySystem matches continuous telemetry accumulation*):
  - Parameterized test stepping across `Setup`, `Play` (diagonal XZ + non-zero Y velocity confirming planar `hypot(vx, vz)`), `Restart`, and `dt <= 0.0`; asserts `telemetry.play_distance` equals exact `Play` planar distance and `player_stats`/`team_stats` remain untouched.
  - Transition boundary test `Setup(t=1.0) -> Play(t=1.5)` verifying `last_update` advances during non-`Play` stages so the first `Play` tick integrates only `0.5` s rather than the entire `Setup` duration.
  - Edge cases: zero-velocity player in `Play` (`0.0`), multiple players moving at distinct speeds simultaneously (no cross-contamination), empty `player_states` (0 players, no panic), and `GameState` serde round-trip preserving `telemetry.play_distance` in SI meters.
  - Snapshot resumption test comparing a continuous run against splitting at `t_mid`, restoring `GameState` via `apply_state`, and stepping with `MotionTelemetrySystem::from_timestamp(t_mid)`.
- **Play time, stoppages, and `now` cutoff** (traces to *Play time sums Play stage intervals* & *Set-piece stoppage counts*):
  - Parameterized across both teams (`Team::A`, `Team::B`) and all setup reasons (`"corner"`, `"throw in"`, `"goal kick"`, `"kick off"`, unknown reason), plus `RestartSet { restart_team: None, .. }`.
  - Duplicate `StageChange(Play)` (idempotent — does not reset `open_play`), `StageChange(Setup)` when `open_play` is `None`, and mid-interval `now` truncation.
  - Parameterized `timestamp > now` cutoff verifying entries strictly after `now` are ignored across all new counters (`play_time`, stoppages, `touches`, `goals`, `assists`, `saves`, `recoveries`, `turnovers`).
  - Empty journal (`compute_match_stats(&[], &players, 0.0)`): all counters and percentages equal `0`, with `players.len()` entries present.
- **Pass reason matching & passing network** (traces to *Passes count pass_to decisions*, *Accurate pass is received by the same team*, *Player passes, accurate passes, and passes received*):
  - Parameterized over `"pass_to_#9"`, `"cross | pass_to_#9"`, `"pass_ahead_to_#9"`, `"kick_to_area(34.0,78.0)"`, and `reason = None`.
  - Intermediate `PossessionChange { possessed_by: None }` while `pending_pass` is active (must NOT prematurely clear `pending_pass`), consecutive `pass_to_` decisions without intervening `PossessionChange`, teammate reception (`passes_received += 1`, no `recovery`), self-pickup by passer (`accurate_passes == 0`), opponent interception (`turnovers += 1`, interceptor `recoveries += 1`), and out-of-bounds `Setup`.
  - Out-of-bounds `player_index` in journal handled safely without panic.
- **Player touches & physical possession time** (traces to *Player touches and physical possession time*):
  - Direct player-to-player `PossessionChange(i -> j)` (closes `i`, increments `j` touches and opens `j`), repeated `PossessionChange(i -> i)` (idempotent — no double-counted touch or time), `PossessionChange(None)` (closes interval without incrementing touches), `KickOutcome` by carrier vs `KickOutcome` by a non-carrier (does not close carrier's interval), `Setup` close, and `now` truncation.
- **Goals & assists** (traces to *Player goals and assists*):
  - Parameterized for both scoring sides (`Goal(Team::A)` credits Team B, `Goal(Team::B)` credits Team A).
  - Direct solo goal (via `KickOutcome` and via carry/dribble with no `KickOutcome`), `A -> B -> Goal` (assist to `B`), two-pass chain `A -> B -> C -> Goal` (assist only to `B`, not `A`), pass-back `A -> B -> A -> Goal` (assist to `B`, never self-assist), own-rebound shot (assist `0`), pass interrupted by opponent touch before teammate scores (assist `0`), own goal by defender (all player `goals == 0`, assist only when the scoring team provided the preceding pass), and non-goal / unknown / malformed `External` events (safely ignored).
- **Group tackles, dribbles, recoveries, turnovers, saves** (traces to *Player tackles, dribbles, recoveries, turnovers, and saves*, *Team recoveries and turnovers*, *Goalkeeper saves*):
  - Multi-candidate `PossessionContest` with `previous_owner = Some(carrier)`: both `winner != carrier` (all defending candidates get `tackles`, only winner gets `successful_tackles`, carrier gets `dribbles` + `turnovers`, paired `PossessionChange` does not increment `recoveries`) and `winner == carrier` (carrier gets `dribbles` + `successful_dribbles` with `turnovers == 0`, defending candidates get `tackles` with `successful_tackles == 0`).
  - `PossessionContest` with `previous_owner = None` (contested loose ball): `tackles == 0`, `dribbles == 0`, `turnovers == 0`, winner gets `recoveries += 1`.
  - `Setup -> Restart` taker handoff `PossessionChange`: does NOT count as a `recovery`.
  - Out-of-bounds `Touchline` / `GoalLine` turnovers parameterized over opponent restart (`turnovers += 1`) vs same-team restart (`turnovers == 0`).
  - Goalkeeper `saves` parameterized for Team A GK and Team B GK: opponent `Shoot` -> opponent GK (`number == 1`) pickup (`saves += 1`); opponent `Shoot` -> outfield pickup (`number != 1`) -> pass to GK (`saves == 0`); own-team `Shoot` -> own GK pickup (`saves == 0`); opponent `Shoot` -> `Setup` -> GK pickup (`saves == 0`).
- **Percentages, telemetry materialization & zero denominators** (traces to *Per-match percentage metrics* & *Footer carries final match statistics*):
  - Parameterized over boundary ratios (`0%`, `50%`, `100%`, `0/0 -> 0.0`, `now == 0.0 -> 0.0`, both teams `possession_time == 0.0 -> 0.0`) across all 6 team percentages and 4 player percentages.
  - Verifies `apply_match_stats_to_state` translates `PlayerState::telemetry.play_distance` into `player_stats[i]["distance_covered"]` for all `0..players.len()` (both teams) while preserving `score`.
- **Football live vs replay parity** (traces to *Replay matches live distance_covered from initial state and mid-match snapshots*): replay integration test in `ynwa-football/src/tests/replay_tests.rs` asserting live vs full-replay vs mid-match-resumed-replay `telemetry.play_distance` and materialized `distance_covered` equality.
- **Simulator footer end-to-end** (traces to *Footer carries final match statistics*): `ynwa-utils/src/simulator/runner_tests.rs` verifying `RecordFooter` contains all new `team_stats` and `player_stats` keys (absolute, `distance_covered`, and `*_pct`) for all 22 players.
