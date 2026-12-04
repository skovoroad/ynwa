//! Tactical ball control.
//!
//! Separates "which team can expect to receive the ball next" (tactical) from
//! `BallState::last_possessing_team`, which is a refereeing concept cleared only
//! on `Setup`. A free moving ball keeps its last possessing team while at least
//! one player of that team lies ahead in the forward sector; otherwise it is free.

use crate::game::{BallState, Game};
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

/// Geometric forward sector along the ball velocity within which a teammate can receive it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BallControlSector {
    pub apex_x: f32,
    pub apex_z: f32,
    pub dir_x: f32,
    pub dir_z: f32,
    /// Half-angle in radians.
    pub half_angle: f32,
    /// Radius in meters.
    pub radius: f32,
    pub team: Team,
}

/// Sector of a free moving ball, or `None` when the ball is possessed, neutral, or stopped.
pub fn ball_control_sector(state: &BallState) -> Option<BallControlSector> {
    if state.possessed_by.is_some() {
        return None;
    }
    let team = state.last_possessing_team?;

    let vx = state.velocity.x.get::<meter_per_second>();
    let vz = state.velocity.z.get::<meter_per_second>();
    let speed_sq = vx * vx + vz * vz;
    let speed = speed_sq.sqrt();
    if speed < BALL_CONTROL_MIN_SPEED {
        return None;
    }

    Some(BallControlSector {
        apex_x: state.position.x.get::<meter>(),
        apex_z: state.position.z.get::<meter>(),
        dir_x: vx / speed,
        dir_z: vz / speed,
        half_angle: max_kick_deviation(BALL_CONTROL_REFERENCE_ACCURACY).get::<radian>(),
        radius: speed_sq / (2.0 * BALL_FRICTION_DECELERATION) + BALL_CONTROL_EXTRA_REACH_METERS,
        team,
    })
}

/// Team that tactically controls the ball, or `None` when the ball is free.
pub fn ball_control_team(game: &Game) -> Option<Team> {
    let state = game.state();

    if let Some(owner_index) = state.ball_state.possessed_by {
        return Some(game.config().players[owner_index].team);
    }

    let sector = ball_control_sector(&state.ball_state)?;
    let cos_sq = sector.half_angle.cos().powi(2);
    let radius_sq = sector.radius * sector.radius;

    for (def, player_state) in game.config().players.iter().zip(state.player_states.iter()) {
        if def.team != sector.team {
            continue;
        }
        let dx = player_state.position.x.get::<meter>() - sector.apex_x;
        let dz = player_state.position.z.get::<meter>() - sector.apex_z;
        let dist_sq = dx * dx + dz * dz;
        if dist_sq == 0.0 || dist_sq > radius_sq {
            continue;
        }
        let proj = dx * sector.dir_x + dz * sector.dir_z;
        if proj <= 0.0 {
            continue;
        }
        if proj * proj >= dist_sq * cos_sq {
            return Some(sector.team);
        }
    }

    None
}

#[cfg(test)]
#[path = "tests/ball_control_tests.rs"]
mod tests;
