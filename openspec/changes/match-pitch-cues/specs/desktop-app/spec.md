## ADDED Requirements

### Requirement: Match Playback Pitch Cues (Shrinking Target Arrows and Contest Rings)

The Match screen SHALL provide a single toggle checkbox in the bottom `match-controls` bar (disabled by default) that turns on geometric pitch cues rendered on the 2D canvas without text overlays: shrinking target arrows for `TargetCue` events (`Move` and `Launch`) and expanding contest rings for `PossessionContest` events (`winner` in bright green, `losers` in bright red).

#### Scenario: Bottom match controls include a single pitch-cues toggle disabled by default
- **WHEN** the Match playback screen opens for a match
- **THEN** the bottom `match-controls` bar renders a single localized pitch-cues toggle checkbox (`data-testid="match-cues-toggle"`) in the unchecked state by default, and no target arrows or contest rings are drawn while unchecked

#### Scenario: Shrinking target arrows contract toward the target point for Move and Launch cues
- **WHEN** pitch cues are enabled and `playTimeMs` falls within the active window of a `TargetCue` (`Move` ~`500 ms`, `Launch` ~`650 ms`)
- **THEN** the canvas draws an arrow whose tip stays at `(target_x_cm, target_z_cm)` while its tail contracts linearly toward the target (`lerp(origin, target, progress)`) until length reaches zero at the end of the window, using distinct visual styling for `Move` (origin at the cue's player position, replaced if that player emits a newer `Move` cue) versus `Launch` (origin anchored at the event-time ball/kicker position), and skips drawing degenerate arrows shorter than the minimum visible threshold

#### Scenario: Possession contest renders a bright green expanding ring on the winner and red expanding rings on losers
- **WHEN** pitch cues are enabled and `playTimeMs` falls within the `500 ms` active window of a `PossessionContest` event
- **THEN** the canvas draws an expanding, fading high-contrast bright green ring around the `winner` player and bright red expanding, fading rings around every player in `losers`

#### Scenario: Toggling pitch cues updates rendering immediately including while paused without re-running simulation
- **WHEN** the user toggles the pitch-cues checkbox during active playback or while paused
- **THEN** the canvas immediately redraws with cues shown or hidden at the current `playTimeMs` without invoking `runMatch` again and without resetting playback time or state

