# Spec Delta

## MODIFIED Requirements

### Requirement: Journal Expectation Per-Type Schema and Matching Rules

`scenario.toml` `[expect]` SHALL accept `journal_match = "exact" | "subsequence"` (default `"exact"`), optional `stop` (`when = "stage"|"event"|"journal"|"steps"|"time"`, with optional `steps: u64` on `"stage"|"event"|"time"` and required `steps: u64` on `"steps"`), and `[[expect.journal]]` entries tagged by `type` with optional `at: f32` (`|actual - expected| <= timestep.max(1e-4)`). Omitted fields act as wildcards. `decision_assigned.decision` compares the kind (`"Stop"|"Run"|"Kick"`); a present `decision_assigned.target` MUST additionally match the recorded decision's target.

#### Scenario: Per-`type` optional and required fields in `[[expect.journal]]`
- **WHEN** non-empty `[[expect.journal]]` entries are validated and matched against recorded `JournalEntry` items
- **THEN** `decision_assigned` accepts `player?: {team, number}`, `decision?: "Stop"|"Run"|"Kick"`, `target?: { kind = "point", point = {x, y, z} } | { kind = "cell", cell = "M22" } | { kind = "region", region = "A1:B2" } | { kind = "ball" }` (compared against the recorded `Run` target or `Kick` point; `Stop` carries no target), `reason?: String | "none"` (where `"none"` asserts the recorded reason is absent), `at?: f32`; `possession_change` accepts `possessed_by?: {team, number} | "none"`, `last_possessing_team?: "A"|"B"|"none"`, `at?: f32`; `kick_outcome` accepts `player?: {team, number}`, `ball_velocity?: {x, y, z}`, `at?: f32`; and `decisions_reset` accepts `at?: f32`
- **AND** `stage_change` accepts `stage?: "Play"|"Setup"`, `setup_reason?: String` (bare `setup_reason` without `stage` also pins `Setup(reason)`), `at?: f32`; `restart_set` accepts `position?: {x, y, z} | "none"` (where `"none"` asserts the restart position is absent/center), `team?: "A"|"B"|"none"`, `at?: f32`; `stat_update` accepts `team?: "A"|"B"`, `key?: String`, `delta?: f64`, `at?: f32`; `football_event` requires `event: "Goal"|"Touchline"|"GoalLine"` with optional `team?: "A"|"B"` and `at?: f32`; and `ball_control_event` accepts `control?: "achieved"|"lost"`, `team?: "A"|"B"`, `at?: f32`, matching the decoded `BallControlEvent` payload of the recorded `External` entry

#### Scenario: Journal-event stop criteria in `[[run.stop]]` and `[expect.stop]`
- **WHEN** a `[[run.stop]]` entry uses `when = "journal"` with a `type` (e.g. `kick_outcome` or `possession_change`) and optional matcher fields, and the run stops on it
- **THEN** the run stops on the first step whose new journal entries contain a matching `JournalEvent`, and a matching `[expect.stop]` (`when = "journal"`) records the terminating event
