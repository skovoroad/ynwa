## MODIFIED Requirements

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

`ynwa-recording` SHALL provide a single-pass streaming `ReplaySampler` that observes `&Game` directly during simulation without building an intermediate `Record` or re-running `ReplayDriver`. At a configurable positive `sample_rate_hz` (default `20 Hz`), `ReplaySampler` SHALL capture frame 0 at initialization, sample frames at uniform intervals without cumulative floating-point drift, guarantee capture of the final simulation state on `finish`, emit a full `ReplayEvent::StatsSnapshot` at start and whenever `GameState::team_stats` changes, and emit `ReplayEvent::StageChange` at start and whenever the `ReplayStage` kind of `GameState::stage` changes.

#### Scenario: Fixed 20 Hz sampling captures initial and final frames in one pass
- **WHEN** a 60 Hz simulation advances for `N` steps and calls `ReplaySampler::sample` after each step followed by `ReplaySampler::finish`
- **THEN** frame 0 matches the initial state at `timestamp_ms = 0`, intermediate frames are sampled at `20 Hz` (every 3rd step without drift), the final state is captured exactly once even when `N` is not a multiple of 3, and `header.duration_ms` equals the final elapsed time in milliseconds

#### Scenario: Full team_stats snapshots are emitted at start and on every change
- **WHEN** `GameState::team_stats` is empty at match start and later changes during simulation (for example, when `"score"` increments for a team)
- **THEN** `events` contains an initial `StatsSnapshot` at `timestamp_ms = 0`, emits a new complete `StatsSnapshot` at the exact step timestamp each time `team_stats` changes, and does not emit duplicate snapshots on steps where `team_stats` is unchanged

#### Scenario: Stage transitions are emitted at start and on every stage kind change
- **WHEN** a simulation starts in `GameStage::Setup(_)` and transitions through `GameStage::Restart(_)` and `GameStage::Play` (including consecutive ticks in the same projected stage and transitions between different setup reasons)
- **THEN** `events` contains an initial `StageChange { timestamp_ms: 0, stage: ReplayStage::Setup }`, projects `GameStage::Restart(_)` and `GameStage::Play` both to `ReplayStage::Play` so `Setup -> Restart -> Play` emits a single `StageChange { stage: ReplayStage::Play }` at the `Restart` tick without a duplicate on `Play`, and does not emit duplicate `StageChange` events while the projected `ReplayStage` remains unchanged

