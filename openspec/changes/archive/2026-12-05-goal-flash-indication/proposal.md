# Proposal

## Why

A scored goal has no on-pitch indication today: the moment the ball enters the net lasts a single rendered frame before the game snaps into the accelerated `Setup("kick off")` reset. The only signal is the score line and a `Goal:` entry in the events panel. The client should make the goal unmistakable by freezing the action briefly and flashing the scored-into goal net.

## What Changes

- After a goal, the client freezes the match for a fixed `2.5 s` wall-clock interval in all three modes (`Play`, `Record`, `Replay`): no simulation steps run, so players and the ball stay exactly where they were when the goal was reached.
- During that interval, the goal net the ball entered flashes pale-red five times, then the match resumes normally.
- In `Replay`, a goal is reached when the replay position advances **forward** across a goal entry — during normal playback or a forward seek. A backward seek does not trigger the freeze or the flash.
- The goal detection and the flashing are entirely client-side (`ynwa-player`), derived from the already-journaled `JournalEvent::External { kind: "football_event", data: Goal(team) }` event. No `ynwa-core`, `ynwa-football`, journal format, or replay format changes.
- The freeze and flash are wall-clock driven, because the match clock stops advancing while the world is not stepped.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `player-client`: adds goal celebration pause and goal-net flash behavior to the interactive client.

## Impact

- `ynwa-player` only:
  - `main.rs`: detect a goal during the step loop (live modes) or during forward replay traversal, freeze stepping for the celebration interval, then resume.
  - `renderer.rs`: tint the scored-into goal net with a pale-red blink overlay.
  - New `goal_feedback` module (with tests): select the goal from the journal and compute the blink phase from wall-clock age.
- No changes to `ynwa-core`, `ynwa-football`, `ynwa-decisions`, or the recording format.
- The `Record` output remains a plain match-time journal: the celebration is not stored as steps, but `Replay` re-synthesizes it from the goal entries when the recording is played back.
