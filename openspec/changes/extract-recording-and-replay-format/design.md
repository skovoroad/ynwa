# Design

## Context

Currently `ynwa-core` owns both the in-memory recording model (`Record`, `RecordHeader`, `RecordFooter`, `JournalSink`) and the byte/file JSON Lines codec (`codec.rs`, `record_io.rs`). Meanwhile, the desktop client roadmap requires a presentation-only `MatchReplay` format so the thin client never depends on `ynwa-core` or `ynwa-football`.

This change extracts two clean workspace crates at the core/recording layer before client-layer integration (`ynwa-app-service`, `ynwa-app/src-tauri`, and the 2D player UI) begins in the next step:
- `ynwa-replay-format`: zero-YNWA-dependency leaf crate defining pure presentation DTOs for `MatchReplay`.
- `ynwa-recording`: sport-agnostic crate depending only on `ynwa-core` and `ynwa-replay-format`, owning both JSON Lines `Record` serialization (moved from `ynwa-core`) and single-pass `MatchReplay` projection (`ReplaySampler`).

## Goals / Non-Goals

**Goals:**
- Enforce compile-time isolation of `MatchReplay` from engine types (`ynwa-core`, `ynwa-football`, `uom`) via a standalone `ynwa-replay-format` leaf crate.
- Remove file and byte-stream recording codecs (`codec.rs`, `record_io.rs`) from `ynwa-core` into `ynwa-recording` and update all workspace callers cleanly without backward-compatibility shims.
- Provide a single-pass streaming `ReplaySampler` (`20 Hz` default) that projects `&Game` directly into `MatchReplay` with canonical engine axes (`X` width, `Y` height, `Z` length), `i16` centimeter quantization, `ball_owner` possession, field zones from `Field::zones()`, and full `team_stats` snapshots on change.

**Non-Goals:**
- Implementing `LocalSimulationService`, `SimulationService::run_match`, `ServiceError` variants, or `YNWA_SCRIPTS_DIR` in `ynwa-app-service` / `ynwa-app/src-tauri` (next step).
- Implementing the 2D match player UI or frontend `src/api/simulation.ts` (next step).
- Binary frame packing, `gzip`/`zstd` compression, or chunked network streaming (Stage 5).
- Forwarding `GameStage` flags or `JournalEvent::External` events into `MatchReplay` (deferred until UI renders match banners/events).
- Adding an offline `Record -> ReplayDriver -> MatchReplay` wrapper (not needed now; `ReplaySampler` already works on any `&Game` loop if archive playback is added post-MVP).

## Decisions

### 1. Extract `ynwa-replay-format` immediately as a zero-YNWA-dep leaf crate
- **Decision:** Create `ynwa-replay-format` now (depending only on `serde`) rather than placing `MatchReplay` types inside `ynwa-recording` and splitting later at Stages 5–6.
- **Rationale:** Putting `MatchReplay` inside `ynwa-recording` (which depends on `ynwa-core`) risks leaking engine types (`Team`, `Point3D`, `uom::Length`, `Field`). A leaf crate enforces the boundary at compile time and eliminates future type moves when the simulation server and client split.
- **Data structures in `ynwa-replay-format`:**
  - `MatchReplay { header: ReplayHeader, frames: Vec<ReplayFrame>, events: Vec<ReplayEvent> }`
  - `ReplayHeader { width_cm: u32, length_cm: u32, sample_rate_hz: u16, duration_ms: u32, teams: Vec<ReplayTeam>, players: Vec<ReplayPlayer>, zones: Vec<ReplayZone> }`
  - `ReplayTeam { team_id: String, display_name: String }`
  - `ReplayPlayer { team_index: u8, number: u32, name: String }`
  - `ReplayZone { name: String, team_index: Option<u8>, geometry: ReplayZoneGeometry }`
  - `ReplayZoneGeometry` (enum with variant fields, tagged for JSON):
    - `Rectangle { min_x_cm: i16, min_z_cm: i16, max_x_cm: i16, max_z_cm: i16 }`
    - `Circle { center_x_cm: i16, center_z_cm: i16, radius_cm: u16 }`
    - `Arc { center_x_cm: i16, center_z_cm: i16, radius_cm: u16, start_angle_rad: f32, end_angle_rad: f32 }`
    - `Point { x_cm: i16, z_cm: i16 }`
  - `ReplayPlayerPos { x_cm: i16, z_cm: i16 }`
  - `ReplayBallPos { x_cm: i16, y_cm: i16, z_cm: i16 }`
  - `ReplayFrame { timestamp_ms: u32, players: Vec<ReplayPlayerPos>, ball: ReplayBallPos, ball_owner: Option<u16> }`
  - `ReplayEvent` (`#[serde(tag = "kind", rename_all = "snake_case")]`):
    - `StatsSnapshot { timestamp_ms: u32, team_stats: Vec<BTreeMap<String, f64>> }`

### 2. Canonical engine axes and `i16` centimeter quantization
- **Decision:** Keep the engine's right-handed Y-up coordinate axes unchanged: players `(x_cm, z_cm)`, ball `(x_cm, y_cm, z_cm)`, quantized via `(meters * 100.0).round().clamp(i16::MIN as f32, i16::MAX as f32) as i16` (after asserting finiteness).
- **Rationale:** Matches `coordinate-system/spec.md` and `ynwa-player` rendering directly; avoids axis confusion when 3D elevation is added later. `i16` covers `±327.67 m`, accommodating off-pitch staging (`X = -5.0 m`) and goal depth (`Z < 0` and `Z > field.length`).
- **Possession vs Stage:** `ball_owner: Option<u16>` is included immediately because the 2D renderer attaches the ball visually to the possessing player when possessed. Stage flags are omitted (YAGNI) until UI needs them.

### 3. Field zones included in `ReplayHeader` from `Field::zones()`
- **Decision:** Project all `Field::zones()` into `ReplayHeader.zones`, sorted deterministically by `(name, team_index)`.
- **Rationale:** Engine zones drive player decisions and rules; sourcing markings from `ReplayHeader` guarantees zero pitch-geometry drift between simulation and client rendering.

### 4. Full `team_stats` snapshots instead of deltas
- **Decision:** Emit `ReplayEvent::StatsSnapshot` containing complete `BTreeMap<String, f64>` per team (parallel to `header.teams`: index `0` = `Team::A`, index `1` = `Team::B`) at start and whenever `GameState::team_stats` changes.
- **Rationale:** Enables stateless `O(log N)` scrub lookup on the client without summing deltas and naturally accommodates future non-additive metrics (possession percentage, pass accuracy) without changing the event contract. `StatSet` needs a read-only iteration method (e.g., `StatSet::iter()`) in `ynwa-core` so `ynwa-recording` can snapshot all keys without accessing private fields.

### 5. Single-pass `ReplaySampler` with drift-free `20 Hz` scheduling
- **Decision:** `ReplaySampler::new(game: &Game, sample_rate_hz: u16)` captures `ReplayHeader` (with `duration_ms = 0` updated in `finish`), frame 0 at `timestamp_ms = 0`, and the initial `StatsSnapshot`. On each `sample(&mut self, game: &Game)` call:
  - Compares current `team_stats` snapshot against `last_team_stats`; if changed, pushes a new `StatsSnapshot` at `elapsed_ms`.
  - Computes target time `next_sample_index as f32 / sample_rate_hz as f32`; when `elapsed_time + 1e-5 >= target_time` (epsilon handles `f32` accumulation like `3 * (1.0 / 60.0)` vs `1.0 / 20.0`), captures a `ReplayFrame`, records `last_captured_step = state.step_count`, and advances `next_sample_index` past `elapsed_time`.
- On `finish(mut self, game: &Game) -> MatchReplay`:
  - Emits a final `StatsSnapshot` if `team_stats` changed since the last snapshot.
  - Appends a final `ReplayFrame` if `state.step_count != last_captured_step`, guaranteeing the final state is always present without duplicating it when the final step already landed on a sample boundary.
  - Sets `header.duration_ms = elapsed_ms` and returns `MatchReplay`.

### 6. Clean move of `codec.rs` and `record_io.rs` out of `ynwa-core`
- **Decision:** Move `ynwa-core/src/codec.rs`, `ynwa-core/src/record_io.rs`, and `ynwa-core/src/tests/codec_tests.rs` into `ynwa-recording`, removing their modules and re-exports from `ynwa-core/src/lib.rs`.
- **Callers updated:** `ynwa-football` (`[dev-dependencies]` for `serialization_tests.rs`), `ynwa-player`, `ynwa-simulator`, and `ynwa-integration-testing`.

## Risks / Trade-offs

- **Floating-point sample boundary jitter (`3 * (1/60)` vs `0.05`):** Mitigated by comparing `elapsed_time + 1e-5 >= next_sample_index as f32 / sample_rate_hz as f32` and testing exact 60 Hz -> 20 Hz stepping over many steps to ensure zero skipped or doubled frames.
- **Public `StatSet::iter()` addition on `ynwa-core`:** Minimal, idiomatic read-only accessor (`impl StatSet { pub fn iter(&self) -> impl Iterator<Item = (&str, f64)> }`) that keeps `StatSet`'s internal `HashMap` encapsulated while allowing `ynwa-recording` to build deterministic `BTreeMap<String, f64>` snapshots.
- **Workspace crate count (+2):** Small maintenance overhead, offset by compile-time isolation of `ynwa-replay-format` and cleaner `ynwa-core` boundaries.

## Test strategy

Every test below traces to a spec requirement or scenario:

1. **`ynwa-replay-format` unit tests (`src/lib_tests.rs`):**
   - *JSON round-trip without engine types:* serialize and deserialize a full `MatchReplay` (header with all 4 `ReplayZoneGeometry` variants, multiple teams/players, frames with negative off-pitch `i16` coordinates and `Some`/`None` `ball_owner`, and `StatsSnapshot` events) -> traces to `Presentation MatchReplay Format / MatchReplay serializes and deserializes without engine types`, `Canonical XZ player and XYZ ball centimeter quantization with possession`, and `Header carries field zones and team/player metadata`.
2. **`ynwa-recording` JSONL codec tests (`src/codec_tests.rs`, migrated from `ynwa-core`):**
   - *Crash-resilient prefix recovery, duplicate/missing header rejection, deterministic footer round-trip, deferred `FileJournalRecorder` I/O errors* -> traces to `Deterministic Serialization, Codec Traits, and Crash-Resilient JSON Lines`.
3. **`ynwa-recording` `ReplaySampler` unit tests (`src/replay_sampler_tests.rs`):**
   - *Quantization & axes boundary tests (parameterized):* positive/negative meters (including off-pitch staging `X = -5.0`, goal depth `Z = -2.44`, elevation `Y = 3.25`), rounding to nearest cm, clamping at `i16::MIN`/`i16::MAX`, and `ball_owner` mapping (`Some(i)` vs `None`) -> traces to `Presentation MatchReplay Format / Canonical XZ player and XYZ ball centimeter quantization with possession`.
   - *Header & deterministic zone projection:* converts `Field` with `Rectangle`, `Circle`, `Arc`, `Point` zones + teams + players into `ReplayHeader` sorted by `(name, team_index)` -> traces to `Presentation MatchReplay Format / Header carries field zones and team/player metadata`.
   - *Sampling cadence & boundary tests (parameterized over step counts: 0 steps, exact multiple of 3 steps at 60 Hz, non-multiple of 3 steps at 60 Hz):* verifies frame 0 at `0 ms`, exact 20 Hz spacing (every 3rd step without drift), final frame present exactly once, and `header.duration_ms` matches final `elapsed_time` -> traces to `Single-Pass Streaming MatchReplay Projection / Fixed 20 Hz sampling captures initial and final frames in one pass`.
   - *`StatsSnapshot` emission tests:* verifies initial snapshot at `0 ms`, new full snapshot emitted at exact step timestamp when `team_stats` changes (e.g., `"score"` increments), no duplicate snapshots on unchanged steps, and final change right before `finish` is captured -> traces to `Single-Pass Streaming MatchReplay Projection / Full team_stats snapshots are emitted at start and on every change`.
   - *Invalid constructor input:* `sample_rate_hz == 0` panics via `assert!` -> traces to `Single-Pass Streaming MatchReplay Projection`.
4. **Workspace build & integration verification:**
   - `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check` across the entire workspace (verifying `ynwa-core` compiles without codec modules, `ynwa-replay-format` builds standalone, and `ynwa-football`, `ynwa-player`, `ynwa-simulator`, `ynwa-integration-testing` pass with `ynwa-recording`) -> traces to `Acyclic Workspace Crate Dependency Graph` and `Sport, Storage, and UI Isolation of Core Engine`.

