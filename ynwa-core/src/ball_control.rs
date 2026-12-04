//! Tactical ball control.
//!
//! Separates "which team can expect to receive the ball next" (tactical) from
//! `BallState::last_possessing_team`, which is a refereeing concept cleared only
//! on `Setup`. A free moving ball keeps its last possessing team while at least
//! one player of that team lies ahead in the forward sector; otherwise it is free.

use crate::game::Game;
use crate::physics_util::{max_kick_deviation, BALL_FRICTION_DECELERATION};
use crate::team::Team;
use uom::si::angle::radian;
use uom::si::length::meter;
use uom::si::velocity::meter_per_second;

/// Minimum planar ball speed (m/s) at which a free ball can still be controlled.
pub const BALL_CONTROL_MIN_SPEED: f32 = 1.0;

/// Reference shot accuracy used to derive the forward-sector half-angle.
pub const BALL_CONTROL_REFERENCE_ACCURACY: u32 = 50;

/// Extra reach (m) added to the rolling stopping distance for the sector radius.
pub const BALL_CONTROL_EXTRA_REACH_METERS: f32 = 5.0;

/// Team that tactically controls the ball, or `None` when the ball is free.
pub fn ball_control_team(game: &Game) -> Option<Team> {
    let state = game.state();

    if let Some(owner_index) = state.ball_state.possessed_by {
        return Some(game.config().players[owner_index].team);
    }

    let team = state.ball_state.last_possessing_team?;

    let vx = state.ball_state.velocity.x.get::<meter_per_second>();
    let vz = state.ball_state.velocity.z.get::<meter_per_second>();
    let speed_sq = vx * vx + vz * vz;
    let speed = speed_sq.sqrt();
    if speed < BALL_CONTROL_MIN_SPEED {
        return None;
    }

    let max_dist = speed_sq / (2.0 * BALL_FRICTION_DECELERATION) + BALL_CONTROL_EXTRA_REACH_METERS;
    let max_dist_sq = max_dist * max_dist;
    let dir_x = vx / speed;
    let dir_z = vz / speed;
    let cos_sq = max_kick_deviation(BALL_CONTROL_REFERENCE_ACCURACY)
        .get::<radian>()
        .cos()
        .powi(2);

    let ball_x = state.ball_state.position.x.get::<meter>();
    let ball_z = state.ball_state.position.z.get::<meter>();

    for (def, player_state) in game.config().players.iter().zip(state.player_states.iter()) {
        if def.team != team {
            continue;
        }
        let dx = player_state.position.x.get::<meter>() - ball_x;
        let dz = player_state.position.z.get::<meter>() - ball_z;
        let dist_sq = dx * dx + dz * dz;
        if dist_sq == 0.0 || dist_sq > max_dist_sq {
            continue;
        }
        let proj = dx * dir_x + dz * dir_z;
        if proj <= 0.0 {
            continue;
        }
        if proj * proj >= dist_sq * cos_sq {
            return Some(team);
        }
    }

    None
}

#[cfg(test)]
#[path = "tests/ball_control_tests.rs"]
mod tests;
