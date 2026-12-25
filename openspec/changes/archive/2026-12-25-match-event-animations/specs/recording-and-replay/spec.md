## MODIFIED Requirements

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
