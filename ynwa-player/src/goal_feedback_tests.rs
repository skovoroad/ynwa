use super::*;
use ynwa_core::journal::{JournalEntry, JournalEvent};
use ynwa_core::team::Team;
use ynwa_football::events::FootballEvent;

fn goal_entry(timestamp: f32, team: Team) -> JournalEntry {
    JournalEntry {
        timestamp,
        event: JournalEvent::External {
            kind: "football_event".to_string(),
            data: serde_json::to_value(FootballEvent::Goal(team)).unwrap(),
        },
    }
}

fn touchline_entry(timestamp: f32, team: Team) -> JournalEntry {
    JournalEntry {
        timestamp,
        event: JournalEvent::External {
            kind: "football_event".to_string(),
            data: serde_json::to_value(FootballEvent::Touchline(
                ynwa_core::field::zones::Point3D::from_meters(0.0, 0.0, 0.0),
                team,
            ))
            .unwrap(),
        },
    }
}

#[test]
fn goal_selects_conceding_team_a_net() {
    let entries = [goal_entry(10.0, Team::A)];
    assert_eq!(goal_team(&entries, 0.0), Some(Team::A));
}

#[test]
fn goal_selects_conceding_team_b_net() {
    let entries = [goal_entry(10.0, Team::B)];
    assert_eq!(goal_team(&entries, 0.0), Some(Team::B));
}

#[test]
fn non_goal_entries_select_no_net() {
    let entries = [touchline_entry(10.0, Team::A)];
    assert_eq!(goal_team(&entries, 0.0), None);
}

#[test]
fn empty_journal_selects_no_net() {
    assert_eq!(goal_team(&[], 0.0), None);
}

#[test]
fn goal_outside_celebration_window_selects_no_net() {
    let entries = [goal_entry(10.0, Team::A)];
    assert_eq!(goal_team(&entries, CELEBRATION_WINDOW), None);
}

#[test]
fn goal_inside_celebration_window_is_selected() {
    let entries = [goal_entry(10.0, Team::A)];
    assert_eq!(
        goal_team(&entries, CELEBRATION_WINDOW - 0.001),
        Some(Team::A)
    );
}

#[test]
fn most_recent_goal_is_selected() {
    let entries = [goal_entry(9.0, Team::A), goal_entry(10.0, Team::B)];
    assert_eq!(goal_team(&entries, 0.0), Some(Team::B));
}

#[test]
fn flash_is_on_during_the_pale_red_phases() {
    for age in [0.0, 0.5, 1.0, 1.5, 2.0] {
        assert!(flash_active(age), "flash on at age {age}");
    }
}

#[test]
fn flash_is_off_during_the_normal_phases() {
    for age in [0.25, 0.75, 1.25, 1.75, 2.25] {
        assert!(!flash_active(age), "flash off at age {age}");
    }
}

#[test]
fn flash_is_off_once_the_celebration_expires() {
    for age in [CELEBRATION_WINDOW, 2.6, 3.0] {
        assert!(!flash_active(age), "flash off at age {age}");
    }
}

#[test]
fn celebration_is_active_below_the_window_boundary() {
    assert!(celebration_active(0.0));
    assert!(celebration_active(CELEBRATION_WINDOW - 0.001));
}

#[test]
fn celebration_ends_at_the_window_boundary() {
    assert!(!celebration_active(CELEBRATION_WINDOW));
    assert!(!celebration_active(CELEBRATION_WINDOW + f32::EPSILON));
}

#[test]
fn forward_traversal_crossing_a_goal_returns_it() {
    assert_eq!(crossed_goal(&[10.0], 9.5, 10.0), Some(10.0));
    assert_eq!(crossed_goal(&[10.0], 9.9, 10.5), Some(10.0));
}

#[test]
fn traversal_not_crossing_a_goal_returns_none() {
    assert_eq!(crossed_goal(&[10.0], 10.0, 10.0), None);
    assert_eq!(crossed_goal(&[10.0], 10.5, 10.0), None);
    assert_eq!(crossed_goal(&[10.0], 10.0, 10.5), None);
    assert_eq!(crossed_goal(&[10.0], 10.1, 10.5), None);
}

#[test]
fn multiple_goals_return_the_earliest_crossed() {
    assert_eq!(crossed_goal(&[10.0, 12.0, 14.0], 9.0, 13.0), Some(10.0));
    assert_eq!(crossed_goal(&[10.0, 12.0, 14.0], 11.0, 13.0), Some(12.0));
}
