# Recording and Replay Specification

## Purpose

Provides deterministic match recording and physics-only replay for three use cases: (1) user playback of played matches in `ynwa-player`, (2) debugging match runs (including crashed or interrupted sessions via prefix-recoverable JSON Lines), and (3) automated integration-scenario verification with on-demand visual inspection of runs in `ynwa-player`.

Instead of per-frame state dumps, a `Record` stores `RecordHeader { config, initial_state, timestep }` plus a timestamped `JournalEntry` stream of non-recomputable events. `config` defines invariant world rules and entities (sufficient alone for a fresh kickoff), while `initial_state` overlays the exact starting `GameState` snapshot so recordings and test scenarios beginning from arbitrary mid-match states reconstruct accurately.

## Requirements

### Requirement: Event-Sourced Record Model and JournalSink Lifecycle

Match recording SHALL store `Record { header: RecordHeader { config, initial_state, timestep }, footer: RecordFooter { total_steps, elapsed_time, team_stats, player_stats }, journal: Vec<JournalEntry> }` instead of per-frame dumps. Pluggable `JournalSink` recording MUST default to zero overhead when disabled, receive final `&GameState` upon `Game::finish_journal()` to populate `RecordFooter` (`total_steps = final_state.step_count`, `elapsed_time`, `team_stats`, `player_stats`), and defer streaming I/O errors until journal finalization without aborting simulation steps.

#### Scenario: Zero-overhead default, pre-step header snapshot, and deferred I/O errors
- **WHEN** `RecordHeader::from_game(game, timestep)` is captured before the first `World::step` and `N` steps execute
- **THEN** unrecorded matches incur zero allocation overhead, the caller assembles a `Record` with `footer.total_steps == N` and final `elapsed_time`, `team_stats`, and `player_stats` on finalization, and streaming file recording flushes the header immediately and surfaces any write failure on `finish_journal()` rather than panicking mid-step

#### Scenario: Final match statistics captured in footer without journal event spam
- **WHEN** simulation systems mutate `game.state.team_stats` and `game.state.player_stats` across steps and `game.finish_journal()` is called
- **THEN** the finalized `Record.footer` and trailing `footer` line contain the exact final `step_count` (`total_steps`), `elapsed_time`, `team_stats`, and `player_stats` from `game.state` even for statistics that do not emit `JournalEvent::StatUpdate`

### Requirement: Complete 9-Variant JournalEvent Wire Contract

`JournalEvent` SHALL record decisions (Display Orientation), stochastic outcomes, possession contests, stage/restart changes, stat deltas, and opaque `External` sport markers across 9 variants: `DecisionAssigned`, `PossessionChange`, `PossessionContest`, `KickOutcome`, `StageChange`, `RestartSet`, `DecisionsReset`, `StatUpdate`, and `External`. Physics-only replay MUST ignore `PossessionContest` without altering kinematics or possession state.

#### Scenario: Separating player kick intent from post-RNG ball trajectory and opaque sport events
- **WHEN** a player kicks the ball or a sport-specific event occurs during a recorded run
- **THEN** `DecisionAssigned` records the player's Display-Orientation `Kick` decision and `reason` (for UI/telemetry) while `KickOutcome` separately records the post-RNG `ball_velocity` so replay reproduces exact ball flight without RNG, and `External` stores sport events for UI/test decoding without affecting replay kinematics

#### Scenario: Possession contest event is serialized and ignored by physics-only replay
- **WHEN** a `JournalEvent::PossessionContest` entry is written via `JsonRecordWriter`, read back via `JsonRecordReader`, and replayed
- **THEN** the entry round-trips identically with `previous_owner`, `candidates`, and `winner`
- **AND** replay does not modify `ball_state` or `player_states` in response to `PossessionContest` (ownership transitions remain driven exclusively by `PossessionChange`)

### Requirement: Player-referencing journal events are self-identifying

Every `JournalEvent` variant that references a player SHALL record that player's `team` and tactical `number` alongside the canonical `player_index`. `player_index` SHALL remain the key replay uses to target `player_states`, and the added fields SHALL NOT participate in replay equivalence guarantees.

#### Scenario: A decision names its player without the config
- **WHEN** a `DecisionAssigned` event is recorded for global player index `i`
- **THEN** the serialized event contains `player_index = i` together with `team` and `number` equal to `config.players[i].team` and `config.players[i].number`

#### Scenario: Possession change names the new possessor or the free ball
- **WHEN** a `PossessionChange` event is recorded
- **THEN** when `possessed_by` is `Some(i)` the event also carries the `team` and `number` of player `i`; when `possessed_by` is `None` the added `team` and `number` fields are `None`

#### Scenario: Kick outcome names the kicker
- **WHEN** a `KickOutcome` event is recorded for global player index `i`
- **THEN** the serialized event contains `player_index = i` together with `team` and `number` equal to `config.players[i].team` and `config.players[i].number`

#### Scenario: Possession contest names its participants, previous owner, and winner
- **WHEN** a `PossessionContest` event is recorded
- **THEN** `winner` and every entry in `candidates` (ordered by ascending `player_index`) carry `{ player_index, team, number }` matching `config.players[i]`
- **AND** `previous_owner` is `Some({ player_index, team, number })` for a tackle against a current owner or `None` for a contested free-ball duel

### Requirement: Deterministic Serialization, Codec Traits, and Crash-Resilient JSON Lines

`GameConfig`, `GameState`, and `RecordFooter` SHALL serialize unordered maps, sets, and `Field` zones in deterministic sorted key order. `ynwa-recording` SHALL provide `RecordWriter`, `RecordReader`, `JsonRecordWriter`, `JsonRecordReader`, `FileJournalRecorder`, and ready-made file/memory I/O helpers (`SharedBytes`, `json_journal_*`, `write_json_record`) that decouple `Record` from byte transport (supporting streaming files, in-memory buffers, and whole-`Record` dumps). `JsonRecordWriter` flushes newline-terminated JSON Lines (`header`, `event`..., `footer`); `JsonRecordReader` rejects missing/duplicate headers and ignores trailing lines without `'\n'`.

#### Scenario: Recovering valid prefix from crashed recording
- **WHEN** a `.jsonl` recording contains 1 `"header"` line (`config`, `initial_state`, `timestep`), `K` newline-terminated `"event"` lines, and a truncated final line without `'\n'` (no `"footer"`)
- **THEN** `ynwa_recording::JsonRecordReader::read()` returns `Ok(Record)` containing the deterministically serialized header, all `K` complete events, and `footer == RecordFooter::default()` (`total_steps == 0`, `elapsed_time == 0.0`, empty `team_stats` and `player_stats`)

#### Scenario: Deterministic footer serialization round-trip
- **WHEN** a completed `Record` with populated `team_stats` and `player_stats` is written via `ynwa_recording::JsonRecordWriter` and read back via `ynwa_recording::JsonRecordReader`
- **THEN** the final `"type": "footer"` line deterministically serializes `total_steps`, `elapsed_time`, `team_stats`, and `player_stats`, and `JsonRecordReader::read()` reconstructs all footer fields identically

### Requirement: Replay Pipeline and Observable State Equivalence Contract

Replay world construction SHALL initialize `Game` from `record.header.config`, overlay `record.header.initial_state`, and run physics-only re-simulation driven by due journal entries (`entry.timestamp <= current_timestamp`, plus `Setup` ball pinning) without Lua, decision systems, sport manager, or RNG. Stepping `total_steps` times at `timestep` on the same platform MUST reproduce all observable `GameState` fields within `1e-4`.

#### Scenario: Observable state equivalence vs excluded internal coordination flags
- **WHEN** a match recorded on a platform with `timestep` is replayed step-by-step with `timestep` on the same platform
- **THEN** at every step, `elapsed_time`, `stage`, `restart_position`, `restart_team`, `team_stats`, `player_stats`, `ball_state.{position, velocity, possessed_by, last_possessing_team}`, and `player_states[i].{position, velocity, decision, decision_reason}` match the recorded run within `1e-4`, and `check_events` evaluated before each `Play` step matches `decode_football_events(&record.journal)`
- **AND** internal simulation and replay-coordination fields `ball_state.possession_cooldown_until` and `player_states[i].{is_ready, last_error, last_decision_time}` are excluded from replay equivalence guarantees

### Requirement: Presentation MatchReplay Format

`ynwa-replay-format` SHALL define a sport-agnostic, engine-independent `MatchReplay` model consisting of:
- `ReplayHeader`: field dimensions (`width_cm`, `length_cm`), deterministically ordered field `zones` (rectangle, circle, arc, point geometries sourced from the engine's field), `teams` (`team_id`, `display_name`), `players` (`team_index`, `number`, `name`), `duration_ms`, and `sample_rate_hz`.
- `frames: Vec<ReplayFrame>`: each frame carrying `timestamp_ms`, `N` player positions quantized to `i16` centimeters along canonical engine ground axes `(x_cm, z_cm)`, ball position quantized to `i16` centimeters along canonical engine 3D axes `(x_cm, y_cm, z_cm)`, and `ball_owner: Option<u16>` (0-based player index when possessed, `None` when free; no stage flags).
- `events: Vec<ReplayEvent>`: an extensible tagged enum whose variants include:
  - `StatsSnapshot { timestamp_ms, team_stats }` carrying full per-team statistics maps (`BTreeMap<String, f64>` indexed parallel to `header.teams`) rather than incremental deltas;
  - `StageChange { timestamp_ms, stage }` carrying a sport-agnostic `ReplayStage` (`Setup`, `Play`).

#### Scenario: Canonical XZ player and XYZ ball centimeter quantization with possession
- **WHEN** a `ReplayFrame` stores player and ball coordinates including negative off-pitch staging or goal-depth positions and an optional possessing player index
- **THEN** player positions preserve canonical `X` (width) and `Z` (length) in `i16` centimeters, ball position preserves canonical `X`, `Y` (elevation), and `Z` in `i16` centimeters, and `ball_owner` identifies the possessing player index or `None`

#### Scenario: Header carries field zones and team/player metadata
- **WHEN** a `ReplayHeader` is constructed from a simulation configuration
- **THEN** it includes `width_cm`, `length_cm`, `sample_rate_hz`, `duration_ms`, team summaries, player metadata for all `N` players, and all field zones (`Rectangle`, `Circle`, `Arc`, `Point`) sorted deterministically by `(name, team_index)`

#### Scenario: MatchReplay serializes and deserializes without engine types
- **WHEN** a `MatchReplay` containing header, frames, `StatsSnapshot` events, and `StageChange` events (`Setup`, `Play`) is serialized to JSON and deserialized back via `serde_json`
- **THEN** it round-trips identically using only `ynwa-replay-format` types without depending on `ynwa-core`, `ynwa-football`, or `uom`

### Requirement: Single-Pass Streaming MatchReplay Projection

`ynwa-recording` SHALL provide a single-pass streaming `ReplaySampler` that observes `&Game` directly during simulation without building an intermediate `Record` or re-running `ReplayDriver`. At a configurable positive `sample_rate_hz` (default `20 Hz`), `ReplaySampler` SHALL capture frame 0 at initialization, sample frames at uniform intervals without cumulative floating-point drift, guarantee capture of the final simulation state on `finish`, emit a full `ReplayEvent::StatsSnapshot` at start and whenever `GameState::team_stats` changes, emit `ReplayEvent::StageChange` at start and whenever the `ReplayStage` kind of `GameState::stage` changes, and guarantee that a `ReplayFrame` is captured at the exact step timestamp whenever `GameState::team_stats` changes (without duplicating a frame already captured on that step).

#### Scenario: Fixed 20 Hz sampling captures initial and final frames in one pass
- **WHEN** a 60 Hz simulation advances for `N` steps and calls `ReplaySampler::sample` after each step followed by `ReplaySampler::finish`
- **THEN** frame 0 matches the initial state at `timestamp_ms = 0`, intermediate frames are sampled at `20 Hz` (every 3rd step without drift), the final state is captured exactly once even when `N` is not a multiple of 3, and `header.duration_ms` equals the final elapsed time in milliseconds

#### Scenario: Full team_stats snapshots are emitted at start and on every change
- **WHEN** `GameState::team_stats` is empty at match start and later changes during simulation (for example, when `"score"` increments for a team on a non-multiple-of-3 step or on a regular 20 Hz sample step)
- **THEN** `events` contains an initial `StatsSnapshot` at `timestamp_ms = 0`, emits a new complete `StatsSnapshot` at the exact step timestamp each time `team_stats` changes, does not emit duplicate snapshots on steps where `team_stats` is unchanged, and `frames` contains exactly one `ReplayFrame` at that step's exact `timestamp_ms` matching the world state on that step

#### Scenario: Stage transitions are emitted at start and on every stage kind change
- **WHEN** a simulation starts in `GameStage::Setup(_)` and transitions through `GameStage::Restart(_)` and `GameStage::Play` (including consecutive ticks in the same projected stage and transitions between different setup reasons)
- **THEN** `events` contains an initial `StageChange { timestamp_ms: 0, stage: ReplayStage::Setup }`, projects `GameStage::Restart(_)` and `GameStage::Play` both to `ReplayStage::Play` so `Setup -> Restart -> Play` emits a single `StageChange { stage: ReplayStage::Play }` at the `Restart` tick without a duplicate on `Play`, and does not emit duplicate `StageChange` events while the projected `ReplayStage` remains unchanged

### Requirement: Sport-Agnostic MatchReplay Cue Events and Projection

`ynwa-replay-format` SHALL extend `ReplayEvent` with sport-agnostic `TargetCue { timestamp_ms, player_index, kind: TargetCueKind (Move | Launch), target_x_cm, target_z_cm }` and `PossessionContest { timestamp_ms, winner }` variants without leaking AI decisions, reasons, or sport-specific terminology. `ynwa-recording::ReplaySampler` SHALL project non-`Setup` journal entries into these events in Display Orientation centimeters.

#### Scenario: TargetCue and PossessionContest events round-trip in MatchReplay without engine types
- **WHEN** a `MatchReplay` containing `ReplayEvent::TargetCue` (`Move` and `Launch`) and `ReplayEvent::PossessionContest` (`winner`) is serialized to JSON and deserialized back via `serde_json`
- **THEN** all fields (`kind`, `timestamp_ms`, `player_index`, `target_x_cm`, `target_z_cm`, `winner`) round-trip identically using only `ynwa-replay-format` types without depending on `ynwa-core` or `ynwa-football`

#### Scenario: ReplaySampler projects non-Setup Run, Kick, and Shoot decisions into Display-Orientation TargetCue events
- **WHEN** `ReplaySampler` observes `JournalEvent::DecisionAssigned` during `GameStage::Play` or `GameStage::Restart(_)` for `Decision::Run(Point | Region)`, `Decision::Kick { target, .. }`, or `Decision::Shoot`
- **THEN** `Decision::Run` emits `ReplayEvent::TargetCue` with `kind = TargetCueKind::Move` and the resolved Display-Orientation target point (or region center) quantized to `(target_x_cm, target_z_cm)`, `Decision::Kick` emits `TargetCue` with `kind = TargetCueKind::Launch` and quantized `target`, and `Decision::Shoot` emits `TargetCue` with `kind = TargetCueKind::Launch` targeting the quantized center of the opponent's `"goal"` zone (or omits the cue if no opponent goal zone exists)

#### Scenario: ReplaySampler projects PossessionContest journal entries into the winner
- **WHEN** `ReplaySampler` observes `JournalEvent::PossessionContest { winner, .. }`
- **THEN** it emits `ReplayEvent::PossessionContest { timestamp_ms, winner: winner.player_index as u16 }`

#### Scenario: Setup stage decisions and Stop decisions do not emit TargetCue events
- **WHEN** `ReplaySampler` observes `JournalEvent::DecisionAssigned` while `GameState::stage` is `GameStage::Setup(_)` or when `decision` is `Decision::Stop`
- **THEN** no `ReplayEvent::TargetCue` is emitted into `MatchReplay.events`
