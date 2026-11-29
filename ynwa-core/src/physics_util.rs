//! Physics utility functions and player speed model.
//!
//! Run speed is a linear function of `speed_rate` clamped to `10..=100`:
//! `3.333` m/s at `10` to `11.111` m/s at `100`.
//!
//! 3D types (`Point3D`, `Velocity3D`) are defined in `field::zones`, not here.

use crate::field::zones::Point3D;
use uom::si::angle::{degree, radian};
use uom::si::f32::{Angle, Length};
use uom::si::length::meter;

/// Maximum player run speed at `speed_rate = 100` (40 km/h), in m/s.
pub const MAX_SPEED_METERS_PER_SECOND: f32 = 11.111;

/// Average player run speed at `speed_rate = 50`, in m/s.
pub const AVG_SPEED_METERS_PER_SECOND: f32 = 6.79;

/// Maximum kick speed at `shot_power = 100`, in m/s.
pub const MAX_KICK_SPEED: f32 = 41.667;

/// Run speed from `speed_rate`; linear from `3.333` m/s at `10` to `MAX_SPEED_METERS_PER_SECOND` at `100`.
pub fn player_speed(speed_rate: u32) -> f32 {
    let rate = speed_rate.clamp(10, 100) as f32;
    3.333 + (rate - 10.0) * (MAX_SPEED_METERS_PER_SECOND - 3.333) / 90.0
}

/// Ball deceleration while rolling on the ground, in m/s².
pub const BALL_FRICTION_DECELERATION: f32 = 3.5;

/// Calculate distance between two 3D points (returns raw f32 in meters)
pub fn distance(a: &Point3D, b: &Point3D) -> f32 {
    let dx = a.x.get::<meter>() - b.x.get::<meter>();
    let dy = a.y.get::<meter>() - b.y.get::<meter>();
    let dz = a.z.get::<meter>() - b.z.get::<meter>();
    (dx * dx + dy * dy + dz * dz).sqrt()
}

/// Calculate horizontal distance between two points, ignoring the Y axis (meters)
pub fn distance_2d(a: &Point3D, b: &Point3D) -> f32 {
    let dx = a.x.get::<meter>() - b.x.get::<meter>();
    let dz = a.z.get::<meter>() - b.z.get::<meter>();
    (dx * dx + dz * dz).sqrt()
}

/// Calculate distance between two 3D points (returns Length type)
pub fn distance_length(a: &Point3D, b: &Point3D) -> Length {
    Length::new::<meter>(distance(a, b))
}

/// Reference kick speed from `shot_power`; concave from `12.5` m/s at `10` to `MAX_KICK_SPEED` at `100`.
pub fn kick_speed(shot_power: u32) -> f32 {
    let power = shot_power.clamp(10, 100) as f32;
    if power <= 50.0 {
        12.5 + (power - 10.0) * 0.38194
    } else {
        27.778 + (power - 50.0) * 0.27778
    }
}

/// Downward fractional kick-speed spread from `shot_accuracy`:
/// `0.05` at `100`, `0.25` at `10`.
pub fn kick_speed_spread(shot_accuracy: u32) -> f32 {
    let accuracy = shot_accuracy.clamp(10, 100) as f32;
    0.05 + (100.0 - accuracy) * 0.20 / 90.0
}

/// Maximum kick deviation: accuracy 100 → ±5°, accuracy 10 → ±45°.
pub fn max_kick_deviation(shot_accuracy: u32) -> Angle {
    Angle::new::<degree>(5.0 + (100.0 - shot_accuracy as f32) * 40.0 / 90.0)
}

/// Rotates the normalized direction from `ball` to `target` by `deviation`.
pub fn rotate_kick_direction(target: &Point3D, ball: &Point3D, deviation: Angle) -> (f32, f32) {
    let dx = target.x.get::<meter>() - ball.x.get::<meter>();
    let dz = target.z.get::<meter>() - ball.z.get::<meter>();

    let length = (dx * dx + dz * dz).sqrt();
    if length < 0.001 {
        return (1.0, 0.0);
    }

    let dx_norm = dx / length;
    let dz_norm = dz / length;

    let angle = deviation.get::<radian>();
    let cos_angle = angle.cos();
    let sin_angle = angle.sin();

    (
        dx_norm * cos_angle - dz_norm * sin_angle,
        dx_norm * sin_angle + dz_norm * cos_angle,
    )
}

#[cfg(test)]
#[path = "tests/physics_util_tests.rs"]
mod tests;
