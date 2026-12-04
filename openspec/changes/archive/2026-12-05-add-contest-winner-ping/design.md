# Design

## Context

- `Game` records `JournalEvent::PossessionContest { previous_owner, candidates, winner }` with an absolute simulation timestamp on every contested tick (`ynwa-core/src/systems/ball_possession.rs`).
- Contest participants are collected within `POSSESSION_RADIUS = 1 m`, and each contest starts `TACKLE_COOLDOWN = 1 s` during which no new contest is possible.
- With the default `68 x 104.6 m` field the projection scale is roughly `10 px/m`, and a player sprite is `10 x 28 px`, so a duel is two overlapping sprites; the ball is drawn inside the winner's sprite and is frequently occluded.
- `ynwa-player` already renders simulation-time-driven animation (corner flags keyed on `elapsed_time`), and replay renders only the journal prefix whose `timestamp <= elapsed_time`.
- `render_field` receives the whole `GameState` and draws players in a single pass in `game_config.players` order; there is no per-frame animation state anywhere in the client.

See `proposal.md` - Why for the motivation.

## Goals / Non-Goals

**Goals:**

- Make the contest outcome readable from the field in a single glance, without leaving the pitch area.
- Keep the cue correct under pause, playback speed, and replay seek, including backward seek.
- Keep the client free of effect lifetime state: no spawn queues, no timers, no reset hooks in `seek_replay`.

**Non-Goals:**

- No marking of contest losers, no tackle-vs-kept distinction, no text or particles.
- No new journal fields, no `ynwa-core` changes, no recording format changes.
- No CLI flag to toggle the cue.
- No compensation of the cue's wall-clock duration at high playback speed.

## Decisions

### Feedback is derived from the journal window each frame

`contest_pings(entries, elapsed)` walks the journal backwards from `entries.partition_point(|e| e.timestamp <= elapsed)` and collects winners whose `0 <= elapsed - timestamp < 0.5 s`. Rendering is a pure function of `(journal prefix, elapsed_time)`.

- Alternatives: a `ContestEffects` struct holding active effects and expiring them by frame time. Rejected: it needs explicit invalidation on backward seek and on world replacement, and it makes the observable result depend on wall-clock history. The stateless form gives seek consistency for free.
- Cost is `O(log n + k)` where `k` is the number of journal entries in the last `0.5 s`, which is bounded by the contest cooldown.
- The journal is append-ordered by timestamp in all modes; defensive handling clamps a negative age (entry newer than the rendered state) to "no feedback", and the renderer skips indices missing from `game_state.player_states`.

### The cue is a rising-alpha ring, not a color flash or a shake

A pale-gray ring (`0.85, 0.85, 0.85`) appears at full alpha and expands from `6` px to `16` px over `0.5 s`, fading to zero. Appearance at full alpha matters: at `0.37 px/frame` the expansion itself is below the motion threshold, so the perceived signal is the ring popping into existence, not the growth. A fade-in would delay the cue by several frames - exactly the frames in which possession changes.

- Alternatives: tinting the winner's shirt. Rejected: Team A is already red, Team B blue, and the shirt color carries team identity; a color flash also competes with the number and the ball. A shaking loser was rejected because at `10 px/m` jitter reads as a rendering bug and destroys positional reading.
- Alternatives: a symbol above the head. Rejected for this change as extra clutter next to the tactical number; the ring alone resolves "who won" within the duel.
- `6 px` start radius: the sprite half-width is `5 px`, so a smaller ring would be fully hidden behind the body during the first frames. `16 px` end radius is a deliberate cap - `1.6 m` on the field - so the ring keeps surrounding the winner rather than the loser as it grows.
- Linear radius and alpha are two small pure functions (`ping_radius(age)`, `ping_alpha(age)`) so the geometry is unit-testable without a graphics context.

### The ring is drawn in a separate pass beneath the sprites

`draw_players` splits into a ping pass and a sprite pass. The ring must not cross the tactical number or the carried ball - those are the two elements a viewer needs to confirm the outcome.

- Alternative: drawing the ring on top. Rejected: it obscures the number and the ball at the two radii where it is most opaque (`6-11 px`).

### No speed compensation, no flag, no loser marking

- `0.5 s` at `8x` playback is a roughly four-frame flash. High-speed playback is used to skip through the match, where duel detail is not the point of watching; adding `duration * speed` would make up to eight rings overlap. Documented as a trade-off, not hidden.
- Only the winner is marked: the cue answers "who won", and in a three-way loose-ball contest the single ring is still unambiguous.
- One behavior, always on: a toggle would add CLI surface with no user asking for it. If it turns out to be noisy, adding an opt-out is a follow-up change.

## Risks / Trade-offs

- [The ring's color resembles the `--show-ball-control-sector` overlay (`0.75` gray, alpha `0.6`)] -> The two are mutually exclusive by state: the sector is drawn only for a free ball with a `last_possessing_team`, while a contest always ends with a possessor. The flag is off by default and the geometry differs.
- [The ring expands and can visually reach the loser, weakening attribution late in the window] -> Bounded to `16 px`, and alpha is close to zero by then, so the cue is read at the start of the expansion.
- [A cue shorter than one frame would be missed at high playback speed] -> Accepted and documented; the window is not scaled with speed.
- [Player indices from a recording may not exist in the current `game_state`] -> The renderer resolves positions with `get(index)` and skips missing players instead of panicking.
- [The ring is drawn at a fixed pixel size while the field projection scales with window size] -> Consistent with the sprites, which are also fixed-size; the ring stays proportional to the sprite, not to the field.

## Migration Plan

None. Rendering-only addition: no schema, no recording, and no API change, so no rollback beyond reverting the commit.

## Test strategy

Unit tests live in `ynwa-player/src/contest_feedback_tests.rs` next to the module implementation, follow the existing parameterized style, and cover the two added requirements:

- `contest_pings` selection (`Contest Winner Feedback Selection`):
  - tackle (`previous_owner` present and different), kept (`previous_owner == winner`), and free-ball (`previous_owner == None`) contests all yield exactly the winner index - one parameterized case per variant, tracing to the corresponding scenarios.
  - `PossessionChange`, `KickOutcome`, `DecisionAssigned`, and `External` entries present in the window yield no pings - the "no feedback for losers or uncontested changes" scenario.
  - Boundary ages: `age = 0` (included), `age = 0.5 - epsilon` (included), `age = 0.5` and beyond (excluded), and an entry with `timestamp > elapsed` (excluded).
  - Several contests inside one window are all returned in journal order.
- `ping_radius` / `ping_alpha` (`Contest Winner Feedback Appearance`): `age = 0 -> 6 px / 1.0`, `age = 0.25 -> 11 px / 0.5`, `age -> 0.5 -> 16 px / 0.0`, all linear and monotonic.
- The ring layering scenario is a rendering-order property that macroquad does not expose to headless tests; it is pinned structurally by the two-pass shape of `draw_players` (all pings, then all sprites) and checked manually in replay mode.
