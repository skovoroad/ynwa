# Player Client Specification

## Purpose

Defines the interactive `macroquad` desktop client (`ynwa-player`), including CLI modes (`Play`, `Record`, `Replay`) and flag validation, simulation pacing and keyboard bindings, top-down 2D screen projection of the 3D field, zone/sprite rendering, and UI/replay telemetry panels.

## Requirements

### Requirement: CLI Modes, Flag Validation, and Recording Paths

`ynwa-player` SHALL parse `[<teams_path="teams">] [<preambles_path="ynwa-scripts/preambles">] [--templates <dir="templates">] [--team-a <id="team_a">] [--team-b <id="team_b">] [--duration <seconds=120.0>] [--record [--out <dir>]] [--replay <file>] [--show-ball-control-sector]` into `Play`, `Record`, or `Replay` mode, rejecting duplicate, unknown, or conflicting flags (including `--templates` with `--replay`) with exit code `1`.

#### Scenario: Mutually exclusive CLI flags and root shell wrappers
- **WHEN** `ynwa-player` is invoked directly or via `./tools/record_game.sh` / `./tools/replay.sh <recording.jsonl>`
- **THEN** `./tools/record_game.sh` forwards arguments to `ynwa-player --record`, `./tools/replay.sh` opens the `.jsonl` recording in replay mode, and invalid flag combinations (`--record --replay`, `--out` without `--record`, `--duration` with `--replay`, `--duration <= 0`, duplicate `--templates`, `> 2` positional arguments, or `--team-a`/`--team-b`/`--templates` with `--replay`) print an error to `stderr` and exit with code `1`, while `--record` streams JSON Lines output to `<out_or_~/.ynwa/games>/game_YYYYMMDD-HHMMSS[_2..].jsonl`

#### Scenario: Selecting custom team directories in Play and Record modes
- **WHEN** `ynwa-player` is invoked with `--team-a high_press --team-b deep_block --templates custom_templates`
- **THEN** it loads `<teams_path>/high_press` as `Team::A` and `<teams_path>/deep_block` as `Team::B`, resolving referenced task templates from `custom_templates` (or `templates` when `--templates` is omitted)

#### Scenario: Truncated replay step count recovery
- **WHEN** `ynwa-player` loads a crashed recording via `--replay` where `record.footer.total_steps == 0`
- **THEN** it computes `effective_steps = ceil(last_journal_timestamp / timestep) as u64` (`0` if `journal` is empty) so playback advances through all recovered events

#### Scenario: Optional ball-control sector flag in every mode
- **WHEN** `ynwa-player` is invoked with `--show-ball-control-sector` alongside `--replay <file>`, `--record`, or no mode flag
- **THEN** the flag is accepted in all three modes (default off), a repeated `--show-ball-control-sector` is rejected, and the overlay is enabled for the session

### Requirement: Simulation Pacing and Keyboard Controls

`ynwa-player` SHALL open a resizable `1200 × 900` window (`"YNWA Football Simulator"`). `Play` and `Record` start at `60.0` Hz (`timestep = 1/60` s) and advance simulation steps until `elapsed_time >= duration` (default `120.0` s; `Play` stops stepping while keeping the window open, and `Record` flushes the recording footer while keeping the window open for inspection until `Escape`); `Replay` runs at `rate = 1.0 / timestep` and stops stepping at `effective_steps`. `Space` pauses/resumes, `F11` toggles fullscreen, `Escape` exits cleanly (flushing the recording footer in `Record`), and `+`/`=`/`KP_ADD` and `-`/`KP_SUBTRACT` double/halve the playback `speed` (clamped to `0.25x`–`8x`) in `Play`, `Record`, and `Replay` modes. Changing `speed` SHALL alter only wall-clock pacing and never the simulation `timestep`.

#### Scenario: Preventing timestep drift in Record and Replay modes
- **WHEN** `+` or `-` keys are pressed in `Record` or `Replay` mode
- **THEN** the simulation `timestep` remains fixed and steps stay aligned with `RecordHeader::timestep`, while only the wall-clock playback `speed` changes

#### Scenario: Client-owned match duration termination in Play and Record modes
- **WHEN** `world.game().state().elapsed_time >= duration` is reached in `Play` or `Record` mode
- **THEN** both modes cease advancing `World::step` while continuing to render the final state, and `Record` mode additionally calls `finish_journal()` to flush the recording footer, staying open until `Escape` rather than exiting

#### Scenario: Speed is clamped to the supported range
- **WHEN** the user presses `-` repeatedly or `+` repeatedly
- **THEN** the playback speed stops at the `0.25x` lower bound and the `8x` upper bound

### Requirement: Replay Seek

`Replay` mode SHALL support seeking the playback position forward and backward by a fixed 5 seconds of match time. A seek SHALL move only the replay position: it SHALL NOT change the simulation `timestep` or the wall-clock `speed`. Forward seeks advance the running replay; backward seeks SHALL reproduce the same observable state a fresh replay reaches when stepped to the target position.

#### Scenario: Forward seek within the recording
- **WHEN** the user presses the forward-seek key (`Right`) at a replay position with at least 5 match-seconds remaining
- **THEN** the replay advances by 5 match-seconds and continues stepping from the new position

#### Scenario: Backward seek reproduces the earlier state
- **WHEN** the user presses the backward-seek key (`Left`) at a replay position at least 5 match-seconds after the start
- **THEN** the replay returns to 5 match-seconds earlier, and the resulting observable state matches a fresh replay stepped to that position within the replay equivalence tolerance

#### Scenario: Backward seek clamps to the start
- **WHEN** the user seeks backward from a position fewer than 5 match-seconds after the start
- **THEN** the replay position clamps to the first step (step `0`)

#### Scenario: Forward seek clamps to the end
- **WHEN** the user seeks forward from a position fewer than 5 match-seconds before the end
- **THEN** the replay position clamps to `total_steps` and playback stops at the recording end

#### Scenario: Seek preserves timestep and speed
- **WHEN** the user seeks forward or backward in `Replay` mode
- **THEN** the simulation `timestep` remains fixed, the wall-clock `speed` is unchanged, and the seeked-to position reproduces the same state as a step-by-step replay to that position

### Requirement: Setup-Stage Accelerated Pacing

`ynwa-player` SHALL advance the simulation at a fixed `4x` wall-clock speed while the game is in the `Setup` stage, and at normal `1x` speed during the `Play` stage, in all three modes (`Play`, `Record`, `Replay`). The acceleration SHALL change only wall-clock pacing: the simulation step and the resulting match clock, journal, and replay determinism MUST be unchanged.

#### Scenario: Setup completes in a quarter of the wall-clock time
- **WHEN** the game is in the `Setup` stage in any of `Play`, `Record`, or `Replay` mode
- **THEN** the match clock advances at `4x` wall-clock speed, so a setup stage of `N` match-seconds completes in approximately `N/4` wall-clock seconds

#### Scenario: Play resumes at normal speed
- **WHEN** the game transitions from `Setup` to `Play`
- **THEN** the player resumes `1x` pacing (real time)

#### Scenario: Acceleration does not alter the simulation
- **WHEN** the player accelerates the `Setup` stage
- **THEN** the simulation step stays fixed and the recorded journal and replayed match are identical to an unaccelerated run; only wall-clock pacing differs

### Requirement: Top-Down 2D Field Projection and Pitch/Zone Rendering

`ynwa-player` SHALL project Display Orientation 3D coordinates onto the left `65%` of the window (`margin = 20` px, uniform `scale`) via `screen_x = offset_x + x * scale` and `screen_y = offset_y + (L - z) * scale` (`Y` ignored; `Z = 0` / `Team::A` goal at **bottom**, `Z = L` / `Team::B` goal at **top**). `ArcZone`s MUST render accurately across screen Y inversion (converting negative spans via `+ TAU`).

#### Scenario: Grid checkerboard, spreadsheet labels, nets, and corner flags
- **WHEN** the pitch is rendered with uniform fit scale `min((area_w - 40)/W, (screen_h - 40)/L)`
- **THEN** alternating green grid squares, column labels `A..Z..` along the top border, row numbers `1..rows` ascending from bottom (`Z = 0`) to top (`Z = L`) along the left border, off-field goal nets, and animated corner flags are drawn

### Requirement: Pixel-Art Player Sprites and Ball Rendering

Each player SHALL render at their projected `(x, z)` screen position as a pixel-art sprite with team/goalkeeper shirt colors, tactical number, run animation when horizontal `speed > 0.5` m/s, and directional facing (`facing_back` when moving toward `+Z` at `vz > 0.5` m/s or stationary). A standalone field ball MUST be drawn ONLY when `ball_state.possessed_by.is_none()`; otherwise the ball renders attached to its possessor's sprite.

#### Scenario: Shirt colors and possessed ball occlusion by facing direction
- **WHEN** player sprites are rendered
- **THEN** shirt colors are `Team::A` `#1` black, `Team::A` outfielders red, `Team::B` `#1` yellow, `Team::B` outfielders blue; when a player possesses the ball, it renders partially behind the body when facing upfield (`facing_back`) and in front of the feet otherwise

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

### Requirement: Ball Control Sector Overlay Rendering

`ynwa-player` SHALL render the tactical ball-control forward sector as a pale-gray outline only when the `--show-ball-control-sector` command-line flag is passed; the overlay SHALL be off by default. When enabled, it SHALL be drawn in all three modes (`Play`, `Record`, `Replay`) and only while the ball is free and has a `last_possessing_team`. The outline SHALL originate at the ball, extend along the planar velocity direction, and terminate at the sector radius.

#### Scenario: Sector drawn when the flag is passed and the ball is in flight

- **WHEN** `ynwa-player` is started with `--show-ball-control-sector`, `ball_state.possessed_by` is `None`, `ball_state.last_possessing_team` is `Some(team)`, and planar ball speed is `>= 1.0` m/s
- **THEN** `ynwa-player` renders a pale-gray outline of the forward sector: two straight edges from the ball position along the velocity direction at the sector half-angle, joined by an arc at the sector radius

#### Scenario: Sector is hidden by default

- **WHEN** `ynwa-player` is started without `--show-ball-control-sector`, regardless of ball state
- **THEN** no ball-control sector outline is rendered

#### Scenario: No sector for a possessed ball

- **WHEN** `--show-ball-control-sector` is passed and `ball_state.possessed_by` is `Some(index)`
- **THEN** no ball-control sector outline is rendered, and the ball is drawn attached to its possessor

#### Scenario: No sector for a stationary or neutral free ball

- **WHEN** `--show-ball-control-sector` is passed and `ball_state.possessed_by` is `None` and either `ball_state.last_possessing_team` is `None` or planar ball speed is `< 1.0` m/s
- **THEN** no ball-control sector outline is rendered

### Requirement: Right-Hand Control Panel and Replay Events Panel

The right `35%` of the window SHALL display match telemetry: elapsed time, `PAUSED`/`Running` status, score `<team_a_display_name> <score_a> : <score_b> <team_b_display_name>`, per-team possession percentage, shots, passes, pass accuracy, tackles, tackle success, dribbles, and dribble success, and pause hint. In all modes (`Play`, `Record`, `Replay`), a scrollable `Events:` panel SHALL show every journaled `JournalEvent` with `timestamp <= elapsed_time` in journal order, expanded to fill the remaining panel height, and MUST be scrollable through the full history. The two-column `Player Decisions` table SHALL be removed.

#### Scenario: Replay event labels and scoring team inversion
- **WHEN** the `Events:` panel formats decoded `FootballEvent` entries
- **THEN** `Goal(conceding)` renders `"Goal: team <conceding.opposite()>"`, `Touchline(_, last)` renders `"Throw-in; last touch: <last>"`, `GoalLine(_, last)` renders `"Goal line; last touch: <last>"`, and `GameEnd` renders `"Match end"` (or `"(no events yet)"` before the first event)

#### Scenario: All journal event variants are shown
- **WHEN** a run or recording contains non-football `JournalEvent` variants (`DecisionAssigned`, `PossessionChange`, `KickOutcome`, `StageChange`, `RestartSet`, `DecisionsReset`, `StatUpdate`) alongside football `External` entries
- **THEN** the `Events:` panel lists all of them in journal order with `timestamp <= elapsed_time`, not only the football `External` entries

#### Scenario: Scrolling the event history
- **WHEN** the `Events:` panel has more entries than fit in its viewport
- **THEN** the mouse wheel and `Up`/`Down` keys scroll the visible window through the full history, `PgUp`/`PgDown` scroll by a full viewport, and while the panel is scrolled to the newest entry it auto-follows newly arrived events

#### Scenario: Live events appear in Play and Record modes
- **WHEN** the simulation advances in `Play` or `Record` mode
- **THEN** the `Events:` panel shows the journaled events as they occur, in the same panel position as in `Replay` mode

#### Scenario: Recording writes the file and shows events simultaneously
- **WHEN** `Record` mode runs
- **THEN** each journal event is both streamed to the `.jsonl` output file and displayed in the `Events:` panel

#### Scenario: Match statistics are shown in every mode
- **WHEN** the control panel renders in `Play`, `Record`, or `Replay` mode
- **THEN** it shows possession percentage `100 · A / (A + B)` (or `0` when both are zero), shots, passes, pass accuracy `100 · accurate / passes`, tackles, tackle success `100 · successful / tackles`, dribbles, and dribble success `100 · successful / dribbles` for both teams, recomputed from the same statistics source each frame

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
