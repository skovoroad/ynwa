use super::*;
use ynwa_core::field::zones::Velocity3D;
use ynwa_core::game::Decision;
use ynwa_core::journal::{JournalEntry, JournalEvent, JournalPlayerRef};
use ynwa_core::team::Team;

fn player(index: usize) -> JournalPlayerRef {
    JournalPlayerRef {
        player_index: index,
        team: Team::A,
        number: index as u32 + 1,
    }
}

fn contest(
    timestamp: f32,
    previous_owner: Option<usize>,
    candidates: &[usize],
    winner: usize,
) -> JournalEntry {
    JournalEntry {
        timestamp,
        event: JournalEvent::PossessionContest {
            previous_owner: previous_owner.map(player),
            candidates: candidates.iter().copied().map(player).collect(),
            winner: player(winner),
        },
    }
}

fn single_ping(entries: &[JournalEntry], elapsed: f32) -> ContestPing {
    let pings = contest_pings(entries, elapsed);
    assert_eq!(pings.len(), 1, "expected exactly one ping");
    pings.into_iter().next().unwrap()
}

#[test]
fn no_entries_yield_no_pings() {
    assert!(contest_pings(&[], 10.0).is_empty());
}

#[test]
fn contest_outcomes_mark_only_the_winner() {
    let cases = [
        ("tackle", contest(10.0, Some(4), &[4, 7], 7)),
        ("kept possession", contest(10.0, Some(7), &[4, 7], 7)),
        ("free ball", contest(10.0, None, &[3, 4], 3)),
    ];

    for (name, entry) in cases {
        let winner = match &entry.event {
            JournalEvent::PossessionContest { winner, .. } => winner.player_index,
            _ => unreachable!("case builds a contest entry"),
        };
        let ping = single_ping(&[entry], 10.2);
        assert_eq!(ping.player_index, winner, "case: {name}");
        assert!(
            (ping.age - 0.2).abs() < 1e-6,
            "case: {name}, age {}",
            ping.age
        );
    }
}

#[test]
fn feedback_window_boundaries() {
    let cases = [
        ("contest at the rendered instant", 10.0, true),
        ("contest just inside the window", 9.999, true),
        ("contest just before the window start", 9.500_001, true),
        ("contest exactly at the window edge", 9.5, false),
        ("contest older than the window", 9.0, false),
        ("contest newer than the rendered state", 10.1, false),
    ];

    for (name, timestamp, expected) in cases {
        let entries = [contest(timestamp, Some(4), &[4, 7], 7)];
        assert_eq!(
            !contest_pings(&entries, 10.0).is_empty(),
            expected,
            "case: {name}"
        );
    }
}

#[test]
fn non_contest_entries_inside_the_window_yield_no_pings() {
    let entries = [
        JournalEntry {
            timestamp: 9.8,
            event: JournalEvent::PossessionChange {
                possessed_by: Some(4),
                possessed_by_team: Some(Team::A),
                possessed_by_number: Some(5),
                last_possessing_team: Some(Team::A),
            },
        },
        JournalEntry {
            timestamp: 9.85,
            event: JournalEvent::KickOutcome {
                player_index: 4,
                team: Team::A,
                number: 5,
                ball_velocity: Velocity3D::default(),
            },
        },
        JournalEntry {
            timestamp: 9.9,
            event: JournalEvent::DecisionAssigned {
                player_index: 4,
                team: Team::A,
                number: 5,
                decision: Decision::Stop,
                reason: None,
            },
        },
        JournalEntry {
            timestamp: 9.95,
            event: JournalEvent::External {
                kind: "football_event".to_string(),
                data: serde_json::json!({}),
            },
        },
    ];

    assert!(contest_pings(&entries, 10.0).is_empty());
}

#[test]
fn several_contests_inside_the_window_keep_journal_order() {
    let entries = [
        contest(9.6, Some(1), &[1, 2], 2),
        contest(9.8, Some(2), &[2, 3], 3),
    ];

    let pings = contest_pings(&entries, 10.0);
    let winners: Vec<usize> = pings.iter().map(|ping| ping.player_index).collect();

    assert_eq!(winners, vec![2, 3]);
    assert!((pings[0].age - 0.4).abs() < 1e-6);
    assert!((pings[1].age - 0.2).abs() < 1e-6);
}

#[test]
fn ring_geometry_grows_and_fades_over_the_window() {
    let cases = [
        (0.0, 6.0, 1.0),
        (0.125, 8.5, 0.75),
        (0.25, 11.0, 0.5),
        (0.375, 13.5, 0.25),
        (FEEDBACK_WINDOW, 16.0, 0.0),
    ];

    for (age, radius, alpha) in cases {
        assert!(
            (ping_radius(age) - radius).abs() < 1e-4,
            "radius at age {age}: {}",
            ping_radius(age)
        );
        assert!(
            (ping_alpha(age) - alpha).abs() < 1e-4,
            "alpha at age {age}: {}",
            ping_alpha(age)
        );
    }
}

#[test]
fn ring_geometry_is_monotonic_and_clamped() {
    let ages = [0.0, 0.1, 0.2, 0.3, 0.4, 0.5];

    for pair in ages.windows(2) {
        assert!(ping_radius(pair[1]) > ping_radius(pair[0]));
        assert!(ping_alpha(pair[1]) < ping_alpha(pair[0]));
    }

    assert!((ping_radius(1.0) - RING_MAX_RADIUS).abs() < 1e-4);
    assert!(ping_alpha(1.0).abs() < 1e-4);
}
