# Spec Delta

## ADDED Requirements

### Requirement: Goal Celebration Pause

`ynwa-player` SHALL, in `Play`, `Record`, and `Replay` modes, freeze the match for a fixed `2.5 s` wall-clock interval when a goal is reached, rendering the frame that shows the ball in the scored-into net, then resume. The freeze MUST NOT run any `World::step` during the interval, so the simulation `timestep`, journal, and replay determinism are unchanged.

#### Scenario: A goal freezes the match for two and a half seconds

- **WHEN** a `FootballEvent::Goal` journal entry is recorded during a live `Play` or `Record` match
- **THEN** the client stops stepping the world for `2.5 s` of wall-clock time, renders the frozen goal frame, and resumes stepping when the interval elapses

#### Scenario: A replay freezes when playback crosses a goal forward

- **WHEN** the replay position advances forward across a goal entry during normal replay playback
- **THEN** the client stops stepping the replay for `2.5 s` of wall-clock time, renders the frozen goal frame, and resumes stepping when the interval elapses

#### Scenario: A forward seek that crosses a goal freezes at the goal

- **WHEN** a forward seek traverses a goal entry
- **THEN** the replay halts at that goal, freezes for `2.5 s` of wall-clock time, and flashes, then resumes normal playback

#### Scenario: A backward seek does not freeze or flash

- **WHEN** the user seeks backward across a goal entry
- **THEN** the replay position moves back without a celebration pause and without a net flash

#### Scenario: The celebration freeze does not alter the simulation

- **WHEN** the goal celebration pause is active
- **THEN** no `World::step` runs during the interval, `elapsed_time` and `step_count` stay unchanged, and no journal entries are produced by the pause itself

#### Scenario: Stepping resumes into kick-off setup

- **WHEN** the `2.5 s` celebration interval ends in `Play` or `Record`
- **THEN** the client resumes the normal step loop and the match transitions into `Setup("kick off")` on the next step, exactly as it would without the pause

### Requirement: Goal Feedback Selection

`ynwa-player` SHALL select the goal net to flash from the `FootballEvent::Goal(team)` entry that triggered the active celebration, where `team` is the conceding team and therefore the owner of the net the ball entered. A `Goal(team)` entry SHALL select that team's net only; every other journal entry SHALL select no net.

#### Scenario: A goal selects the conceding team's net

- **WHEN** the triggering goal entry is `FootballEvent::Goal(Team::A)`
- **THEN** only `Team::A`'s goal net is selected for the flash

#### Scenario: A goal at the other end selects the other net

- **WHEN** the triggering goal entry is `FootballEvent::Goal(Team::B)`
- **THEN** only `Team::B`'s goal net is selected for the flash

#### Scenario: No goal means no selection

- **WHEN** there is no active celebration triggered by a goal entry
- **THEN** no goal net is selected and no flash is rendered

#### Scenario: A backward seek selects no net

- **WHEN** the user seeks backward across a goal entry
- **THEN** no goal net is selected and no flash is rendered

### Requirement: Goal Feedback Appearance

The selected goal net SHALL flash pale-red exactly five times over the `2.5 s` wall-clock celebration: each `0.5 s` blink SHALL render pale-red for the first `0.25 s` and the normal net color for the remaining `0.25 s`. After the fifth blink the net SHALL return to its normal rendering. The flash SHALL be driven by wall-clock age, so it continues to advance while the match is frozen.

#### Scenario: Five blinks over two and a half seconds

- **WHEN** the celebration age is within `[0.0, 0.25)`, `[0.5, 0.75)`, `[1.0, 1.25)`, `[1.5, 1.75)`, or `[2.0, 2.25)` seconds
- **THEN** the selected net renders pale-red
- **AND** **WHEN** the celebration age is within `[0.25, 0.5)`, `[0.75, 1.0)`, `[1.25, 1.5)`, `[1.75, 2.0)`, or `[2.25, 2.5)` seconds
- **THEN** the selected net renders with its normal color

#### Scenario: The flash ends after the fifth blink

- **WHEN** the celebration age reaches or exceeds `2.5 s`
- **THEN** the selected net renders with its normal color and no flash is drawn

#### Scenario: The flash advances while the match is frozen

- **WHEN** the celebration pause keeps the match clock fixed
- **THEN** the blink phase still advances with wall-clock time, so the net visibly flashes five times during the pause

#### Scenario: Only the scored-into net flashes

- **WHEN** a goal selects `Team::A`'s net
- **THEN** `Team::A`'s net flashes pale-red while `Team::B`'s net keeps its normal rendering
