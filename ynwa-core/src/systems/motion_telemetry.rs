use crate::game::{Game, GameStage};
use crate::system::System;
use uom::si::length::meter;
use uom::si::velocity::meter_per_second;

pub struct MotionTelemetrySystem {
    last_update: f32,
}

impl MotionTelemetrySystem {
    pub fn new() -> Self {
        Self { last_update: 0.0 }
    }

    /// Initializes the system as if the last update happened at `last_update`, so the next step
    /// accumulates over exactly one timestep from a resumed state.
    pub fn from_timestamp(last_update: f32) -> Self {
        Self { last_update }
    }
}

impl Default for MotionTelemetrySystem {
    fn default() -> Self {
        Self::new()
    }
}

impl System for MotionTelemetrySystem {
    fn update(&mut self, game: &mut Game, timestamp: f32) {
        let delta_time = timestamp - self.last_update;
        self.last_update = timestamp;

        if delta_time <= 0.0 || !matches!(game.state.stage, GameStage::Play) {
            return;
        }

        for player_state in &mut game.state.player_states {
            let vx = player_state.velocity.x.get::<meter_per_second>();
            let vz = player_state.velocity.z.get::<meter_per_second>();
            let displacement = (vx * delta_time).hypot(vz * delta_time);
            player_state.telemetry.play_distance +=
                uom::si::f32::Length::new::<meter>(displacement);
        }
    }
}

#[cfg(test)]
#[path = "motion_telemetry_tests.rs"]
mod tests;
