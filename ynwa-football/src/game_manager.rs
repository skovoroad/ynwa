//! Manages game stage transitions and football-specific stage logic.
//!
//! GameStage enum:
//! - `Play` - normal gameplay, scripts call `make_decision()`
//! - `Setup(String)` - preparation phase; fixed set pieces assign decisions by engine, floating ones delegate to scripts; default: `Setup("start")`
//!
//! Setup stage behavior:
//! - Players start at (width/2, 0, -5) — 5m behind field edge
//! - Players marked ready when their `decision` is `Stop` (arrival detected by DecisionSystem)
//! - Automatically transitions to Play when all players are ready
//! - Ball placed at `GameState::restart_position` if set, otherwise at `ball.initial_position`
//!
//! Setup reasons and restart rules:
//! - `"kick off"` — `restart_position = None` (ball at center); used for game start and after goal
//! - `"throw in"` — floating restart; ball at the clamped crossing point, `restart_team` = opponent of last touch
//! - `"corner"` — ball at nearest corner; `restart_team` = attacking team (last touch)
//! - `"goal kick"` — ball at goal area (5.5m from goal line); `restart_team` = defending team (last touch)
//!
//! Setup decision assignment (`assign_setup_decisions`):
//! - Called before `check_player_readiness` on every Setup tick
//! - For each player in `DecisionState::Idle`, resolves the SET_PIECE_KEY for their team/position
//!   using `resolve_set_piece_key`, then assigns `DecisionState::Pending(Run)` to the restart point
//!   (if taker) or to the player's region for that key. Missing region → `last_error` set, player stays put.
//! - For "kick off", taker runs to ball initial_position (center), not to restart_position (None).
//! - Floating "throw in" resolves no key: every idle player becomes `DecisionState::Requested`
//!   so `DecisionSystem` runs its script once.
//!
//! Design decisions:
//! - `GameBuilder::new()` defaults to `GameStage::default()` = `Setup("kick off")`
//! - Tests use `GameBuilder::with_stage()` to set stage explicitly
//! - `restart_position` and `restart_team` are set in `handle_event` (before Setup ticks begin)
//!   so they survive the `last_possessing_team = None` reset that happens each Setup tick

use uom::si::length::meter;
use ynwa_core::ball_control::ball_control_team;
use ynwa_core::field::zones::{Point3D, Velocity3D};
use ynwa_core::game::{Decision, DecisionState, DecisionTarget, Game, GameStage};
use ynwa_core::journal::JournalEvent;
use ynwa_core::physics_util::distance_2d;
use ynwa_core::region::Region;
use ynwa_core::system::System;
use ynwa_core::systems::decision::util::resolve_target_point;
use ynwa_core::systems::decision::ARRIVAL_THRESHOLD_METERS;
use ynwa_core::team::Team;

use crate::events::{check_events, FootballEvent};
use crate::statistics::{BallControlEvent, FOOTBALL_STAT_EVENT_KIND};

/// `JournalEvent::External` kind used for football semantic events.
pub(crate) const FOOTBALL_EVENT_KIND: &str = "football_event";

/// Football game manager - manages football-specific game logic
pub struct FootballGameManager {
    /// Tactical control observed at the end of the previous `Play` tick.
    prev_control: Option<Team>,
}

impl FootballGameManager {
    pub fn new() -> Self {
        Self { prev_control: None }
    }
}

impl System for FootballGameManager {
    fn update(&mut self, game: &mut Game, timestamp: f32) {
        match &game.state.stage {
            GameStage::Setup(_stage_name) => {
                game.state.ball_state.position = game
                    .state
                    .restart_position
                    .unwrap_or(game.config().ball.initial_position);
                game.state.ball_state.velocity = Velocity3D::default();
                game.state.ball_state.possessed_by = None;
                game.state.ball_state.last_possessing_team = None;

                self.assign_setup_decisions(game, timestamp);
                self.enforce_defensive_clearance(game, timestamp);
                self.check_player_readiness(game);
                self.transition_to_restart_if_ready(game, timestamp);
            }
            GameStage::Restart(_) => {
                self.track_ball_control(game, timestamp);
                self.transition_to_play_when_ball_released(game, timestamp);
            }
            GameStage::Play => {
                self.track_ball_control(game, timestamp);
                if let Some(event) = check_events(game) {
                    game.record(
                        timestamp,
                        JournalEvent::External {
                            kind: FOOTBALL_EVENT_KIND.to_string(),
                            data: serde_json::to_value(&event)
                                .expect("FootballEvent must be serializable"),
                        },
                    );
                    self.handle_event(game, event, timestamp);
                    if matches!(game.state.stage, GameStage::Setup(_)) {
                        self.close_control_interval(game, timestamp);
                    }
                }
            }
        }
    }
}

impl FootballGameManager {
    /// Records control-interval delimiters for the transition observed since the previous tick.
    fn track_ball_control(&mut self, game: &mut Game, timestamp: f32) {
        let control = ball_control_team(game);

        if let Some(previous) = self.prev_control {
            if control != Some(previous) {
                self.record_ball_control(game, timestamp, BallControlEvent::Lost(previous));
            }
        }
        if control != self.prev_control {
            if let Some(team) = control {
                self.record_ball_control(game, timestamp, BallControlEvent::Achieved(team));
            }
        }

        self.prev_control = control;
    }

    /// Closes the open control interval when play stops.
    fn close_control_interval(&mut self, game: &mut Game, timestamp: f32) {
        if let Some(team) = self.prev_control.take() {
            self.record_ball_control(game, timestamp, BallControlEvent::Lost(team));
        }
    }

    fn record_ball_control(&self, game: &mut Game, timestamp: f32, event: BallControlEvent) {
        game.record(
            timestamp,
            JournalEvent::External {
                kind: FOOTBALL_STAT_EVENT_KIND.to_string(),
                data: serde_json::to_value(event).expect("BallControlEvent must be serializable"),
            },
        );
    }

    fn check_player_readiness(&self, game: &mut Game) {
        for player_state in game.state.player_states.iter_mut() {
            if player_state.is_ready {
                continue;
            }
            if matches!(
                player_state.current_decision(),
                Some(ynwa_core::game::Decision::Stop)
            ) {
                player_state.is_ready = true;
            }
        }
    }

    fn transition_to_restart_if_ready(&self, game: &mut Game, timestamp: f32) {
        if !game.state.player_states.iter().all(|p| p.is_ready) {
            return;
        }

        if self.assign_floating_extra_taker(game, timestamp) {
            return;
        }

        let GameStage::Setup(reason) = &game.state.stage else {
            return;
        };
        let reason = reason.clone();

        // Sport-agnostic `GameBuilder` leaves `restart_team` unset: with no taker there
        // is no restart kick, so fall back to the original direct `Play` transition.
        let Some(restart_team) = game.state.restart_team else {
            self.enter_play(game, timestamp);
            return;
        };

        let Some(taker) = self.identify_taker(game, &reason, restart_team) else {
            return;
        };

        let ball_position = game.state.ball_state.position;
        let taker_distance = distance_2d(&game.state.player_states[taker].position, &ball_position);
        if taker_distance > TAKER_RADIUS_METERS {
            game.state.player_states[taker].last_error = Some(format!(
                "restart taker {taker} is {taker_distance:.2} m from the ball (must be within {TAKER_RADIUS_METERS:.2} m)"
            ));
        }
        assert!(
            taker_distance <= TAKER_RADIUS_METERS,
            "restart taker {taker} is {taker_distance:.2} m from the ball (must be within {TAKER_RADIUS_METERS:.2} m)"
        );

        // Hand the ball to the taker and let only them decide the restart kick.
        for (index, player_state) in game.state.player_states.iter_mut().enumerate() {
            player_state.decision = if index == taker {
                DecisionState::Requested
            } else {
                DecisionState::Idle
            };
        }
        game.assign_possession(taker, timestamp);

        let stage = GameStage::Restart(reason);
        game.state.stage = stage.clone();
        game.record(timestamp, JournalEvent::StageChange { stage });
    }

    /// Finds the restart taker of `restart_team` for the given `reason`.
    fn identify_taker(&self, game: &Game, reason: &str, restart_team: Team) -> Option<usize> {
        if reason == "throw in" {
            // The extra-pass-selected player: the closest restart_team player to the ball.
            return closest_restart_team_player(game, restart_team, game.state.ball_state.position)
                .map(|(index, _)| index);
        }

        let field_width = game.config().field.width().get::<meter>();
        for (index, player_def) in game.config().players.iter().enumerate() {
            if player_def.team != restart_team {
                continue;
            }
            let key = resolve_set_piece_key(
                reason,
                player_def.team,
                Some(restart_team),
                game.state.restart_position,
                field_width,
            )?;
            if player_def.set_piece_roles.contains(key) {
                return Some(index);
            }
        }
        None
    }

    /// Sets every player `Requested` and enters `Play`.
    fn enter_play(&self, game: &mut Game, timestamp: f32) {
        for player_state in &mut game.state.player_states {
            player_state.decision = DecisionState::Requested;
        }
        game.state.stage = GameStage::Play;
        game.record(
            timestamp,
            JournalEvent::StageChange {
                stage: GameStage::Play,
            },
        );
    }

    /// After the taker's `Kick` releases the ball (`possessed_by == None`), wake every
    /// player and enter `Play`.
    fn transition_to_play_when_ball_released(&self, game: &mut Game, timestamp: f32) {
        if game.state.ball_state.possessed_by.is_some() {
            return;
        }
        self.enter_play(game, timestamp);
    }

    /// Sends the closest player of the restart team to the ball when a floating
    /// set piece ends with nobody within `TAKER_RADIUS_METERS` of it.
    ///
    /// Returns `true` when a taker was assigned and `Setup` must stay active.
    fn assign_floating_extra_taker(&self, game: &mut Game, timestamp: f32) -> bool {
        let GameStage::Setup(reason) = &game.state.stage else {
            return false;
        };
        if reason != "throw in" {
            return false;
        }
        let (Some(restart_team), Some(restart_position)) =
            (game.state.restart_team, game.state.restart_position)
        else {
            return false;
        };

        let Some((index, distance)) =
            closest_restart_team_player(game, restart_team, restart_position)
        else {
            return false;
        };
        if distance <= TAKER_RADIUS_METERS {
            return false;
        }

        let player_team = game.config().players[index].team;
        let number = game.config().players[index].number;
        let decision = Decision::Run(DecisionTarget::Point(restart_position));

        let player_state = &mut game.state.player_states[index];
        player_state.is_ready = false;
        player_state.decision = DecisionState::Pending(decision.clone());

        game.record(
            timestamp,
            JournalEvent::DecisionAssigned {
                player_index: index,
                team: player_team,
                number,
                decision,
                reason: None,
            },
        );
        true
    }

    fn assign_setup_decisions(&self, game: &mut Game, timestamp: f32) {
        let reason = match &game.state.stage {
            GameStage::Setup(r) => r.clone(),
            _ => return,
        };

        // Floating set pieces have no fixed tactical key: ask every idle player's script
        // to position itself, and let `DecisionSystem` fill in the concrete decision.
        if reason == "throw in" {
            for player_state in game.state.player_states.iter_mut() {
                if matches!(player_state.decision, DecisionState::Idle) {
                    player_state.decision = DecisionState::Requested;
                }
            }
            return;
        }

        let restart_position = game.state.restart_position;
        let restart_team = game.state.restart_team;
        let ball_initial = game.config().ball.initial_position;
        let field_width = game.config().field.width().get::<meter>();
        let player_count = game.config().players.len();

        for i in 0..player_count {
            if !matches!(game.state.player_states[i].decision, DecisionState::Idle) {
                continue;
            }

            let player_team = game.config().players[i].team;
            let player_number = game.config().players[i].number;
            let key = match resolve_set_piece_key(
                &reason,
                player_team,
                restart_team,
                restart_position,
                field_width,
            ) {
                Some(k) => k,
                None => {
                    game.state.player_states[i].last_error =
                        Some(format!("unknown setup reason '{}'", reason));
                    continue;
                }
            };

            let is_taker = game.config().players[i].set_piece_roles.contains(key);

            let decision = if is_taker {
                // Taker runs to the ball: restart_position if set, otherwise center (kick off).
                let target = restart_position.unwrap_or(ball_initial);
                Decision::Run(DecisionTarget::Point(target))
            } else {
                match game.config().players[i].tactical_positions.get(key) {
                    Some(cell) => Decision::Run(DecisionTarget::Region(Region::new(*cell, *cell))),
                    None => {
                        game.state.player_states[i].last_error =
                            Some(format!("missing region for set-piece key '{}'", key));
                        continue;
                    }
                }
            };

            game.state.player_states[i].decision = DecisionState::Pending(decision.clone());
            game.record(
                timestamp,
                JournalEvent::DecisionAssigned {
                    player_index: i,
                    team: player_team,
                    number: player_number,
                    decision,
                    reason: None,
                },
            );
        }
    }

    /// Pushes every defending player found inside the set-piece clearance radius
    /// back to `R_min` from the restart spot.
    fn enforce_defensive_clearance(&self, game: &mut Game, timestamp: f32) {
        let GameStage::Setup(reason) = &game.state.stage else {
            return;
        };
        let (Some(restart_team), Some(clearance)) =
            (game.state.restart_team, clearance_radius(reason))
        else {
            return;
        };

        let origin = game
            .state
            .restart_position
            .unwrap_or(game.config().ball.initial_position);
        let field_width = game.config().field.width().get::<meter>();
        let field_length = game.config().field.length().get::<meter>();
        let grid_dims = game.config().field.grid_dimensions();
        let player_count = game.config().players.len();

        for index in 0..player_count {
            let player_def = &game.config().players[index];
            if player_def.team == restart_team {
                continue;
            }
            let player_team = player_def.team;
            let number = player_def.number;

            let violating_point = {
                let player_state = &game.state.player_states[index];
                match player_state.current_decision() {
                    Some(Decision::Stop) => Some(player_state.position),
                    Some(decision) => resolve_target_point(decision, field_width, grid_dims),
                    None => None,
                }
            };
            let Some(point) = violating_point else {
                continue;
            };
            if distance_2d(&point, &origin) >= clearance {
                continue;
            }

            let pushed = pushed_point(
                point,
                origin,
                clearance + ARRIVAL_THRESHOLD_METERS,
                player_team,
                field_width,
                field_length,
            );
            let decision = Decision::Run(DecisionTarget::Point(pushed));

            game.state.player_states[index].is_ready = false;
            game.state.player_states[index].decision = DecisionState::Pending(decision.clone());
            game.record(
                timestamp,
                JournalEvent::DecisionAssigned {
                    player_index: index,
                    team: player_team,
                    number,
                    decision,
                    reason: None,
                },
            );
        }
    }

    fn handle_event(&self, game: &mut Game, event: FootballEvent, timestamp: f32) {
        match event {
            FootballEvent::Goal(team) => {
                // `team` is the owner of the goal that was scored into — the scorer is the opponent
                let scorer = team.opposite();
                game.state
                    .team_stats
                    .entry(scorer)
                    .or_default()
                    .increment("score", 1.0);
                game.record(
                    timestamp,
                    JournalEvent::StatUpdate {
                        team: scorer,
                        key: "score".to_string(),
                        delta: 1.0,
                    },
                );

                for player_state in game.state.player_states.iter_mut() {
                    player_state.is_ready = false;
                    player_state.decision = DecisionState::Idle;
                }
                game.record(timestamp, JournalEvent::DecisionsReset);

                game.state.restart_position = None;
                game.state.restart_team = Some(team); // team that conceded restarts from center
                game.record(
                    timestamp,
                    JournalEvent::RestartSet {
                        restart_position: None,
                        restart_team: Some(team),
                    },
                );

                let stage = GameStage::Setup("kick off".to_string());
                game.state.stage = stage.clone();
                game.record(timestamp, JournalEvent::StageChange { stage });
            }
            FootballEvent::Touchline(position, last_team) => {
                for player_state in game.state.player_states.iter_mut() {
                    player_state.is_ready = false;
                    player_state.decision = DecisionState::Idle;
                }
                game.record(timestamp, JournalEvent::DecisionsReset);

                let restart_team = last_team.opposite();
                let field_width = game.config().field.width().get::<meter>();
                let field_length = game.config().field.length().get::<meter>();
                let restart_position = Point3D::from_meters(
                    position.x.get::<meter>().clamp(0.0, field_width),
                    0.0,
                    position.z.get::<meter>().clamp(0.0, field_length),
                );
                game.state.restart_position = Some(restart_position);
                game.state.restart_team = Some(restart_team);
                game.record(
                    timestamp,
                    JournalEvent::RestartSet {
                        restart_position: Some(restart_position),
                        restart_team: Some(restart_team),
                    },
                );

                let stage = GameStage::Setup("throw in".to_string());
                game.state.stage = stage.clone();
                game.record(timestamp, JournalEvent::StageChange { stage });
            }
            FootballEvent::GoalLine(position, last_team) => {
                for player_state in game.state.player_states.iter_mut() {
                    player_state.is_ready = false;
                    player_state.decision = DecisionState::Idle;
                }
                game.record(timestamp, JournalEvent::DecisionsReset);

                let field_length = game.config().field.length().get::<meter>();
                let field_width = game.config().field.width().get::<meter>();
                let ball_z = position.z.get::<meter>();

                // Team B attacks toward z=0 (Team A's goal); Team A attacks toward z=field_length.
                let attacking_team = if ball_z < field_length / 2.0 {
                    Team::B
                } else {
                    Team::A
                };

                if last_team == attacking_team {
                    let goal_kick_z = if ball_z < field_length / 2.0 {
                        GOAL_KICK_OFFSET
                    } else {
                        field_length - GOAL_KICK_OFFSET
                    };
                    let restart_position =
                        Point3D::from_meters(field_width / 2.0, 0.0, goal_kick_z);
                    let restart_team = last_team.opposite(); // defending team takes goal kick
                    game.state.restart_position = Some(restart_position);
                    game.state.restart_team = Some(restart_team);
                    game.record(
                        timestamp,
                        JournalEvent::RestartSet {
                            restart_position: Some(restart_position),
                            restart_team: Some(restart_team),
                        },
                    );

                    let stage = GameStage::Setup("goal kick".to_string());
                    game.state.stage = stage.clone();
                    game.record(timestamp, JournalEvent::StageChange { stage });
                } else {
                    let restart_position = nearest_corner(position, field_width, field_length);
                    game.state.restart_position = Some(restart_position);
                    game.state.restart_team = Some(attacking_team); // attacking team takes corner
                    game.record(
                        timestamp,
                        JournalEvent::RestartSet {
                            restart_position: Some(restart_position),
                            restart_team: Some(attacking_team),
                        },
                    );

                    let stage = GameStage::Setup("corner".to_string());
                    game.state.stage = stage.clone();
                    game.record(timestamp, JournalEvent::StageChange { stage });
                }
            }
        }
    }
}

// Standard goal kick distance from the goal line (FIFA: 5.5m = 6 yards)
const GOAL_KICK_OFFSET: f32 = 5.5;

/// Distance from the ball within which a floating set piece already has a taker.
const TAKER_RADIUS_METERS: f32 = 1.0;

/// Below this distance the push-out direction is undefined.
const COINCIDENT_EPSILON: f32 = 1e-4;

/// Slack allowed when checking whether a clamped push-out still reaches its target radius.
const CLEARANCE_EPSILON: f32 = 1e-4;

/// Minimum defender distance from the restart spot for a given set-piece reason.
fn clearance_radius(reason: &str) -> Option<f32> {
    match reason {
        "throw in" => Some(2.0),
        "corner" | "kick off" | "goal kick" => Some(9.15),
        _ => None,
    }
}

/// Returns the index and 2D distance of the `restart_team` player closest to `point`.
/// Lowest index wins ties because later equal distances do not replace the best.
fn closest_restart_team_player(
    game: &Game,
    restart_team: Team,
    point: Point3D,
) -> Option<(usize, f32)> {
    let mut closest: Option<(usize, f32)> = None;
    for (index, player_def) in game.config().players.iter().enumerate() {
        if player_def.team != restart_team {
            continue;
        }
        let distance = distance_2d(&game.state.player_states[index].position, &point);
        if closest.is_none_or(|(_, best)| distance < best) {
            closest = Some((index, distance));
        }
    }
    closest
}

/// Point at `target_radius` from `origin`, clamped to the pitch, with fallbacks
/// for a coincident defender and for a boundary that would shorten the push.
fn pushed_point(
    point: Point3D,
    origin: Point3D,
    target_radius: f32,
    defender_team: Team,
    field_width: f32,
    field_length: f32,
) -> Point3D {
    let direction = unit_direction(origin, point).unwrap_or_else(|| {
        unit_direction(
            origin,
            own_goal_center(defender_team, field_width, field_length),
        )
        .unwrap_or((1.0, 0.0))
    });

    let candidate = clamp_to_pitch(
        point_along(origin, direction, target_radius),
        field_width,
        field_length,
    );
    if distance_2d(&candidate, &origin) + CLEARANCE_EPSILON >= target_radius {
        return candidate;
    }

    let pitch_center = Point3D::on_ground(field_width / 2.0, field_length / 2.0);
    match unit_direction(origin, pitch_center) {
        Some(direction) => point_along(origin, direction, target_radius),
        None => candidate,
    }
}

fn own_goal_center(team: Team, field_width: f32, field_length: f32) -> Point3D {
    let z = match team {
        Team::A => 0.0,
        Team::B => field_length,
    };
    Point3D::on_ground(field_width / 2.0, z)
}

fn unit_direction(from: Point3D, to: Point3D) -> Option<(f32, f32)> {
    let dx = to.x.get::<meter>() - from.x.get::<meter>();
    let dz = to.z.get::<meter>() - from.z.get::<meter>();
    let length = (dx * dx + dz * dz).sqrt();
    (length >= COINCIDENT_EPSILON).then(|| (dx / length, dz / length))
}

fn point_along(origin: Point3D, (dx, dz): (f32, f32), distance: f32) -> Point3D {
    Point3D::on_ground(
        origin.x.get::<meter>() + dx * distance,
        origin.z.get::<meter>() + dz * distance,
    )
}

fn clamp_to_pitch(point: Point3D, field_width: f32, field_length: f32) -> Point3D {
    Point3D::on_ground(
        point.x.get::<meter>().clamp(0.0, field_width),
        point.z.get::<meter>().clamp(0.0, field_length),
    )
}

/// Maps a setup reason + runtime state to the SET_PIECE_KEY for a specific player.
///
/// Returns `None` for unknown reasons — caller should treat this as an error.
/// "own/opp": whether restart_team == player_team.
/// "left/right": from the player's perspective (Team B's left is Team A's right).
///
/// Team A attacks toward z=field_length; Team A's left is low x, right is high x.
/// Team B attacks toward z=0; Team B's left is high x, right is low x.
pub(crate) fn resolve_set_piece_key(
    reason: &str,
    player_team: Team,
    restart_team: Option<Team>,
    restart_position: Option<Point3D>,
    field_width: f32,
) -> Option<&'static str> {
    let is_own = restart_team.map(|t| t == player_team).unwrap_or(false);

    match reason {
        "kick off" => Some(if is_own {
            "kick off own"
        } else {
            "kick off opp"
        }),
        "goal kick" => Some(if is_own {
            "goal kick own"
        } else {
            "goal kick opp"
        }),
        "corner" => {
            let pos = restart_position.unwrap_or_default();
            let ball_x = pos.x.get::<meter>();
            let is_left = if player_team == Team::A {
                ball_x < field_width / 2.0
            } else {
                ball_x >= field_width / 2.0
            };
            Some(match (is_own, is_left) {
                (true, true) => "corner own left",
                (true, false) => "corner own right",
                (false, true) => "corner opp left",
                (false, false) => "corner opp right",
            })
        }
        _ => None,
    }
}

fn nearest_corner(pos: Point3D, field_width: f32, field_length: f32) -> Point3D {
    let corners = [
        (0.0_f32, 0.0_f32),
        (field_width, 0.0),
        (0.0, field_length),
        (field_width, field_length),
    ];
    let (cx, cz) = corners
        .iter()
        .copied()
        .min_by(|&(ax, az), &(bx, bz)| {
            let da = (ax - pos.x.get::<meter>()).powi(2) + (az - pos.z.get::<meter>()).powi(2);
            let db = (bx - pos.x.get::<meter>()).powi(2) + (bz - pos.z.get::<meter>()).powi(2);
            da.partial_cmp(&db).unwrap()
        })
        .unwrap();
    Point3D::from_meters(cx, 0.0, cz)
}

impl Default for FootballGameManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
#[path = "tests/game_manager_tests.rs"]
mod tests;
