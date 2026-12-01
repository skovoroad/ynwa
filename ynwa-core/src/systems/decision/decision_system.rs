use crate::game::{Decision, DecisionState, DecisionTarget, Game, GameStage};
use crate::journal::JournalEvent;
use crate::physics_util::distance_2d;
use crate::region::GridCell;
use crate::system::System;
use std::fmt;
use uom::si::length::meter;

use super::convert_decision_to_display_orientation;
use super::util::resolve_target_point;

/// Distance threshold (metres) at which a running player is considered to have reached their target.
/// Applied every tick in both Setup and Play stages to stop the player immediately,
/// without waiting for the next script invocation (which may be seconds away).
pub const ARRIVAL_THRESHOLD_METERS: f32 = 0.5;

// Design: DecisionSystem delegates decision-making to DecisionMaker implementations.
// This separates coordination (when to decide) from strategy (what to decide).

/// Errors that can occur during decision-making
#[derive(Debug, Clone)]
pub enum DecisionError {
    ScriptError(String),
    Timeout(String),
    RuntimeError(String),
}

impl fmt::Display for DecisionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecisionError::ScriptError(msg) => write!(f, "Script error: {}", msg),
            DecisionError::Timeout(msg) => write!(f, "Timeout: {}", msg),
            DecisionError::RuntimeError(msg) => write!(f, "Runtime error: {}", msg),
        }
    }
}

impl std::error::Error for DecisionError {}

pub trait DecisionMaker {
    fn make_decision(
        &mut self,
        game: &Game,
        player_index: usize,
    ) -> Result<(Decision, Option<String>), DecisionError>;
}

/// Temporary stub - generates random run decisions until real AI is implemented
pub struct PlaceholderDecisionMaker;

impl PlaceholderDecisionMaker {
    pub fn new() -> Self {
        Self
    }
}

/// Maps a raw random value in `[0, 1]` to a uniform 1-based index in `1..=count`.
fn raw_value_to_index(value: f32, count: u32) -> u32 {
    ((value * count as f32) as u32 + 1).clamp(1, count)
}

impl DecisionMaker for PlaceholderDecisionMaker {
    fn make_decision(
        &mut self,
        game: &Game,
        _player_index: usize,
    ) -> Result<(Decision, Option<String>), DecisionError> {
        let grid_dims = game.config().field.grid_dimensions();
        let rng = game.rng_manager();
        let col = raw_value_to_index(rng.next(), grid_dims.columns);
        let row = raw_value_to_index(rng.next(), grid_dims.rows);
        let cell =
            GridCell::new(col, row).map_err(|e| DecisionError::RuntimeError(e.to_string()))?;

        Ok((Decision::Run(DecisionTarget::GridCell(cell)), None))
    }
}

impl Default for PlaceholderDecisionMaker {
    fn default() -> Self {
        Self::new()
    }
}

pub struct DecisionSystem {
    decision_maker: Box<dyn DecisionMaker>,
    on_error: fn(&DecisionError, usize) -> Option<Decision>,
}

impl DecisionSystem {
    pub fn new() -> Self {
        Self {
            decision_maker: Box::new(PlaceholderDecisionMaker),
            on_error: Self::default_error_handler,
        }
    }

    pub fn with_decision_maker(mut self, decision_maker: Box<dyn DecisionMaker>) -> Self {
        self.decision_maker = decision_maker;
        self
    }

    // for now just for tests
    pub fn with_error_handler(
        mut self,
        handler: fn(&DecisionError, usize) -> Option<Decision>,
    ) -> Self {
        self.on_error = handler;
        self
    }

    fn default_error_handler(error: &DecisionError, player_index: usize) -> Option<Decision> {
        eprintln!("Player {} decision error: {}", player_index, error);
        None // No decision on error by default
    }
}

impl Default for DecisionSystem {
    fn default() -> Self {
        Self::new()
    }
}

impl System for DecisionSystem {
    fn update(&mut self, game: &mut Game, timestamp: f32) {
        let player_count = game.state.player_states.len();

        for player_index in 0..player_count {
            if stop_on_arrival(game, player_index, timestamp) {
                continue;
            }

            // Only a `Requested` player is entitled to a script call. `Idle` means the
            // manager has not asked (or an error left the slot empty); `Pending`/`Active`
            // are owned by the action pipeline until it finishes or the timer wakes them.
            if !matches!(
                game.state.player_states[player_index].decision,
                DecisionState::Requested
            ) {
                continue;
            }

            let decision_result = self.decision_maker.make_decision(game, player_index);
            let (decision_result, stage_error) =
                enforce_stage_allowlist(decision_result, &game.state.stage);

            match decision_result {
                Ok((decision, reason)) => {
                    let field_width = game.config().field.width().get::<meter>();
                    let field_length = game.config().field.length().get::<meter>();
                    let grid_dims = game.config().field.grid_dimensions();
                    let player_team = game.config().players[player_index].team;
                    let player_number = game.config().players[player_index].number;

                    let display_decision = convert_decision_to_display_orientation(
                        &decision,
                        player_team,
                        field_width,
                        field_length,
                        grid_dims,
                    );

                    {
                        let player_state = &mut game.state.player_states[player_index];
                        player_state.decision = DecisionState::Pending(display_decision.clone());
                        player_state.decision_reason = reason.clone();
                        player_state.last_decision_time = timestamp;
                        player_state.last_error = stage_error;
                    }
                    game.record(
                        timestamp,
                        JournalEvent::DecisionAssigned {
                            player_index,
                            team: player_team,
                            number: player_number,
                            decision: display_decision,
                            reason,
                        },
                    );
                }
                Err(error) => {
                    handle_decision_error(self.on_error, game, player_index, &error, timestamp);
                }
            }
        }
    }
}

type DecisionOutcome = Result<(Decision, Option<String>), DecisionError>;

/// Rejects non-positioning decisions during `GameStage::Setup(_)`, falling back
/// to `Decision::Stop` with an error message while leaving `Play` and `Err` untouched.
fn enforce_stage_allowlist(
    decision_result: DecisionOutcome,
    stage: &GameStage,
) -> (DecisionOutcome, Option<String>) {
    match decision_result {
        Ok((decision, _))
            if matches!(stage, GameStage::Setup(_))
                && !matches!(decision, Decision::Run(_) | Decision::Stop) =>
        {
            let err = format!("Non-positioning decision {decision:?} is not allowed during Setup");
            (Ok((Decision::Stop, None)), Some(err))
        }
        other => (other, None),
    }
}

/// Overrides an assigned `Run` decision with `Stop` as soon as the player reaches
/// its target, without calling the script. This prevents overshooting caused by the
/// gap between reaction-rate ticks (up to 3 s at low reaction_rate).
///
/// Returns `true` when the player was stopped and the caller must skip the script call.
fn stop_on_arrival(game: &mut Game, player_index: usize, timestamp: f32) -> bool {
    let decision = match &game.state.player_states[player_index].decision {
        DecisionState::Pending(decision) | DecisionState::Active(decision) => decision.clone(),
        DecisionState::Idle | DecisionState::Requested => return false,
    };

    let field_width = game.config().field.width().get::<meter>();
    let field_length = game.config().field.length().get::<meter>();
    let grid_dims = game.config().field.grid_dimensions();

    let Some(target) = resolve_target_point(&decision, field_width, grid_dims) else {
        return false;
    };

    let player_pos = game.state.player_states[player_index].position;
    if distance_2d(&player_pos, &target) >= ARRIVAL_THRESHOLD_METERS {
        return false;
    }

    let player_team = game.config().players[player_index].team;
    let player_number = game.config().players[player_index].number;
    let stop = convert_decision_to_display_orientation(
        &Decision::Stop,
        player_team,
        field_width,
        field_length,
        grid_dims,
    );

    game.state.player_states[player_index].decision = DecisionState::Pending(stop.clone());
    game.record(
        timestamp,
        JournalEvent::DecisionAssigned {
            player_index,
            team: player_team,
            number: player_number,
            decision: stop,
            reason: None,
        },
    );

    true
}

/// Applies an error from `DecisionMaker`: the handler may supply a fallback decision,
/// otherwise the player returns to `Idle`. The attempt always updates `last_decision_time`
/// so `PlayerReactionSystem` rate-limits the next call instead of retrying every tick.
fn handle_decision_error(
    on_error: fn(&DecisionError, usize) -> Option<Decision>,
    game: &mut Game,
    player_index: usize,
    error: &DecisionError,
    timestamp: f32,
) {
    let error_message = error.to_string();
    let error_decision = on_error(error, player_index);

    let field_width = game.config().field.width().get::<meter>();
    let field_length = game.config().field.length().get::<meter>();
    let grid_dims = game.config().field.grid_dimensions();
    let player_team = game.config().players[player_index].team;
    let player_number = game.config().players[player_index].number;

    let converted_error_decision = error_decision.map(|decision| {
        convert_decision_to_display_orientation(
            &decision,
            player_team,
            field_width,
            field_length,
            grid_dims,
        )
    });

    {
        let player_state = &mut game.state.player_states[player_index];
        player_state.decision = match &converted_error_decision {
            Some(decision) => DecisionState::Pending(decision.clone()),
            None => DecisionState::Idle,
        };
        player_state.decision_reason = None;
        player_state.last_decision_time = timestamp;
        player_state.last_error = Some(error_message);
    }

    // A failed attempt without a fallback decision assigns nothing to replay.
    if let Some(decision) = converted_error_decision {
        game.record(
            timestamp,
            JournalEvent::DecisionAssigned {
                player_index,
                team: player_team,
                number: player_number,
                decision,
                reason: None,
            },
        );
    }
}

#[cfg(test)]
#[path = "../../tests/decision_system_tests.rs"]
mod tests;
