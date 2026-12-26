## ADDED Requirements

### Requirement: Match Playback Pitch Cues (Dot Trails, Launch Arrows, Contest Rings)

The Match screen SHALL provide a single toggle checkbox in the bottom `match-controls` bar (disabled by default) that enables all geometric pitch cues rendered on the 2D canvas without text overlays: run dot trails (`Move`), `Launch` arrows, and `PossessionContest` winner rings. Per-player cue geometry SHALL use the cue player's team kit color so cues of opposite teams are distinguishable.

#### Scenario: Bottom match controls include a single pitch-cues toggle disabled by default
- **WHEN** the Match playback screen opens for a match
- **THEN** the bottom `match-controls` bar renders one localized checkbox toggle (`data-testid="match-cues-toggle"`) in the unchecked state by default, and no run trails, launch arrows, or contest rings are drawn while it is unchecked

#### Scenario: Run cues render a fading team-colored dot trail and coalesce repeated targets
- **WHEN** pitch cues are enabled and `playTimeMs` falls within the `400 ms` active window of a `Move` `TargetCue`
- **THEN** the canvas draws a trail of dots in the cue player's team kit color in front of the player along the direction to the target, where the full trail length is `clamp(D * 0.25, 6 px, 96 px)` for on-screen target distance `D` and shrinks by `(1 - progress)` but not below `6 px`; the dot count is `clamp(round(currentTrailLength / 6.5 px), 2, 12)` so farther targets show longer trails with more dots while spacing stays bounded, dot radii scale with spacing within `0.8..2.2 px` with a slight taper, the trail fades fast over the second half of the window, and no separate target dot is drawn; repeated `Move` cues for the same player whose target changes by less than `200 cm` within `1500 ms` are coalesced into one cue, a meaningful target change replaces the player's active `Move` cue, and cues shorter than the minimum visible threshold are skipped

#### Scenario: Ball cues render team-colored Launch arrows and a winner-colored contest ring
- **WHEN** pitch cues are enabled and `playTimeMs` falls within the active window of a `Launch` `TargetCue` (`650 ms`) or `PossessionContest` (`500 ms`)
- **THEN** the canvas draws a shrinking `Launch` arrow in the cue player's team kit color whose tip stays at `(target_x_cm, target_z_cm)` while its tail contracts toward the target, and draws one expanding, fading ring in the winning player's team kit color around the contest `winner` player with ring radius expanding from `9 px` to `24 px` over the `500 ms` window; no other contest participants receive rings

#### Scenario: Toggling pitch cues updates rendering immediately including while paused without re-running simulation
- **WHEN** the user toggles the pitch-cues checkbox during active playback or while paused
- **THEN** the canvas immediately redraws with all cue layers shown or hidden at the current `playTimeMs` without invoking `runMatch` again and without resetting playback time or state
