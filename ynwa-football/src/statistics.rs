//! Match statistics derived from the event journal.

use crate::events::FootballEvent;
use crate::game_manager::FOOTBALL_EVENT_KIND;
use serde::{Deserialize, Serialize};
use uom::si::length::meter;
use ynwa_core::game::{Decision, GameStage, GameState, PlayerDef};
use ynwa_core::journal::{JournalEntry, JournalEvent, JournalPlayerRef};
use ynwa_core::team::Team;

/// `JournalEvent::External` kind used for ball control interval events.
pub const FOOTBALL_STAT_EVENT_KIND: &str = "ball_control_event";

/// Prefix of `DecisionAssigned.reason` for a pass attempt.
const PASS_REASON: &str = "pass_to_";

/// Begin or end of a tactical ball control interval.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BallControlEvent {
    Achieved(Team),
    Lost(Team),
}

/// Statistics of one team over a match.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TeamStats {
    pub possession_time: f32,
    pub play_time: f32,
    pub shots: u32,
    pub passes: u32,
    pub accurate_passes: u32,
    pub tackles: u32,
    pub successful_tackles: u32,
    pub dribbles: u32,
    pub successful_dribbles: u32,
    pub corners: u32,
    pub throw_ins: u32,
    pub goal_kicks: u32,
    pub recoveries: u32,
    pub turnovers: u32,
    pub saves: u32,
}

/// Statistics of one player over a match.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PlayerStats {
    pub touches: u32,
    pub possession_time: f32,
    pub goals: u32,
    pub assists: u32,
    pub shots: u32,
    pub passes: u32,
    pub accurate_passes: u32,
    pub passes_received: u32,
    pub tackles: u32,
    pub successful_tackles: u32,
    pub dribbles: u32,
    pub successful_dribbles: u32,
    pub recoveries: u32,
    pub turnovers: u32,
    pub saves: u32,
}

/// Statistics of both teams and every player over a match.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MatchStats {
    pub team_a: TeamStats,
    pub team_b: TeamStats,
    pub players: Vec<PlayerStats>,
}

impl MatchStats {
    pub fn team(&self, team: Team) -> TeamStats {
        match team {
            Team::A => self.team_a,
            Team::B => self.team_b,
        }
    }
}

/// Derives per-team and per-player match statistics from the ordered journal up to `now`,
/// ignoring entries recorded after it.
pub fn compute_match_stats(
    journal: &[JournalEntry],
    players: &[PlayerDef],
    now: f32,
) -> MatchStats {
    let mut accumulator = StatsAccumulator::new(players);
    for entry in journal.iter().take_while(|entry| entry.timestamp <= now) {
        accumulator.observe(entry.timestamp, &entry.event);
    }
    accumulator.stats(now)
}

/// Writes the computed statistics into `GameState::team_stats` and `GameState::player_stats`.
pub fn apply_match_stats_to_state(state: &mut GameState, stats: &MatchStats, now: f32) {
    let GameState {
        team_stats: state_team_stats,
        player_stats: state_player_stats,
        player_states,
        ..
    } = state;
    let total_possession =
        stats.team_a.possession_time as f64 + stats.team_b.possession_time as f64;
    let now = now as f64;

    for team in [Team::A, Team::B] {
        let team_stats = stats.team(team);
        let goals = state_team_stats
            .get(&team)
            .map(|set| set.get("score"))
            .unwrap_or(0.0);
        let possession_pct = pct(team_stats.possession_time as f64, total_possession);
        let play_time_pct = pct(team_stats.play_time as f64, now);
        let pass_accuracy_pct = pct(team_stats.accurate_passes as f64, team_stats.passes as f64);
        let tackle_success_pct = pct(
            team_stats.successful_tackles as f64,
            team_stats.tackles as f64,
        );
        let dribble_success_pct = pct(
            team_stats.successful_dribbles as f64,
            team_stats.dribbles as f64,
        );
        let shot_conversion_pct = pct(goals, team_stats.shots as f64);

        let target = state_team_stats.entry(team).or_default();
        target.set("score", goals);
        target.set("possession_time", team_stats.possession_time as f64);
        target.set("play_time", team_stats.play_time as f64);
        target.set("shots", team_stats.shots as f64);
        target.set("passes", team_stats.passes as f64);
        target.set("accurate_passes", team_stats.accurate_passes as f64);
        target.set("tackles", team_stats.tackles as f64);
        target.set("successful_tackles", team_stats.successful_tackles as f64);
        target.set("dribbles", team_stats.dribbles as f64);
        target.set("successful_dribbles", team_stats.successful_dribbles as f64);
        target.set("corners", team_stats.corners as f64);
        target.set("throw_ins", team_stats.throw_ins as f64);
        target.set("goal_kicks", team_stats.goal_kicks as f64);
        target.set("recoveries", team_stats.recoveries as f64);
        target.set("turnovers", team_stats.turnovers as f64);
        target.set("saves", team_stats.saves as f64);
        target.set("possession_pct", possession_pct);
        target.set("play_time_pct", play_time_pct);
        target.set("pass_accuracy_pct", pass_accuracy_pct);
        target.set("tackle_success_pct", tackle_success_pct);
        target.set("dribble_success_pct", dribble_success_pct);
        target.set("shot_conversion_pct", shot_conversion_pct);
    }

    for (index, player_stats) in stats.players.iter().enumerate() {
        let Some(target) = state_player_stats.get_mut(index) else {
            continue;
        };
        let distance_covered = player_states
            .get(index)
            .map(|player| player.telemetry.play_distance.get::<meter>() as f64)
            .unwrap_or(0.0);
        let pass_accuracy_pct = pct(
            player_stats.accurate_passes as f64,
            player_stats.passes as f64,
        );
        let tackle_success_pct = pct(
            player_stats.successful_tackles as f64,
            player_stats.tackles as f64,
        );
        let dribble_success_pct = pct(
            player_stats.successful_dribbles as f64,
            player_stats.dribbles as f64,
        );
        let shot_conversion_pct = pct(player_stats.goals as f64, player_stats.shots as f64);

        target.set("touches", player_stats.touches as f64);
        target.set("possession_time", player_stats.possession_time as f64);
        target.set("goals", player_stats.goals as f64);
        target.set("assists", player_stats.assists as f64);
        target.set("shots", player_stats.shots as f64);
        target.set("passes", player_stats.passes as f64);
        target.set("accurate_passes", player_stats.accurate_passes as f64);
        target.set("passes_received", player_stats.passes_received as f64);
        target.set("tackles", player_stats.tackles as f64);
        target.set("successful_tackles", player_stats.successful_tackles as f64);
        target.set("dribbles", player_stats.dribbles as f64);
        target.set(
            "successful_dribbles",
            player_stats.successful_dribbles as f64,
        );
        target.set("recoveries", player_stats.recoveries as f64);
        target.set("turnovers", player_stats.turnovers as f64);
        target.set("saves", player_stats.saves as f64);
        target.set("distance_covered", distance_covered);
        target.set("pass_accuracy_pct", pass_accuracy_pct);
        target.set("tackle_success_pct", tackle_success_pct);
        target.set("dribble_success_pct", dribble_success_pct);
        target.set("shot_conversion_pct", shot_conversion_pct);
    }
}

fn pct(numerator: f64, denominator: f64) -> f64 {
    if denominator <= 0.0 {
        0.0
    } else {
        100.0 * numerator / denominator
    }
}

fn team_index(team: Team) -> usize {
    match team {
        Team::A => 0,
        Team::B => 1,
    }
}

fn is_pass_reason(reason: &str) -> bool {
    reason.starts_with(PASS_REASON) || reason.contains(" | pass_to_")
}

#[derive(Debug, Clone, Copy)]
struct PlayerMeta {
    team: Team,
    number: u32,
}

#[derive(Debug, Clone, Copy)]
struct PendingPass {
    passer_index: usize,
    team: Team,
}

#[derive(Debug, Clone, Copy)]
struct ActivePossession {
    player_index: usize,
    team: Option<Team>,
    started: f32,
}

#[derive(Debug, Clone, Copy)]
struct PendingShot {
    team: Team,
}

#[derive(Debug, Clone, Copy)]
struct OutOfBounds {
    last_team: Team,
    player_index: Option<usize>,
}

#[derive(Debug, Clone, Copy)]
struct ImplicitRecovery {
    player_index: usize,
    team: Option<Team>,
    timestamp: f32,
}

/// Folds journal events into match statistics one at a time.
#[derive(Debug, Clone, Default)]
pub struct StatsAccumulator {
    teams: [TeamStats; 2],
    players: Vec<PlayerStats>,
    player_meta: Vec<PlayerMeta>,
    stage: Option<GameStage>,
    open_possession: Option<(Team, f32)>,
    open_play: Option<f32>,
    pending_restart_team: Option<Team>,
    pending_pass: Option<PendingPass>,
    pending_shot: Option<PendingShot>,
    pending_out_of_bounds: Option<OutOfBounds>,
    pending_implicit_recovery: Option<ImplicitRecovery>,
    skip_recovery_for: Option<usize>,
    active_possession: Option<ActivePossession>,
    last_touch_player: Option<usize>,
    last_touch_team: Option<Team>,
    last_assist_candidate: [Option<(usize, usize)>; 2],
}

impl StatsAccumulator {
    pub fn new(players: &[PlayerDef]) -> Self {
        Self {
            players: vec![PlayerStats::default(); players.len()],
            player_meta: players
                .iter()
                .map(|player| PlayerMeta {
                    team: player.team,
                    number: player.number,
                })
                .collect(),
            ..Self::default()
        }
    }

    fn player_team(&self, index: usize) -> Option<Team> {
        self.player_meta.get(index).map(|meta| meta.team)
    }

    fn player_number(&self, index: usize) -> Option<u32> {
        self.player_meta.get(index).map(|meta| meta.number)
    }

    fn in_play(&self) -> bool {
        matches!(self.stage, None | Some(GameStage::Play))
    }

    pub fn observe(&mut self, timestamp: f32, event: &JournalEvent) {
        match event {
            JournalEvent::External { kind, data } if kind == FOOTBALL_STAT_EVENT_KIND => {
                if let Ok(control) = serde_json::from_value::<BallControlEvent>(data.clone()) {
                    self.observe_control(timestamp, control);
                }
            }
            JournalEvent::External { kind, data } if kind == FOOTBALL_EVENT_KIND => {
                if let Ok(football_event) = serde_json::from_value::<FootballEvent>(data.clone()) {
                    self.observe_football_event(timestamp, football_event);
                }
            }
            JournalEvent::DecisionAssigned {
                player_index,
                team,
                decision: Decision::Shoot,
                ..
            } => {
                self.teams[team_index(*team)].shots += 1;
                if let Some(player) = self.players.get_mut(*player_index) {
                    player.shots += 1;
                }
                self.pending_shot = Some(PendingShot { team: *team });
            }
            JournalEvent::DecisionAssigned {
                player_index,
                team,
                decision: Decision::Kick { .. },
                reason: Some(reason),
                ..
            } => {
                if is_pass_reason(reason) {
                    self.teams[team_index(*team)].passes += 1;
                    if let Some(player) = self.players.get_mut(*player_index) {
                        player.passes += 1;
                    }
                    self.pending_pass = Some(PendingPass {
                        passer_index: *player_index,
                        team: *team,
                    });
                }
            }
            JournalEvent::PossessionChange {
                possessed_by,
                possessed_by_team,
                ..
            } => self.observe_possession_change(timestamp, *possessed_by, *possessed_by_team),
            JournalEvent::KickOutcome {
                player_index, team, ..
            } => self.observe_kick_outcome(timestamp, *player_index, *team),
            JournalEvent::RestartSet { restart_team, .. } => {
                if let Some(out_of_bounds) = self.pending_out_of_bounds.take() {
                    if *restart_team != Some(out_of_bounds.last_team) {
                        self.teams[team_index(out_of_bounds.last_team)].turnovers += 1;
                        if let Some(player_index) = out_of_bounds.player_index {
                            if let Some(player) = self.players.get_mut(player_index) {
                                player.turnovers += 1;
                            }
                        }
                    }
                    self.pending_pass = None;
                }
                self.pending_restart_team = *restart_team;
            }
            JournalEvent::StageChange { stage } => self.observe_stage_change(timestamp, stage),
            JournalEvent::PossessionContest {
                previous_owner,
                candidates,
                winner,
            } => self.observe_contest(previous_owner.as_ref(), candidates, winner),
            _ => {}
        }
    }

    fn observe_possession_change(
        &mut self,
        timestamp: f32,
        possessed_by: Option<usize>,
        possessed_by_team: Option<Team>,
    ) {
        let Some(receiver) = possessed_by else {
            self.close_active_possession(timestamp);
            return;
        };
        if self
            .active_possession
            .is_some_and(|active| active.player_index == receiver)
        {
            return;
        }
        self.pending_implicit_recovery = None;

        let previous_team = self.active_possession.and_then(|active| active.team);
        self.close_active_possession(timestamp);
        let receiver_team = possessed_by_team.or_else(|| self.player_team(receiver));
        if let Some(player) = self.players.get_mut(receiver) {
            player.touches += 1;
        }
        self.active_possession = Some(ActivePossession {
            player_index: receiver,
            team: receiver_team,
            started: timestamp,
        });
        self.last_touch_player = Some(receiver);
        self.last_touch_team = receiver_team;

        if let Some(shot) = self.pending_shot.take() {
            if receiver_team == Some(shot.team.opposite())
                && self.player_number(receiver) == Some(1)
            {
                if let Some(team) = receiver_team {
                    self.teams[team_index(team)].saves += 1;
                    if let Some(player) = self.players.get_mut(receiver) {
                        player.saves += 1;
                    }
                }
            }
        }

        let resolved_pass = self.pending_pass.take();
        let skip_recovery = self.skip_recovery_for.take();
        self.last_assist_candidate = [None; 2];
        if let Some(pass) = resolved_pass {
            if receiver_team == Some(pass.team) {
                if receiver != pass.passer_index {
                    self.teams[team_index(pass.team)].accurate_passes += 1;
                    if let Some(player) = self.players.get_mut(pass.passer_index) {
                        player.accurate_passes += 1;
                    }
                    if let Some(player) = self.players.get_mut(receiver) {
                        player.passes_received += 1;
                    }
                    self.last_assist_candidate[team_index(pass.team)] =
                        Some((pass.passer_index, receiver));
                }
            } else {
                self.teams[team_index(pass.team)].turnovers += 1;
                if let Some(player) = self.players.get_mut(pass.passer_index) {
                    player.turnovers += 1;
                }
            }
        }

        if skip_recovery != Some(receiver) && self.in_play() {
            let recovered = match resolved_pass {
                Some(pass) if receiver_team == Some(pass.team) => false,
                Some(_) => true,
                None => !matches!(previous_team, Some(team) if Some(team) == receiver_team),
            };
            if recovered {
                if let Some(team) = receiver_team {
                    self.teams[team_index(team)].recoveries += 1;
                }
                if let Some(player) = self.players.get_mut(receiver) {
                    player.recoveries += 1;
                }
                if self.stage.is_none() {
                    self.pending_implicit_recovery = Some(ImplicitRecovery {
                        player_index: receiver,
                        team: receiver_team,
                        timestamp,
                    });
                }
            }
        }
    }

    fn observe_kick_outcome(&mut self, timestamp: f32, player_index: usize, team: Team) {
        if self
            .active_possession
            .is_some_and(|active| active.player_index == player_index)
        {
            self.close_active_possession(timestamp);
        }
        self.last_touch_player = Some(player_index);
        self.last_touch_team = Some(team);
    }

    fn observe_stage_change(&mut self, timestamp: f32, stage: &GameStage) {
        self.stage = Some(stage.clone());
        match stage {
            GameStage::Play => {
                self.pending_implicit_recovery = None;
                if self.open_play.is_none() {
                    self.open_play = Some(timestamp);
                }
            }
            GameStage::Setup(reason) => {
                self.pending_implicit_recovery = None;
                self.close_play(timestamp);
                if let Some(team) = self.pending_restart_team.take() {
                    match reason.as_str() {
                        "corner" => self.teams[team_index(team)].corners += 1,
                        "throw in" => self.teams[team_index(team)].throw_ins += 1,
                        "goal kick" => self.teams[team_index(team)].goal_kicks += 1,
                        _ => {}
                    }
                }
                self.close_active_possession(timestamp);
                if let Some(pass) = self.pending_pass.take() {
                    self.teams[team_index(pass.team)].turnovers += 1;
                    if let Some(player) = self.players.get_mut(pass.passer_index) {
                        player.turnovers += 1;
                    }
                }
                self.pending_shot = None;
                self.pending_out_of_bounds = None;
                self.skip_recovery_for = None;
                self.last_assist_candidate = [None; 2];
            }
            GameStage::Restart(_) => {
                if let Some(recovery) = self.pending_implicit_recovery.take() {
                    if recovery.timestamp == timestamp {
                        if let Some(team) = recovery.team {
                            let team_stats = &mut self.teams[team_index(team)];
                            team_stats.recoveries = team_stats.recoveries.saturating_sub(1);
                        }
                        if let Some(player) = self.players.get_mut(recovery.player_index) {
                            player.recoveries = player.recoveries.saturating_sub(1);
                        }
                    }
                }
                self.close_play(timestamp);
            }
        }
    }

    fn observe_contest(
        &mut self,
        previous_owner: Option<&JournalPlayerRef>,
        candidates: &[JournalPlayerRef],
        winner: &JournalPlayerRef,
    ) {
        let Some(owner) = previous_owner else {
            if self.in_play() {
                self.teams[team_index(winner.team)].recoveries += 1;
                if let Some(player) = self.players.get_mut(winner.player_index) {
                    player.recoveries += 1;
                }
            }
            self.skip_recovery_for = Some(winner.player_index);
            return;
        };

        let defending_team = owner.team.opposite();
        let retained = winner == owner;
        let defending = &mut self.teams[team_index(defending_team)];
        defending.tackles += 1;
        if winner.team != owner.team {
            defending.successful_tackles += 1;
        }

        let carrying = &mut self.teams[team_index(owner.team)];
        carrying.dribbles += 1;
        if retained {
            carrying.successful_dribbles += 1;
        } else {
            carrying.turnovers += 1;
        }

        for candidate in candidates {
            if candidate.team == defending_team {
                if let Some(player) = self.players.get_mut(candidate.player_index) {
                    player.tackles += 1;
                }
            }
        }
        if winner.team != owner.team {
            if let Some(player) = self.players.get_mut(winner.player_index) {
                player.successful_tackles += 1;
            }
        }
        if let Some(player) = self.players.get_mut(owner.player_index) {
            player.dribbles += 1;
            if retained {
                player.successful_dribbles += 1;
            } else {
                player.turnovers += 1;
            }
        }
        self.skip_recovery_for = if retained {
            None
        } else {
            Some(winner.player_index)
        };
    }

    fn observe_football_event(&mut self, timestamp: f32, event: FootballEvent) {
        match event {
            FootballEvent::Goal(conceding_team) => {
                let scoring_team = conceding_team.opposite();
                if self.last_touch_team == Some(scoring_team) {
                    if let Some(scorer) = self.last_touch_player {
                        if let Some(player) = self.players.get_mut(scorer) {
                            player.goals += 1;
                        }
                        if let Some((passer, receiver)) =
                            self.last_assist_candidate[team_index(scoring_team)]
                        {
                            if receiver == scorer && passer != scorer {
                                if let Some(player) = self.players.get_mut(passer) {
                                    player.assists += 1;
                                }
                            }
                        }
                    }
                } else if let Some((passer, _receiver)) =
                    self.last_assist_candidate[team_index(scoring_team)]
                {
                    if let Some(player) = self.players.get_mut(passer) {
                        player.assists += 1;
                    }
                }
                self.close_active_possession(timestamp);
                self.last_assist_candidate = [None; 2];
                self.pending_pass = None;
                self.pending_shot = None;
                self.last_touch_player = None;
                self.last_touch_team = None;
            }
            FootballEvent::Touchline(_, last_team) | FootballEvent::GoalLine(_, last_team) => {
                self.pending_out_of_bounds = Some(OutOfBounds {
                    last_team,
                    player_index: self.out_of_bounds_toucher(last_team),
                });
            }
        }
    }

    fn out_of_bounds_toucher(&self, last_team: Team) -> Option<usize> {
        if let Some(pass) = self.pending_pass {
            if pass.team == last_team {
                return Some(pass.passer_index);
            }
        }
        if self.last_touch_team == Some(last_team) {
            self.last_touch_player
        } else {
            None
        }
    }

    fn observe_control(&mut self, timestamp: f32, control: BallControlEvent) {
        match control {
            BallControlEvent::Achieved(team) => {
                if self.open_possession.is_none() {
                    self.open_possession = Some((team, timestamp));
                }
            }
            BallControlEvent::Lost(team) => {
                if let Some((open_team, started)) = self.open_possession {
                    if open_team == team {
                        self.teams[team_index(team)].possession_time += timestamp - started;
                        self.open_possession = None;
                    }
                }
            }
        }
    }

    fn close_active_possession(&mut self, timestamp: f32) {
        if let Some(active) = self.active_possession.take() {
            if let Some(player) = self.players.get_mut(active.player_index) {
                player.possession_time += timestamp - active.started;
            }
        }
    }

    fn close_play(&mut self, timestamp: f32) {
        if let Some(started) = self.open_play.take() {
            let elapsed = timestamp - started;
            for team in &mut self.teams {
                team.play_time += elapsed;
            }
        }
    }

    /// Statistics as of `now`, closing open intervals at `now`.
    pub fn stats(&self, now: f32) -> MatchStats {
        let mut teams = self.teams;
        let mut players = self.players.clone();
        if let Some((team, started)) = self.open_possession {
            teams[team_index(team)].possession_time += now - started;
        }
        if let Some(started) = self.open_play {
            let elapsed = now - started;
            for team in &mut teams {
                team.play_time += elapsed;
            }
        }
        if let Some(active) = self.active_possession {
            if let Some(player) = players.get_mut(active.player_index) {
                player.possession_time += now - active.started;
            }
        }
        MatchStats {
            team_a: teams[team_index(Team::A)],
            team_b: teams[team_index(Team::B)],
            players,
        }
    }
}

#[cfg(test)]
#[path = "tests/statistics_tests.rs"]
mod tests;
