use ynwa_core::journal::{JournalEntry, JournalEvent};

/// Length of the contest winner feedback window in match seconds.
pub const FEEDBACK_WINDOW: f32 = 0.5;

/// Smallest ring radius: just outside the sprite half-width, so the ring is not hidden by the body.
const RING_MIN_RADIUS: f32 = 6.0;
/// Largest ring radius: keeps the ring around the winner instead of the whole contest zone.
const RING_MAX_RADIUS: f32 = 16.0;

/// A contest winner to mark, with the contest age in match seconds.
pub struct ContestPing {
    pub player_index: usize,
    pub age: f32,
}

pub fn contest_pings(entries: &[JournalEntry], elapsed: f32) -> Vec<ContestPing> {
    let end = entries.partition_point(|entry| entry.timestamp <= elapsed);
    let mut pings: Vec<ContestPing> = entries[..end]
        .iter()
        .rev()
        .take_while(|entry| elapsed - entry.timestamp < FEEDBACK_WINDOW)
        .filter_map(|entry| match &entry.event {
            JournalEvent::PossessionContest { winner, .. } => Some(ContestPing {
                player_index: winner.player_index,
                age: elapsed - entry.timestamp,
            }),
            _ => None,
        })
        .collect();
    pings.reverse();
    pings
}

pub fn ping_radius(age: f32) -> f32 {
    RING_MIN_RADIUS + (RING_MAX_RADIUS - RING_MIN_RADIUS) * window_progress(age)
}

pub fn ping_alpha(age: f32) -> f32 {
    1.0 - window_progress(age)
}

fn window_progress(age: f32) -> f32 {
    (age / FEEDBACK_WINDOW).clamp(0.0, 1.0)
}

#[cfg(test)]
#[path = "contest_feedback_tests.rs"]
mod tests;
