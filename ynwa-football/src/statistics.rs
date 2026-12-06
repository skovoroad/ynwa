//! Match statistics derived from the event journal.

use serde::{Deserialize, Serialize};
use ynwa_core::game::{Decision, GameStage, GameState};
use ynwa_core::journal::{JournalEntry, JournalEvent};
use ynwa_core::team::Team;

/// `JournalEvent::External` kind used for ball control interval events.
pub const FOOTBALL_STAT_EVENT_KIND: &str = "ball_control_event";

/// Prefix of `DecisionAssigned.reason` for a shot at the opponent's goal.
const KICK_TO_GOAL_REASON: &str = "kick_to_goal";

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
    pub shots: u32,
    pub passes: u32,
    pub accurate_passes: u32,
    pub tackles: u32,
    pub successful_tackles: u32,
    pub dribbles: u32,
    pub successful_dribbles: u32,
}

/// Statistics of both teams over a match.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MatchStats {
    pub team_a: TeamStats,
    pub team_b: TeamStats,
}

impl MatchStats {
    pub fn team(&self, team: Team) -> TeamStats {
        match team {
            Team::A => self.team_a,
            Team::B => self.team_b,
        }
    }
}

/// Derives per-team match statistics from the ordered journal up to `now`,
/// ignoring entries recorded after it.
pub fn compute_match_stats(journal: &[JournalEntry], now: f32) -> MatchStats {
    let mut accumulator = StatsAccumulator::new();
    for entry in journal.iter().take_while(|entry| entry.timestamp <= now) {
        accumulator.observe(entry.timestamp, &entry.event);
    }
    accumulator.stats(now)
}

/// Writes the computed statistics into `GameState::team_stats`.
pub fn apply_match_stats_to_state(state: &mut GameState, stats: &MatchStats) {
    for team in [Team::A, Team::B] {
        let team_stats = stats.team(team);
        let target = state.team_stats.entry(team).or_default();
        target.set("possession_time", team_stats.possession_time as f64);
        target.set("shots", team_stats.shots as f64);
        target.set("passes", team_stats.passes as f64);
        target.set("accurate_passes", team_stats.accurate_passes as f64);
        target.set("tackles", team_stats.tackles as f64);
        target.set("successful_tackles", team_stats.successful_tackles as f64);
        target.set("dribbles", team_stats.dribbles as f64);
        target.set("successful_dribbles", team_stats.successful_dribbles as f64);
    }
}

fn team_index(team: Team) -> usize {
    match team {
        Team::A => 0,
        Team::B => 1,
    }
}

/// Folds journal events into match statistics one at a time.
#[derive(Debug, Clone, Default)]
pub struct StatsAccumulator {
    teams: [TeamStats; 2],
    open_possession: Option<(Team, f32)>,
    pending_passes: [u32; 2],
}

impl StatsAccumulator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn observe(&mut self, timestamp: f32, event: &JournalEvent) {
        match event {
            JournalEvent::External { kind, data } if kind == FOOTBALL_STAT_EVENT_KIND => {
                if let Ok(control) = serde_json::from_value::<BallControlEvent>(data.clone()) {
                    self.observe_control(timestamp, control);
                }
            }
            JournalEvent::DecisionAssigned {
                team,
                decision: Decision::Kick { .. },
                reason: Some(reason),
                ..
            } => {
                let tally = &mut self.teams[team_index(*team)];
                if reason.starts_with(KICK_TO_GOAL_REASON) {
                    tally.shots += 1;
                }
                if reason.starts_with(PASS_REASON) {
                    tally.passes += 1;
                    self.pending_passes[team_index(*team)] += 1;
                }
            }
            JournalEvent::PossessionChange {
                possessed_by_team, ..
            } => {
                for team in [Team::A, Team::B] {
                    let index = team_index(team);
                    if *possessed_by_team == Some(team) {
                        self.teams[index].accurate_passes += self.pending_passes[index];
                    }
                    self.pending_passes[index] = 0;
                }
            }
            JournalEvent::StageChange {
                stage: GameStage::Setup(_),
            } => self.pending_passes = [0; 2],
            JournalEvent::PossessionContest {
                previous_owner: Some(owner),
                winner,
                ..
            } => {
                let defending = &mut self.teams[team_index(owner.team.opposite())];
                defending.tackles += 1;
                if winner.team != owner.team {
                    defending.successful_tackles += 1;
                }

                let carrying = &mut self.teams[team_index(owner.team)];
                carrying.dribbles += 1;
                if winner == owner {
                    carrying.successful_dribbles += 1;
                }
            }
            _ => {}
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

    /// Statistics as of `now`, closing the currently open control interval at `now`.
    pub fn stats(&self, now: f32) -> MatchStats {
        let mut teams = self.teams;
        if let Some((team, started)) = self.open_possession {
            teams[team_index(team)].possession_time += now - started;
        }
        MatchStats {
            team_a: teams[team_index(Team::A)],
            team_b: teams[team_index(Team::B)],
        }
    }
}

#[cfg(test)]
#[path = "tests/statistics_tests.rs"]
mod tests;
