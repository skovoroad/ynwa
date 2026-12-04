//! Determines which player possesses the ball based on proximity and player characteristics.
//!
//! Key parameters:
//! - `POSSESSION_RADIUS = 1.0m` - distance to contest the ball
//! - `TACKLE_COOLDOWN = 1.0s` - minimum interval between possession contests (prevents bounce
//!   and per-tick re-rolling of a failed tackle)
//! - `tackle_rate`: 10-100 - ability to win the ball
//!
//! Possession logic:
//! - Skipped entirely during Setup stage (ball is fixed, possession is meaningless)
//! - Only opponents can contest ball from current possessor (teammates never steal); the current
//!   owner defends possession in the contest whenever at least one opponent is within radius
//! - Free ball: all players within radius can claim it
//! - Probabilistic selection: Score = `tackle_rate × random_multiplier`, multiplier ∈ [0.5, 1.5]
//!   at temperature = 1.0; the spread shrinks proportionally at lower temperatures
//! - Possession change transitions only the new owner to `DecisionState::Requested`
//!
//! Ball state fields:
//! - `possessed_by: Option<usize>` - current owner index or None
//! - `last_possessing_team: Option<Team>` - persists during passes to track ownership,
//!   reset to None on Setup stage transition, available in Lua as `context.ball.owner_team`
//!
//! Design: randomness is delegated to the central `RngManager` via `Game`.
//! At temperature=0.0 all scores are proportional to `tackle_rate`; ties are broken
//! in favour of the current owner, then the lower index (stable sort).

use crate::game::{DecisionState, Game};
use crate::journal::{JournalEvent, JournalPlayerRef};
use crate::physics_util::distance_length;
use crate::system::System;
use uom::si::f32::Length;
use uom::si::length::meter;

const POSSESSION_RADIUS: f32 = 1.0; // meters
/// Minimum interval between possession contests.
///
/// Scenario-facing consequence: a won tackle or a failed tackle keeps every player away from the
/// ball for `1.0 s`, which is longer than the `0.6 s` a slow former owner needs to cross the `2 m`
/// contest zone, so a won tackle is not immediately reversed. Kicks use their own shorter cooldown
/// (`ActionSystem::KICK_COOLDOWN`) so short passes remain receivable.
pub(crate) const TACKLE_COOLDOWN: f32 = 1.0; // seconds

/// Ball possession system
pub struct BallPossessionSystem;

impl BallPossessionSystem {
    pub fn new() -> Self {
        Self
    }

    /// Select winner based on tackle_rate with probabilistic selection.
    /// Ties go to the current owner (so owner defense is symmetric between teams),
    /// then to the lower player index.
    fn select_winner(
        &self,
        game: &Game,
        candidates: &[usize],
        current_owner: Option<usize>,
    ) -> usize {
        if candidates.len() == 1 {
            return candidates[0];
        }

        let mut scores: Vec<(usize, f32)> = candidates
            .iter()
            .map(|&idx| {
                let tackle_rate = game.config().players[idx].tackle_rate as f32;
                let score = game.rng_manager().randomize(tackle_rate, 0.5);
                (idx, score)
            })
            .collect();

        let is_owner = |index: usize| current_owner == Some(index);
        scores.sort_by(|a, b| {
            b.1.partial_cmp(&a.1)
                .unwrap()
                .then_with(|| is_owner(b.0).cmp(&is_owner(a.0)))
                .then_with(|| a.0.cmp(&b.0))
        });
        scores[0].0
    }
}

/// Collect the players that contest the ball.
/// A free ball is contested by every player within the radius. A possessed ball is contested by
/// the current owner plus every nearby opponent; teammates of the owner never contest, and the
/// owner is included only when at least one opponent is nearby.
fn find_nearby_players(game: &Game) -> Vec<usize> {
    let ball_pos = &game.state.ball_state.position;
    let radius = Length::new::<meter>(POSSESSION_RADIUS);
    let owner = game.state.ball_state.possessed_by;
    let owner_team = owner.map(|owner_idx| game.config().players[owner_idx].team);

    let mut candidates: Vec<usize> = game
        .state
        .player_states
        .iter()
        .enumerate()
        .filter_map(|(idx, player_state)| {
            let distance = distance_length(&player_state.position, ball_pos);
            if distance > radius {
                return None;
            }
            match owner_team {
                // Teammates never contest the ball from the current owner
                Some(owner_team) if game.config().players[idx].team == owner_team => None,
                _ => Some(idx),
            }
        })
        .collect();

    if let Some(owner) = owner.filter(|_| !candidates.is_empty()) {
        let insert_at = candidates.partition_point(|&idx| idx < owner);
        candidates.insert(insert_at, owner);
    }

    candidates
}

fn journal_player_ref(game: &Game, index: usize) -> JournalPlayerRef {
    let player = &game.config().players[index];
    JournalPlayerRef {
        player_index: index,
        team: player.team,
        number: player.number,
    }
}

impl System for BallPossessionSystem {
    fn update(&mut self, game: &mut Game, timestamp: f32) {
        if matches!(
            game.state.stage,
            crate::game::GameStage::Setup(_) | crate::game::GameStage::Restart(_)
        ) {
            return;
        }

        // Skip possession determination while the kick or tackle cooldown is active
        if timestamp < game.state.ball_state.possession_cooldown_until {
            return;
        }

        // Find players near the ball: every nearby player for a free ball, otherwise nearby
        // opponents plus the current owner acting as defender.
        let candidates = find_nearby_players(game);
        if candidates.is_empty() {
            // Nobody can contest - keep current possession and the current cooldown
            return;
        }

        let current_owner = game.state.ball_state.possessed_by;
        let winner = self.select_winner(game, &candidates, current_owner);

        // Only a multi-candidate contest starts the tackle cooldown. An uncontested free-ball
        // pickup must stay contestable on the next tick.
        if candidates.len() >= 2 {
            game.state.ball_state.possession_cooldown_until = timestamp + TACKLE_COOLDOWN;

            let event = JournalEvent::PossessionContest {
                previous_owner: current_owner.map(|index| journal_player_ref(game, index)),
                candidates: candidates
                    .iter()
                    .map(|&index| journal_player_ref(game, index))
                    .collect(),
                winner: journal_player_ref(game, winner),
            };
            game.record(timestamp, event);
        }

        if Some(winner) == current_owner {
            // The owner defended possession: no transition side effects.
            return;
        }

        // Sync ball velocity with the winner.
        game.state.ball_state.velocity = game.state.player_states[winner].velocity;

        // Request a fresh decision only from the new owner when possession changes.
        game.state.player_states[winner].decision = DecisionState::Requested;

        game.assign_possession(winner, timestamp);
    }
}

impl Default for BallPossessionSystem {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
#[path = "../tests/ball_possession_tests.rs"]
mod tests;
