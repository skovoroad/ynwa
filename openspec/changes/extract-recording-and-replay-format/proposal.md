# Proposal

## Why

The desktop client needs a presentation-ready match playback format (`MatchReplay`) that is completely decoupled from `ynwa-core` and `ynwa-football` so the thin client can render matches without pulling in simulation internals or physics. At the same time, `ynwa-core` currently mixes its pure in-memory `Record`/`JournalSink` model with file and byte-stream JSON Lines I/O (`codec.rs`, `record_io.rs`). Extracting recording serialization and `MatchReplay` projection into dedicated crates now establishes the clean boundary before the client playback stage (`ynwa-app-service` and 2D player UI).

## What Changes

- **New leaf crate `ynwa-replay-format`** (zero YNWA crate dependencies): defines pure, sport-agnostic, `serde`-serializable presentation types for match playback:
  - `MatchReplay` (`header`, `frames`, `events`).
  - `ReplayHeader` (field dimensions in cm, field zones converted from engine geometry, teams, players, duration, and `sample_rate_hz`).
  - `ReplayFrame` (quantized `i16` centimeter coordinates following canonical engine axes: players `(x_cm, z_cm)`, ball `(x_cm, y_cm, z_cm)`, and `ball_owner: Option<u16>`; no stage flags).
  - `ReplayEvent` (extensible enum starting with full `StatsSnapshot` emitted on `team_stats` changes rather than deltas, supporting `O(log N)` scrub and future non-additive metrics).
- **New crate `ynwa-recording`** (depends only on `ynwa-core` and `ynwa-replay-format`):
  - **BREAKING** Moves `codec` (`RecordWriter`, `RecordReader`, `JsonRecordWriter`, `JsonRecordReader`, `FileJournalRecorder`) and `record_io` (`SharedBytes`, `json_journal_*`, `write_json_record`) out of `ynwa-core` into `ynwa-recording`, leaving `ynwa-core` strictly free of file/byte serialization I/O.
  - Adds a single-pass streaming `ReplaySampler` that samples `&Game` at a fixed rate (default `20 Hz`, always capturing frame 0 and the final frame) and emits full `team_stats` snapshots whenever `GameState::team_stats` changes, producing a `MatchReplay` without a second physics pass.
- Updates workspace callers (`ynwa-football` tests, `ynwa-player`, `ynwa-simulator`, `ynwa-integration-testing`) to import `Record` JSONL codecs from `ynwa-recording`.
- Client-layer integration (`ynwa-app-service::LocalSimulationService`, `ynwa-app/src-tauri`, and frontend 2D player) is explicitly out of scope for this change and belongs to the next step.

## Capabilities

### New Capabilities

<!-- No new top-level capability is introduced; replay format and recording extraction extend existing `architecture` and `recording-and-replay` capabilities. -->

### Modified Capabilities

- `architecture`:
  - Modifies `Acyclic Workspace Crate Dependency Graph` (adds `ynwa-replay-format` with zero YNWA deps and `ynwa-recording` depending on `ynwa-core` + `ynwa-replay-format`; updates `ynwa-player`, `ynwa-simulator`, `ynwa-integration-testing`, and `ynwa-football` dev-dependencies) and adds scenario `Standalone replay format crate`.
  - Modifies `Sport, Storage, and UI Isolation of Core Engine` to state that `ynwa-core` contains no file or byte-stream recording codecs (`ynwa-recording` owns them).
- `recording-and-replay`:
  - Modifies `Deterministic Serialization, Codec Traits, and Crash-Resilient JSON Lines` to assign `RecordWriter`/`RecordReader`, `JsonRecordWriter`/`JsonRecordReader`, `FileJournalRecorder`, and `record_io` helpers to `ynwa-recording`.
  - Adds requirement `Presentation MatchReplay Format` with scenarios:
    - `Canonical XZ player and XYZ ball centimeter quantization with possession`
    - `Header carries field zones and team/player metadata`
    - `MatchReplay serializes and deserializes without engine types`
  - Adds requirement `Single-Pass Streaming MatchReplay Projection` with scenarios:
    - `Fixed 20 Hz sampling captures initial and final frames in one pass`
    - `Full team_stats snapshots are emitted at start and on every change`

## Impact

- Root `Cargo.toml` workspace members gain `ynwa-replay-format` and `ynwa-recording`.
- `ynwa-core` loses `codec.rs`, `record_io.rs`, `tests/codec_tests.rs`, and their re-exports in `ynwa-core/src/lib.rs`.
- `ynwa-football` (dev-dependency), `ynwa-player`, `ynwa-simulator`, and `ynwa-integration-testing` add `ynwa-recording` and update imports for JSONL recording codecs.
- No changes to `ynwa-app-service`, `ynwa-app/src-tauri`, or `ynwa-app/` frontend in this change.

