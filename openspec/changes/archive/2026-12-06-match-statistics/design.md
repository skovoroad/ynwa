# Design

## Context

The journal is the canonical event-sourced record: `DecisionAssigned` (with `reason`), `PossessionChange`, `PossessionContest`, `KickOutcome`, `StageChange`, and `External`. Only `score` is currently counted (`FootballGameManager::handle_event` on `Goal`, plus `StatUpdate`). The footer (`RecordFooter::from_state`) snapshots `team_stats` at finalization. Stats therefore need no new journal wire contract: discrete facts are already journaled, and possession is captured by new `External` `BallControlAchieved` / `BallControlLost` events that delimit control intervals (see proposal.md - Why).

## Goals / Non-Goals

**Goals:**
- One pure, deterministic statistics source over the journal, reused by live UI, replay UI, and footer.
- Every tick with tactical control is attributed to exactly one team; only genuinely free-ball time is excluded.
- Keep `ynwa-core` sport-agnostic: no core changes (the feature rides on `External` events and `team_stats`).

**Non-Goals:**
- No per-player statistics (only team stats requested).
- No new core `JournalEvent` variants; `BallControlAchieved` / `BallControlLost` are football data inside `External`.
- No change to `ball_control_team` semantics.

## Decisions

### Statistics computed from the journal, not accumulated live

`compute_match_stats(journal: &[JournalEntry], now: f32) -> MatchStats` in `ynwa-football` derives everything by replaying the ordered events up to `now`; entries recorded after `now` are ignored, matching the footer and replay callers that pass a journal prefix. Rationale: one implementation, deterministic, and identical in live and replay; the journal already carries every needed fact.

Alternative considered: a live accumulator system writing `team_stats` each tick. Rejected: it duplicates logic in live and replay and splits possession (state-derived) from discrete stats (event-derived).

### Classify kicks by `DecisionAssigned.reason`

- shot: `reason` starts with `"kick_to_goal"`;
- pass attempt: `reason` starts with `"pass_to_"`.

This follows the existing `stdlib.lua` reason conventions and needs no target geometry. `KickOutcome` is deliberately not used for classification because it carries no reason.

### Pass accuracy resolution

For each pass attempt, scan forward for the next `PossessionChange`; accurate iff its `possessed_by_team` equals the passer's team. A `StageChange` into `Setup` (out of bounds) before any possession change resolves the attempt as inaccurate. Consecutive unexecuted kick decisions are an accepted edge case (scripts guard with `i_have_ball`).

### Tackle attribution

A `PossessionContest` with `previous_owner = Some(owner)` is one tackle attempt for `owner.team.opposite()`. It is successful iff `winner.team != owner.team`. `previous_owner = None` (loose-ball duel) is not a tackle.

### Dribble attribution

The same `PossessionContest` is one dribble attempt for `owner.team`. It is successful iff `winner == previous_owner`: the carrier won the duel and retained the ball (`winner.team != owner.team` and `winner == previous_owner` are complements because only opponents contest a possessed ball). A loose-ball duel counts as neither a tackle nor a dribble. Consequently, for owned duels a team's `dribbles` equals the opponent's `tackles`, and each duel increments exactly one of `successful_tackles` (defender) and `successful_dribbles` (carrier). "Dribble" is the name of a won duelling event, not a modelled carry past an opponent.

### Control interval tracking in FootballGameManager

`FootballGameManager` keeps `prev_control: Option<Team>` and, in its `Restart` and `Play` branches, records `External { kind: "ball_control_event", data: BallControlEvent }` from the current state (observed at the end of the previous tick, since the manager runs first):

- `BallControlLost { A }` when `prev_control == Some(A)` and `ball_control_team(game) != Some(A)` (covers `Some -> None` and the direct `Some(A) -> Some(B)` tackle);
- `BallControlAchieved { B }` when `ball_control_team(game) == Some(B)` and `prev_control != Some(B)`; no physical touch is required, so a revived free ball rolling toward a teammate and restart possession both open intervals;
- `BallControlLost { A }` when the manager transitions the stage into `Setup` while `prev_control == Some(A)` (stoppage closes the open interval).

Consequently every tick with `ball_control_team(game) == Some(team)` lies inside exactly one delimited interval for `team`, and `Setup` ticks lie outside any interval.

A controlled-pass reception (`prev_control == Some(A)` and `ball_control_team(game) == Some(A)`) emits nothing, so the interval stays uninterrupted. Every event is recorded with a one-tick lag because the manager runs before the tick's action and physics systems.

Rationale for the manager over a new post-physics system: it already records football `External` events, keeps the documented 6-system pipeline, and the one-tick lag is negligible and deterministic for a percentage stat. `BallPossessionSystem` is not used because control loss is caused by kicks and physics (which run after it), not by possession contests, and it is sport-agnostic core.

### Possession time from control intervals

`compute_match_stats` builds possession time purely from `BallControlAchieved` / `BallControlLost`: an `Achieved { team }` opens an interval, the next `Lost { team }` closes it, and the final open interval closes at `now`. A `Lost` with no open interval and an `Achieved` for an already-open team are no-ops. Because `Achieved` also fires on tactical revival without a touch, the time between `Lost` and the next `Achieved` is exactly the time the ball is free. `PossessionChange`, `KickOutcome`, and `StageChange` are not consulted for possession.

### Footer materialization

A helper writes the computed `MatchStats` into `GameState.team_stats` under keys `possession_time`, `shots`, `passes`, `accurate_passes`, `tackles`, `successful_tackles`, `dribbles`, and `successful_dribbles`. Callers (`ynwa-player` `run_record`, `ynwa-simulator` runner) invoke `compute_match_stats(events, final_elapsed_time)` then the helper immediately before `finish_journal()`. No footer schema change.

### Incremental display vs full recompute

`compute_match_stats` is O(n); live UI at 60 fps over a growing buffer is O(n²) overall, so `ynwa-player` uses an incremental `StatsAccumulator` that folds only newly observed events each step. Replay playback reuses the same accumulator; replay seeks recompute from the journal slice. Both share the event-classification logic with `compute_match_stats`.

## Risks / Trade-offs

- [Reason-string coupling] Stats depend on `stdlib.lua` reason prefixes; a user script could emit other reasons. -> Acceptable: the definitions are explicit in the spec; non-matching kicks are simply not counted as shots/passes.
- [Footer path duplication] Both `ynwa-player` and `ynwa-simulator` must materialize stats before finalization. -> Mitigated by a single shared helper in `ynwa-football`.
- [Sector-boundary churn] `ball_control_team` can flip for a tick when a player crosses the sector edge or ball speed crosses `1.0` m/s, producing short `Lost`/`Achieved` pairs. -> Deterministic; measured on a 120 s match: 16 intervals, two shorter than `0.2` s.

## Test strategy

Unit tests trace to `match-statistics` scenarios:

- `statistics_tests.rs`: control-interval integration (scenario "Possession time sums control intervals"), free-ball exclusion, duplicate control-event idempotency, shot/pass classification, accurate vs inaccurate pass, tackle attribution (success/failure/loose-ball), dribble attribution (retained/lost/loose-ball), footer key materialization.
- `game_manager_tests.rs`: `BallControlLost`/`BallControlAchieved` emitted per the journaling scenarios (loose kick, physical pickup, controlled pass no loss, controlled-pass reception no achievement, tackle, revival without a touch records an achievement, restart possession opens an interval, stoppage).
- `ynwa-player/ui_tests.rs`: stats panel renders possession %, pass accuracy, tackle success, and dribble success; zero-denominator handling (scenario "Match statistics are shown in every mode").
- `ynwa-simulator`/record integration test: footer `team_stats` contains the eight keys (scenario "Footer carries final match statistics").

Edge cases: both possession times zero -> `0%`; `passes == 0` -> no division by zero; a pass resolved by `StageChange` before any `PossessionChange`; tackle contest won by the owner.
