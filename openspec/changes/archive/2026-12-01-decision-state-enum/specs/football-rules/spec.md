# Spec Delta

## MODIFIED Requirements

### Requirement: FootballGameManager Event Transitions and Restart Assignment

When `check_events` yields an event in `Play`, `FootballGameManager` SHALL first emit `JournalEvent::External { kind: "football_event", data }` (`{"event": "goal"|"touchline"|"goal_line", "team": "A"|"B"}`) and then apply stage/restart transitions: `Goal`, `Touchline`, and `GoalLine` reset all players (`is_ready = false`, `decision = DecisionState::Idle`, emitting `DecisionsReset`), emit `RestartSet` and `StageChange`, and enter `Setup(reason)`.

#### Scenario: Restart parameters for Goal, Touchline, Goal Kick, and Corner
- **WHEN** `FootballGameManager` handles a boundary or scoring event on pitch `(W, L)`
- **THEN** `Goal(conceding)` increments `team_stats[conceding.opposite()]["score"]` by `1.0` (`StatUpdate`) and sets `Setup("kick off")` with `restart_position = None`, `restart_team = Some(conceding)`
- **AND** `Touchline(pos, last)` sets `Setup("throw in")` at `pos` with `restart_team = Some(last.opposite())`
- **AND** `GoalLine(pos, last)` (with `attacking = B` if `pos.z < L/2` else `A`) sets `Setup("goal kick")` at `(W/2, 0, 5.5)` or `(W/2, 0, L - 5.5)` with `restart_team = Some(last.opposite())` when `last == attacking`, or `Setup("corner")` at nearest corner `{(0,0,0), (W,0,0), (0,0,L), (W,0,L)}` with `restart_team = Some(attacking)` when `last != attacking`
- **AND** all players are reset to `DecisionState::Idle` (not `Requested`) so `DecisionSystem` does not preempt `assign_setup_decisions` on the transition tick, and `restart_position` and `restart_team` are latched before `Setup` ticks clear `ball_state.last_possessing_team = None`

### Requirement: FootballGameManager Setup Orchestration and Readiness Transition

On every `Setup(reason)` tick, `FootballGameManager` SHALL pin the ball to `restart_position.unwrap_or(ball.initial_position)` (`velocity = 0`, free ownership, `last_possessing_team = None`), assign `DecisionState::Pending(Run)` for every player in `DecisionState::Idle` from `tactical.toml`/`"on_ball"`, and mark players with `Stop` decision `is_ready = true`. When all players are ready, it SHALL transition all players to `DecisionState::Requested` and enter `Play`.

#### Scenario: Perspective-aware set-piece key resolution and Play transition
- **WHEN** `FootballGameManager` assigns `Setup(reason)` targets on pitch `(W, L)`
- **THEN** key resolution computes `ownership = "own"` iff `restart_team == Some(player_team)` else `"opp"` (at initial kickoff `restart_team == None`, so both teams resolve `"kick off opp"`), `side = "left"` iff `(A: x < W/2, B: x >= W/2)` else `"right"`, and `half = "own"` iff `(A: z < L/2, B: z >= L/2)` else `"opp"`, forming `"{reason} {ownership}"`, `"corner {ownership} {side}"`, or `"throw in {ownership} {half} {side}"`
- **AND** valid targets transition `Idle -> DecisionState::Pending(decision)` and emit `DecisionAssigned { reason: None }`, and once every player reaches `Stop` (`is_ready == true`), all players transition to `DecisionState::Requested` and `StageChange { stage: Play }` is emitted

#### Scenario: Unknown setup reason or missing tactical region error handling
- **WHEN** `Setup(reason)` key resolution fails for an unknown `reason` or a non-taker lacks a region for the resolved key
- **THEN** `player_states[i].last_error` is populated, `player_states[i].decision` remains `DecisionState::Idle` (so `DecisionSystem` does not invoke scripts or overwrite `last_error`), and `is_ready` remains `false`

