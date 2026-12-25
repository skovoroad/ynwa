## ADDED Requirements

### Requirement: Sport-Agnostic MatchReplay Cue Events and Projection

`ynwa-replay-format` SHALL extend `ReplayEvent` with sport-agnostic `TargetCue { timestamp_ms, player_index, kind: TargetCueKind (Move | Launch), target_x_cm, target_z_cm }` and `PossessionContest { timestamp_ms, winner, losers }` variants without leaking AI decisions, reasons, or sport-specific terminology. `ynwa-recording::ReplaySampler` SHALL project non-`Setup` journal entries into these events in Display Orientation centimeters.

#### Scenario: TargetCue and PossessionContest events round-trip in MatchReplay without engine types
- **WHEN** a `MatchReplay` containing `ReplayEvent::TargetCue` (`Move` and `Launch`) and `ReplayEvent::PossessionContest` (`winner` and `losers`) is serialized to JSON and deserialized back via `serde_json`
- **THEN** all fields (`kind`, `timestamp_ms`, `player_index`, `target_x_cm`, `target_z_cm`, `winner`, `losers`) round-trip identically using only `ynwa-replay-format` types without depending on `ynwa-core` or `ynwa-football`

#### Scenario: ReplaySampler projects non-Setup Run, Kick, and Shoot decisions into Display-Orientation TargetCue events
- **WHEN** `ReplaySampler` observes `JournalEvent::DecisionAssigned` during `GameStage::Play` or `GameStage::Restart(_)` for `Decision::Run(Point | Region)`, `Decision::Kick { target, .. }`, or `Decision::Shoot`
- **THEN** `Decision::Run` emits `ReplayEvent::TargetCue` with `kind = TargetCueKind::Move` and the resolved Display-Orientation target point (or region center) quantized to `(target_x_cm, target_z_cm)`, `Decision::Kick` emits `TargetCue` with `kind = TargetCueKind::Launch` and quantized `target`, and `Decision::Shoot` emits `TargetCue` with `kind = TargetCueKind::Launch` targeting the quantized center of the opponent's `"goal"` zone (or omits the cue if no opponent goal zone exists)

#### Scenario: ReplaySampler projects PossessionContest journal entries into winner and losers
- **WHEN** `ReplaySampler` observes `JournalEvent::PossessionContest { winner, candidates, .. }`
- **THEN** it emits `ReplayEvent::PossessionContest { timestamp_ms, winner: winner.player_index as u16, losers }` where `losers` contains every `candidate.player_index as u16` except `winner` in ascending `player_index` order

#### Scenario: Setup stage decisions and Stop decisions do not emit TargetCue events
- **WHEN** `ReplaySampler` observes `JournalEvent::DecisionAssigned` while `GameState::stage` is `GameStage::Setup(_)` or when `decision` is `Decision::Stop`
- **THEN** no `ReplayEvent::TargetCue` is emitted into `MatchReplay.events`

