# Proposal

## Why

In `ynwa-player` a contested ball is invisible as an outcome. The client draws only post-contest state, and the two duel participants stand within `POSSESSION_RADIUS = 1 m` of the ball (~10 px apart at the default field scale), so their sprites overlap; the ball is attached to the winner's sprite and is often occluded by the loser's body or by the winner's own legs. The only signal that a duel happened and who won it is the `Contest: A#7 tackled B#4` line in the right-hand `Events:` panel, which forces the viewer to take their eyes off the field and re-read text.

The journal already carries the answer: every contested tick records `JournalEvent::PossessionContest { previous_owner, candidates, winner }` with the simulation timestamp. This change turns that recorded outcome into an in-field cue.

## What Changes

- `ynwa-player` renders a short-lived **pale-gray expanding ring around the winner** of every journaled `PossessionContest` whose timestamp is within `0.5 s` of the rendered `elapsed_time`: radius grows `6 -> 16` px, alpha fades `1 -> 0`, line thickness `2` px, drawn beneath player sprites.
- The cue is derived **statelessly each frame** from the journal window and `elapsed_time`; no accumulated effect state is kept. Pause, playback speed changes, and replay seek (including backward) therefore need no special handling.
- Only the winner is marked. Contest losers and non-contest possession changes (`PossessionChange`, `KickOutcome`) draw no feedback.
- No new CLI flag and no new journal fields; the feedback is always on.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `player-client`: new requirement **Contest Winner Feedback Rendering**, which adds in-field contest outcome feedback next to the existing sprite, ball-control sector, and events-panel requirements.

### Spec scenarios added by this change

All scenarios are new; no existing requirement text or scenario changes.

- `Ring appears on the winner of a tackle` - `previous_owner` is a different player and loses.
- `Ring appears when the owner keeps possession` - `previous_owner == winner`.
- `Ring appears for a free-ball contest` - `previous_owner` is `None`.
- `Ring expands and fades out within the feedback window` - geometry and alpha at `age = 0`, mid-window, and `age >= 0.5 s`.
- `Losers and non-contest possession changes draw no feedback` - only the winner is marked.
- `Feedback is anchored to simulation time` - identical rendering for the same `elapsed_time` regardless of pause, speed, and replay seek direction.
- `Ring is drawn beneath player sprites` - the tactical number and the carried ball stay unobstructed.

## Impact

- `ynwa-player`: a new module holding the pure window/geometry functions plus its `*_tests.rs` file, a new parameter on `render_field`, two-pass player drawing in `renderer.rs`, and the call site in `main.rs::render_scene`.
- `openspec/specs/player-client/spec.md` receives the new requirement at archive time.
- No changes to `ynwa-core`, the journal format, recordings, or replay determinism: the feedback reads existing journal entries only.
