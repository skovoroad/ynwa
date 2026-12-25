# Proposal

## Why

Important moments during match playback — scoring a goal and reaching full-time — currently have no on-pitch visual feedback: when a goal is scored the ball jumps straight into kickoff setup without a beat to register the goal, and at full-time the canvas simply freezes in mid-stride. Adding brief, expressive player reactions makes goals and match outcomes immediately readable on the pitch while establishing an extensible animation layer for richer choreography later.

## What Changes

- Ensure `ReplaySampler` in `ynwa-recording` guarantees a `ReplayFrame` is captured whenever `GameState::team_stats` changes (a sport-agnostic frame-alignment guarantee) so pausing at a goal's `StatsSnapshot` timestamp renders the ball in the goal net rather than interpolating toward the kickoff center spot.
- Introduce a dedicated, extensible presentation module `ynwa-app/src/match/reactions.ts` defining typed reaction scenes (`goal`, `fulltime`), goal-event extraction from `StatsSnapshot` score increments, and pure `(scene, teamIndex) -> { pose, progress }` pose resolution.
- Extend `ynwa-app/src/match/sprites.ts` and `ynwa-app/src/match/renderer2d.ts` with parameterized pose renderers (`stand_front`, `celebrate`, `disappointed`) driven by normalized animation `progress` (`0..1`), keeping the ball stationary without spin during reaction scenes.
- Update `ynwa-app/src/components/MatchScreen.svelte` to:
  - Pause `playTimeMs` briefly (~1.2 s) when playback crosses a goal `StatsSnapshot`, playing the goal reaction (scoring team turns to camera and raises arms; conceding team turns to camera and lowers heads), then automatically resuming playback; user pause (`Space` / button) freezes and resumes the reaction cleanly.
  - At full-time (`playTimeMs >= duration_ms`): on a draw, turn all players to face the camera in a calm standing pose (`stand_front`) with no extra loop; when there is a winner, play a short (~1.0 s) post-match reaction (winners turn to camera and raise arms; losers turn to camera and lower their heads (`disappointed`)) and settle in the final pose while keeping "↺ Повтор" / `Space` immediately interactive.

## Capabilities

### New Capabilities

### Modified Capabilities
- `recording-and-replay`:
  - Requirement `Single-Pass Streaming MatchReplay Projection`: capture a frame at the exact step timestamp whenever `GameState::team_stats` changes (without duplicating a frame already captured on that step). Modifies scenario `Full team_stats snapshots are emitted at start and on every change`.
- `desktop-app`:
  - Requirement `Match Playback Screen Layout and Responsive Pitch Geometry`: render goal and full-time player reaction poses on the 2D canvas without adding extra toolbar indicators. Adds scenario `Canvas renders goal and full-time reaction poses for scoring, conceding, winning, losing, and drawn teams`.
  - Requirement `Match Playback Lifecycle, Loading, Error Recovery, and Exit Confirmation`: pause playback briefly on goals to play the goal reaction before resuming, and play the full-time reaction upon reaching `duration_ms`. Adds scenarios `Goal pauses playback briefly for team reactions and resumes automatically` and `Full-time renders draw stance or short win-loss reaction without blocking replay`.

## Impact

- `ynwa-recording`: `src/replay_sampler.rs`, `src/replay_sampler_tests.rs`.
- `ynwa-app`: new `src/match/reactions.ts` + `src/match/reactions.test.ts`; updates to `src/match/sprites.ts` + `src/match/sprites.test.ts`, `src/match/renderer2d.ts` + `src/match/renderer2d.test.ts`, `src/components/MatchScreen.svelte`, `src/components/MatchScreen.test.ts`, and E2E match tests.
- `ynwa-replay-format` wire schema, `ynwa-core`, `ynwa-football`, `ynwa-app-service`, and `ynwa-app/src-tauri` remain unchanged.

