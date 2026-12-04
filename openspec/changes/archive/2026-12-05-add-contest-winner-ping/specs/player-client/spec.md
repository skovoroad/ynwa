# Spec Delta

## ADDED Requirements

### Requirement: Contest Winner Feedback Selection

In all three modes (`Play`, `Record`, `Replay`), `ynwa-player` SHALL mark the winner of every journaled `JournalEvent::PossessionContest` whose `timestamp` lies within the feedback window `0 <= elapsed_time - timestamp < 0.5 s`. Contest losers and possession changes that are not contests SHALL produce no feedback. Feedback SHALL be derived from the journal and `elapsed_time` alone, never from frame-local state.

#### Scenario: Feedback for the winner of a tackle

- **WHEN** a `PossessionContest` is journaled with `previous_owner` set to a player other than `winner`
- **THEN** only the winner is marked by the contest feedback, and the feedback stays visible until its age reaches `0.5 s`

#### Scenario: Feedback when the owner keeps possession

- **WHEN** a `PossessionContest` is journaled with `previous_owner` equal to `winner`
- **THEN** the winner is marked by the contest feedback, identically to a tackle

#### Scenario: Feedback for a free-ball contest

- **WHEN** a `PossessionContest` is journaled with `previous_owner` set to `None`
- **THEN** the winner is marked by the contest feedback

#### Scenario: No feedback for losers or for uncontested possession changes

- **WHEN** the journal contains a `PossessionContest` together with any number of `PossessionChange` and `KickOutcome` entries
- **THEN** only the contest winner is marked, every other player is rendered without feedback, and no feedback is drawn for `PossessionChange` or `KickOutcome`

#### Scenario: Feedback expires

- **WHEN** rendered `elapsed_time` reaches or exceeds the `PossessionContest` `timestamp` by `0.5 s` or more
- **THEN** no feedback is rendered for that contest

#### Scenario: Feedback is anchored to simulation time

- **WHEN** the same journal prefix and the same `elapsed_time` are rendered after pausing, after changing the playback speed, or after a replay seek in either direction
- **THEN** the rendered contest feedback is identical, because it depends only on the journal window and `elapsed_time`

### Requirement: Contest Winner Feedback Appearance

The marked winner SHALL be indicated by a pale-gray ring centered on the projected sprite position, drawn beneath player sprites. Over the feedback window the ring radius SHALL grow linearly from `6` px to `16` px, its alpha SHALL fall linearly from `1.0` to `0.0`, and its thickness SHALL be `2` px. The ring SHALL NOT obscure the winner's tactical number or the ball rendered at the winner's feet.

#### Scenario: Ring geometry over the feedback window

- **WHEN** the contest feedback age is `0 s`, `0.25 s`, and just below `0.5 s`
- **THEN** the ring is drawn with radius `6` px, `11` px, and just below `16` px respectively, with alpha `1.0`, `0.5`, and just above `0.0`, at `2` px thickness

#### Scenario: Ring is drawn beneath player sprites

- **WHEN** the contest feedback is rendered for a winner whose sprite carries a tactical number and a possessed ball
- **THEN** the ring is drawn before the player sprites, and the tactical number and the ball remain fully visible and unobstructed at every radius of the ring
