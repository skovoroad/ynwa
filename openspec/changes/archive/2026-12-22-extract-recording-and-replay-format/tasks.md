# Tasks

## 1. Standalone `ynwa-replay-format` Crate

- [x] 1.1 Red: scaffold `ynwa-replay-format` in the root Cargo workspace (zero YNWA dependencies; `serde` + dev-dep `serde_json`) with type declarations for `MatchReplay`, `ReplayHeader`, `ReplayTeam`, `ReplayPlayer`, `ReplayZone`, `ReplayZoneGeometry`, `ReplayPlayerPos`, `ReplayBallPos`, `ReplayFrame`, and `ReplayEvent::StatsSnapshot`, and write failing serialization/deserialization round-trip unit tests in `ynwa-replay-format/src/lib_tests.rs` covering all four zone geometries, negative off-pitch `i16` coordinates, `ball_owner` `Some`/`None`, and `StatsSnapshot` events.
- [x] 1.2 Green: complete `ynwa-replay-format` types and `serde` attributes (`#[serde(tag = "kind", rename_all = "snake_case")]` on `ReplayEvent` and `ReplayZoneGeometry`) so all `ynwa-replay-format` unit tests pass.

## 2. Read-Only `StatSet::iter()` Accessor in `ynwa-core`

- [x] 2.1 Red: add a stub `StatSet::iter(&self)` in `ynwa-core/src/game.rs` and write a failing unit test verifying iteration over populated and empty `StatSet` entries.
- [x] 2.2 Green: implement `StatSet::iter(&self)` in `ynwa-core/src/game.rs` and confirm `ynwa-core` tests pass.

## 3. Extract `Record` JSONL Codecs into `ynwa-recording`

- [x] 3.1 Red: scaffold `ynwa-recording` in the root Cargo workspace depending only on `ynwa-core` and `ynwa-replay-format`, declare stub `codec` (`RecordWriter`, `RecordReader`, `JsonRecordWriter`, `JsonRecordReader`, `FileJournalRecorder`) and `record_io` (`SharedBytes`, `json_journal_*`, `write_json_record`) items, and move `codec_tests.rs` from `ynwa-core` into `ynwa-recording/src/codec_tests.rs` so the migrated tests compile and fail against stubs.
- [x] 3.2 Green: move the `codec.rs` and `record_io.rs` implementations from `ynwa-core` into `ynwa-recording` and confirm all migrated JSONL codec tests pass.
- [x] 3.3 Remove `codec.rs`, `record_io.rs`, `tests/codec_tests.rs`, and their re-exports from `ynwa-core/src/lib.rs`, and update `ynwa-football` (`[dev-dependencies]` + `serialization_tests.rs`), `ynwa-player`, `ynwa-simulator`, and `ynwa-integration-testing` to import JSONL recording codecs from `ynwa-recording`.

## 4. Single-Pass Streaming `ReplaySampler` in `ynwa-recording`

- [x] 4.1 Red: declare `DEFAULT_SAMPLE_RATE_HZ = 20` and stub `ReplaySampler` (`new`, `sample`, `finish`) in `ynwa-recording/src/replay_sampler.rs` using `todo!()`, and write failing parameterized unit tests in `ynwa-recording/src/replay_sampler_tests.rs` covering:
  - canonical `XZ` player and `XYZ` ball `i16` centimeter quantization (including negative off-pitch coordinates, rounding, and clamping) and `ball_owner` mapping;
  - `ReplayHeader` metadata and deterministic `(name, team_index)` sorting of all four `Field::zones()` geometries;
  - `20 Hz` sampling over 0 steps, exact multiples of 3 steps at 60 Hz, and non-multiples of 3 steps at 60 Hz (frame 0 at `0 ms`, drift-free spacing, final frame captured once, accurate `header.duration_ms`);
  - `StatsSnapshot` emission at start (`0 ms`), on every `team_stats` change without duplicates on unchanged steps, and on final change before `finish`;
  - invalid `sample_rate_hz == 0` assertion panic.
- [x] 4.2 Green: implement `ReplaySampler` in `ynwa-recording/src/replay_sampler.rs` and re-export it from `ynwa-recording/src/lib.rs` until all `replay_sampler_tests` pass.

## 5. Workspace Verification

- [x] 5.1 Run `cargo test`, `cargo clippy --all-targets`, and `cargo fmt --check` across the workspace (and verify `ynwa-replay-format` compiles standalone with zero YNWA dependencies) and confirm zero failures or warnings.

