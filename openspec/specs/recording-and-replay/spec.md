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

`GameConfig`, `GameState`, and `RecordFooter` SHALL serialize unordered maps, sets, and `Field` zones in deterministic sorted key order. `RecordWriter` and `RecordReader` MUST decouple `Record` from byte transport (supporting streaming files, in-memory buffers, and whole-`Record` dumps). `JsonRecordWriter` flushes newline-terminated JSON Lines (`header`, `event`..., `footer`); `JsonRecordReader` rejects missing/duplicate headers and ignores trailing lines without `'\n'`.

#### Scenario: Recovering valid prefix from crashed recording
- **WHEN** a `.jsonl` recording contains 1 `"header"` line (`config`, `initial_state`, `timestep`), `K` newline-terminated `"event"` lines, and a truncated final line without `'\n'` (no `"footer"`)
- **THEN** `JsonRecordReader::read()` returns `Ok(Record)` containing the deterministically serialized header, all `K` complete events, and `footer == RecordFooter::default()` (`total_steps == 0`, `elapsed_time == 0.0`, empty `team_stats` and `player_stats`)

#### Scenario: Deterministic footer serialization round-trip
- **WHEN** a completed `Record` with populated `team_stats` and `player_stats` is written via `JsonRecordWriter` and read back via `JsonRecordReader`
- **THEN** the final `"type": "footer"` line deterministically serializes `total_steps`, `elapsed_time`, `team_stats`, and `player_stats`, and `JsonRecordReader::read()` reconstructs all footer fields identically

### Requirement: Replay Pipeline and Observable State Equivalence Contract

Replay world construction SHALL initialize `Game` from `record.header.config`, overlay `record.header.initial_state`, and run physics-only re-simulation driven by due journal entries (`entry.timestamp <= current_timestamp`, plus `Setup` ball pinning) without Lua, decision systems, sport manager, or RNG. Stepping `total_steps` times at `timestep` on the same platform MUST reproduce all observable `GameState` fields within `1e-4`.

#### Scenario: Observable state equivalence vs excluded internal coordination flags
- **WHEN** a match recorded on a platform with `timestep` is replayed step-by-step with `timestep` on the same platform
- **THEN** at every step, `elapsed_time`, `stage`, `restart_position`, `restart_team`, `team_stats`, `player_stats`, `ball_state.{position, velocity, possessed_by, last_possessing_team}`, and `player_states[i].{position, velocity, decision, decision_reason}` match the recorded run within `1e-4`, and `check_events` evaluated before each `Play` step matches `decode_football_events(&record.journal)`
- **AND** internal simulation and replay-coordination fields `ball_state.possession_cooldown_until` and `player_states[i].{is_ready, last_error, last_decision_time}` are excluded from replay equivalence guarantees
