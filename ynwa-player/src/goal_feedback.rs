use ynwa_core::journal::{JournalEntry, JournalEvent};
use ynwa_core::team::Team;
use ynwa_football::events::FootballEvent;

/// `JournalEvent::External::kind` used by football semantic events.
const FOOTBALL_EVENT_KIND: &str = "football_event";

/// Length of the goal celebration freeze in wall-clock seconds.
pub const CELEBRATION_WINDOW: f32 = 2.5;
/// Length of one blink (pale-red + normal) in wall-clock seconds.
const BLINK_PERIOD: f32 = 0.5;
/// Pale-red portion of each blink in wall-clock seconds.
const BLINK_ON_DURATION: f32 = 0.25;

/// The net whose goal entry triggered the active celebration, if any.
///
/// Returns the conceding team (`Goal(team)`'s `team`) from the most recent goal entry while the
/// celebration is still within its window.
pub fn goal_team(entries: &[JournalEntry], age: f32) -> Option<Team> {
    if !celebration_active(age) {
        return None;
    }
    entries.iter().rev().find_map(|entry| match &entry.event {
        JournalEvent::External { kind, data } if kind == FOOTBALL_EVENT_KIND => {
            serde_json::from_value::<FootballEvent>(data.clone())
                .ok()
                .and_then(|event| match event {
                    FootballEvent::Goal(team) => Some(team),
                    _ => None,
                })
        }
        _ => None,
    })
}

/// Whether the selected net is in its pale-red blink phase for the given celebration age.
pub fn flash_active(age: f32) -> bool {
    celebration_active(age) && age % BLINK_PERIOD < BLINK_ON_DURATION
}

/// Whether the goal celebration is still active for the given wall-clock age.
pub fn celebration_active(age: f32) -> bool {
    age < CELEBRATION_WINDOW
}

/// Earliest goal timestamp in the forward traversal `(from, to]`, if any.
pub fn crossed_goal(goal_timestamps: &[f32], from: f32, to: f32) -> Option<f32> {
    goal_timestamps
        .iter()
        .copied()
        .filter(|&timestamp| timestamp > from && timestamp <= to)
        .fold(None, |earliest, timestamp| match earliest {
            Some(current) => Some(current.min(timestamp)),
            None => Some(timestamp),
        })
}

#[cfg(test)]
#[path = "goal_feedback_tests.rs"]
mod tests;
