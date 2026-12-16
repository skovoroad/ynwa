use crate::field::zones::{Point3D, Velocity3D, ZoneGeometry};
use crate::game::{Decision, DecisionState, Game};
use crate::journal::JournalEvent;
use crate::physics_util::{
    kick_speed, kick_speed_spread, max_kick_deviation, rotate_kick_direction,
};
use crate::system::System;
use crate::systems::movement::{calculate_target_point, calculate_velocity};
use crate::team::Team;
use uom::si::angle::degree;
use uom::si::f32::Angle;
use uom::si::length::meter;

#[cfg(test)]
use uom::si::velocity::meter_per_second;

// Design: ActionSystem translates decisions into physical actions (velocity changes).
// Separates high-level decision-making from low-level physics.

/// Minimum interval between a kick and the next possession contest.
///
/// Short enough that a receiver can claim a pass that cleared the `2 m` contest zone
/// (`>= ~3.4 m` at `PASS_SPEED = 17 m/s`), long enough that the kicker cannot instantly
/// reclaim the ball he just kicked.
const KICK_COOLDOWN: f32 = 0.2; // seconds

/// Distance kept between the aim point and each goal post, in metres.
const GOAL_POST_MARGIN: f32 = 0.5;

pub struct ActionSystem;

impl ActionSystem {
    pub fn new() -> Self {
        Self
    }
}

impl System for ActionSystem {
    fn update(&mut self, game: &mut Game, timestamp: f32) {
        let player_count = game.state.player_states.len();

        for player_index in 0..player_count {
            let decision = match &game.state.player_states[player_index].decision {
                DecisionState::Pending(decision) => decision.clone(),
                DecisionState::Idle | DecisionState::Requested | DecisionState::Active(_) => {
                    continue
                }
            };

            match &decision {
                Decision::Stop => {
                    game.state.player_states[player_index].velocity = Velocity3D::default();
                }
                Decision::Run(target) => {
                    let player_def = &game.config().players[player_index];
                    let player_position = game.state.player_states[player_index].position;

                    let target_point = calculate_target_point(target, game);

                    let velocity =
                        calculate_velocity(&player_position, &target_point, player_def.speed_rate);

                    game.state.player_states[player_index].velocity = velocity;
                }
                Decision::Kick { target, speed } => {
                    if game.state.ball_state.possessed_by == Some(player_index) {
                        let shot_power = game.config().players[player_index].shot_power;
                        let capped = (*speed).min(kick_speed(shot_power));
                        launch_kick(game, player_index, *target, capped, timestamp);
                    }
                    // If player doesn't own ball, ignore kick decision (no action)
                }
                Decision::Shoot => {
                    if game.state.ball_state.possessed_by == Some(player_index) {
                        let team = game.config().players[player_index].team;
                        if let Some(aim) = opponent_goal_aim(game, team) {
                            let shot_power = game.config().players[player_index].shot_power;
                            launch_kick(game, player_index, aim, kick_speed(shot_power), timestamp);
                        }
                    }
                }
            }

            game.state.player_states[player_index].decision = DecisionState::Active(decision);
        }
    }
}

/// Samples an aim point inside the opponent goal mouth, centered at zero temperature.
fn opponent_goal_aim(game: &Game, team: Team) -> Option<Point3D> {
    let zone = game
        .config()
        .field
        .get_zone("goal", Some(team.opposite()))?;
    let ZoneGeometry::Rectangle(rect) = &zone.geometry else {
        return None;
    };
    let min_x = rect.min.x.get::<meter>();
    let max_x = rect.max.x.get::<meter>();
    let center_x = (min_x + max_x) / 2.0;
    let center_z = (rect.min.z.get::<meter>() + rect.max.z.get::<meter>()) / 2.0;
    let half_span = ((max_x - min_x) / 2.0 - GOAL_POST_MARGIN).max(0.0);
    let aim_x = center_x + game.rng_manager().randomize_range(half_span);
    Some(Point3D::from_meters(aim_x, 0.0, center_z))
}

fn launch_kick(
    game: &mut Game,
    player_index: usize,
    target_point: Point3D,
    capped_speed: f32,
    timestamp: f32,
) {
    let shot_accuracy = game.config().players[player_index].shot_accuracy;
    let ball_position = game.state.ball_state.position;

    let speed = game
        .rng_manager()
        .randomize_below(capped_speed, kick_speed_spread(shot_accuracy));
    let max_deviation_degrees = max_kick_deviation(shot_accuracy).get::<degree>();
    let deviation_degrees = game.rng_manager().randomize_range(max_deviation_degrees);
    let deviation = Angle::new::<degree>(deviation_degrees);

    let (dx, dz) = rotate_kick_direction(&target_point, &ball_position, deviation);
    game.state.ball_state.velocity =
        Velocity3D::from_meters_per_second(dx * speed, 0.0, dz * speed);

    // Release possession and start the kick cooldown so BallPossessionSystem won't
    // immediately re-assign the ball back to the kicker on the next tick.
    game.state.ball_state.possessed_by = None;
    game.state.ball_state.possession_cooldown_until = timestamp + KICK_COOLDOWN;

    let (team, number) = {
        let player_def = &game.config().players[player_index];
        (player_def.team, player_def.number)
    };
    game.record(
        timestamp,
        JournalEvent::KickOutcome {
            player_index,
            team,
            number,
            ball_velocity: game.state.ball_state.velocity,
        },
    );
}

impl Default for ActionSystem {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
#[path = "../tests/action_tests.rs"]
mod tests;
