use super::{
    apply_match_stats_to_state, compute_match_stats, BallControlEvent, MatchStats, PlayerStats,
    TeamStats, FOOTBALL_STAT_EVENT_KIND,
};
use std::collections::HashMap;
use uom::si::f32::Length;
use uom::si::length::meter;
use ynwa_core::field::zones::Point3D;
use ynwa_core::game::{
    Decision, GameBuilder, GameConfig, GameStage, PlayerDef, TACTICAL_POSITION_BASIC,
};
use ynwa_core::journal::{JournalEntry, JournalEvent, JournalPlayerRef};
use ynwa_core::region::GridCell;
use ynwa_core::team::Team;

use crate::events::FootballEvent;
use crate::test_utils::deterministic_rng;

const A_GK: usize = 0;
const A_9: usize = 1;
const A_10: usize = 2;
const A_11: usize = 3;
const B_GK: usize = 4;
const B_9: usize = 5;
const B_10: usize = 6;
const B_11: usize = 7;
const PLAYER_COUNT: usize = 8;

fn team_of(index: usize) -> Team {
    if index < B_GK {
        Team::A
    } else {
        Team::B
    }
}

fn number_of(index: usize) -> u32 {
    match index % 4 {
        0 => 1,
        1 => 9,
        2 => 10,
        _ => 11,
    }
}

fn player_def(team: Team, number: u32) -> PlayerDef {
    PlayerDef::new(
        team,
        number,
        format!("{team:?} #{number}"),
        String::new(),
        HashMap::from([(
            TACTICAL_POSITION_BASIC.to_string(),
            GridCell::new(1, 1).unwrap(),
        )]),
    )
}

fn roster() -> Vec<PlayerDef> {
    vec![
        player_def(Team::A, 1),
        player_def(Team::A, 9),
        player_def(Team::A, 10),
        player_def(Team::A, 11),
        player_def(Team::B, 1),
        player_def(Team::B, 9),
        player_def(Team::B, 10),
        player_def(Team::B, 11),
    ]
}

fn entry(timestamp: f32, event: JournalEvent) -> JournalEntry {
    JournalEntry { timestamp, event }
}

fn control(timestamp: f32, event: BallControlEvent) -> JournalEntry {
    entry(
        timestamp,
        JournalEvent::External {
            kind: FOOTBALL_STAT_EVENT_KIND.to_string(),
            data: serde_json::to_value(event).expect("serialize ball control event"),
        },
    )
}

fn decision_by(
    timestamp: f32,
    player_index: usize,
    decision: Decision,
    reason: Option<&str>,
) -> JournalEntry {
    entry(
        timestamp,
        JournalEvent::DecisionAssigned {
            player_index,
            team: team_of(player_index),
            number: number_of(player_index),
            decision,
            reason: reason.map(str::to_string),
        },
    )
}

fn kick(timestamp: f32, player_index: usize, reason: &str) -> JournalEntry {
    decision_by(
        timestamp,
        player_index,
        Decision::Kick {
            target: Point3D::on_ground(50.0, 30.0),
            speed: 20.0,
        },
        Some(reason),
    )
}

fn shot(timestamp: f32, player_index: usize) -> JournalEntry {
    decision_by(timestamp, player_index, Decision::Shoot, Some("shoot"))
}

fn possession(timestamp: f32, player_index: usize) -> JournalEntry {
    entry(
        timestamp,
        JournalEvent::PossessionChange {
            possessed_by: Some(player_index),
            possessed_by_team: Some(team_of(player_index)),
            possessed_by_number: Some(number_of(player_index)),
            last_possessing_team: Some(team_of(player_index)),
        },
    )
}

fn possession_none(timestamp: f32) -> JournalEntry {
    entry(
        timestamp,
        JournalEvent::PossessionChange {
            possessed_by: None,
            possessed_by_team: None,
            possessed_by_number: None,
            last_possessing_team: None,
        },
    )
}

fn stage(timestamp: f32, stage: GameStage) -> JournalEntry {
    entry(timestamp, JournalEvent::StageChange { stage })
}

fn play(timestamp: f32) -> JournalEntry {
    stage(timestamp, GameStage::Play)
}

fn setup(timestamp: f32, reason: &str) -> JournalEntry {
    stage(timestamp, GameStage::Setup(reason.to_string()))
}

fn restart(timestamp: f32, reason: &str) -> JournalEntry {
    stage(timestamp, GameStage::Restart(reason.to_string()))
}

fn restart_set(timestamp: f32, team: Option<Team>) -> JournalEntry {
    entry(
        timestamp,
        JournalEvent::RestartSet {
            restart_position: None,
            restart_team: team,
        },
    )
}

fn stoppage(timestamp: f32) -> JournalEntry {
    setup(timestamp, "throw in")
}

fn kick_outcome(timestamp: f32, player_index: usize) -> JournalEntry {
    entry(
        timestamp,
        JournalEvent::KickOutcome {
            player_index,
            team: team_of(player_index),
            number: number_of(player_index),
            ball_velocity: ynwa_core::field::zones::Velocity3D::default(),
        },
    )
}

fn football_event(timestamp: f32, event: FootballEvent) -> JournalEntry {
    entry(
        timestamp,
        JournalEvent::External {
            kind: crate::game_manager::FOOTBALL_EVENT_KIND.to_string(),
            data: serde_json::to_value(event).expect("serialize football event"),
        },
    )
}

fn player_ref(index: usize) -> JournalPlayerRef {
    JournalPlayerRef {
        player_index: index,
        team: team_of(index),
        number: number_of(index),
    }
}

fn contest(
    timestamp: f32,
    previous_owner: Option<usize>,
    candidates: &[usize],
    winner: usize,
) -> JournalEntry {
    entry(
        timestamp,
        JournalEvent::PossessionContest {
            previous_owner: previous_owner.map(player_ref),
            candidates: candidates.iter().map(|&index| player_ref(index)).collect(),
            winner: player_ref(winner),
        },
    )
}

fn stats_of(journal: &[JournalEntry], now: f32) -> MatchStats {
    compute_match_stats(journal, &roster(), now)
}

fn close(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() < 1e-4
}

#[test]
fn possession_time_sums_control_intervals() {
    let journal = [
        control(1.0, BallControlEvent::Achieved(Team::A)),
        control(3.0, BallControlEvent::Lost(Team::A)),
        control(4.0, BallControlEvent::Achieved(Team::B)),
    ];

    let stats = stats_of(&journal, 6.0);

    assert_eq!(stats.team_a.possession_time, 2.0);
    assert_eq!(stats.team_b.possession_time, 2.0);
}

#[test]
fn events_after_now_are_ignored() {
    let journal = [
        control(1.0, BallControlEvent::Achieved(Team::A)),
        kick(1.5, A_9, "pass_to_9"),
        control(3.0, BallControlEvent::Lost(Team::A)),
        possession(3.0, A_10),
    ];

    let stats = stats_of(&journal, 2.0);

    assert_eq!(stats.team_a.possession_time, 1.0);
    assert_eq!(stats.team_a.passes, 1);
    assert_eq!(stats.team_a.accurate_passes, 0);
}

#[test]
fn free_ball_time_is_excluded() {
    let journal = [
        control(1.0, BallControlEvent::Achieved(Team::A)),
        control(2.0, BallControlEvent::Lost(Team::A)),
        control(3.0, BallControlEvent::Achieved(Team::B)),
    ];

    let stats = stats_of(&journal, 4.0);

    assert_eq!(stats.team_a.possession_time, 1.0);
    assert_eq!(stats.team_b.possession_time, 1.0);
}

#[test]
fn duplicate_control_events_are_idempotent() {
    let cases = [
        (
            vec![
                control(1.0, BallControlEvent::Achieved(Team::A)),
                control(2.0, BallControlEvent::Lost(Team::A)),
                control(3.0, BallControlEvent::Lost(Team::A)),
            ],
            1.0,
        ),
        (
            vec![
                control(1.0, BallControlEvent::Achieved(Team::A)),
                control(2.0, BallControlEvent::Achieved(Team::A)),
                control(3.0, BallControlEvent::Lost(Team::A)),
            ],
            2.0,
        ),
    ];

    for (journal, expected) in cases {
        let stats = stats_of(&journal, 4.0);
        assert_eq!(stats.team_a.possession_time, expected, "{journal:?}");
    }
}

#[test]
fn shots_count_shoot_decisions() {
    let cases = [
        (A_9, "shoot_to_goal"),
        (A_9, "clear | shoot_to_goal"),
        (B_9, "shoot_to_goal"),
        (B_9, "clear | shoot_to_goal"),
    ];

    for (player, reason) in cases {
        let team = team_of(player);
        let journal = [decision_by(1.0, player, Decision::Shoot, Some(reason))];
        let stats = stats_of(&journal, 1.0);
        assert_eq!(stats.team(team).shots, 1, "{team:?} {reason}");
        assert_eq!(stats.team(team.opposite()).shots, 0, "{team:?} {reason}");
    }
}

#[test]
fn kick_to_goal_reason_does_not_count_as_a_shot() {
    let kick_to_goal = kick(1.0, A_9, "kick_to_goal(50.0,30.0)");
    let pass = kick(1.0, A_9, "pass_to_9");

    for entry in [kick_to_goal, pass] {
        let stats = stats_of(std::slice::from_ref(&entry), 1.0);
        assert_eq!(stats.team_a.shots, 0, "{entry:?}");
    }
}

#[test]
fn run_decision_with_kick_to_goal_reason_does_not_count_as_a_shot() {
    let run_to_goal = decision_by(
        1.0,
        A_9,
        Decision::Run(ynwa_core::game::DecisionTarget::Region(
            ynwa_core::region::Region::new(
                ynwa_core::region::GridCell::new(1, 1).unwrap(),
                ynwa_core::region::GridCell::new(1, 1).unwrap(),
            ),
        )),
        Some("kick_to_goal(50.0,30.0)"),
    );

    let stats = stats_of(&[run_to_goal], 1.0);
    assert_eq!(stats.team_a.shots, 0);
}

#[test]
fn passes_count_pass_to_decisions() {
    for team in [Team::A, Team::B] {
        let player = if team == Team::A { A_9 } else { B_9 };
        let stats = stats_of(&[kick(1.0, player, "pass_to_9")], 1.0);
        assert_eq!(stats.team(team).passes, 1, "{team:?}");
        assert_eq!(stats.team(team.opposite()).passes, 0, "{team:?}");
    }
}

#[test]
fn pass_reason_matching_is_parameterized() {
    let cases = [
        (Some("pass_to_#9"), true),
        (Some("cross | pass_to_#9"), true),
        (Some("pass_ahead_to_#9"), false),
        (Some("kick_to_area(34.0,78.0)"), false),
        (Some("pass_to_#9 | kick_to_area"), true),
        (None, false),
    ];

    for (reason, expected) in cases {
        let journal = [decision_by(
            1.0,
            A_9,
            Decision::Kick {
                target: Point3D::on_ground(50.0, 30.0),
                speed: 20.0,
            },
            reason,
        )];
        let stats = stats_of(&journal, 1.0);
        let expected = u32::from(expected);
        assert_eq!(stats.team_a.passes, expected, "{reason:?}");
    }
}

#[test]
fn accurate_pass_is_received_by_the_same_team() {
    let cases = [(A_9, A_10), (B_9, B_10)];

    for (passer, receiver) in cases {
        let team = team_of(passer);
        let journal = [kick(1.0, passer, "pass_to_#9"), possession(2.0, receiver)];
        let stats = stats_of(&journal, 2.0);

        assert_eq!(stats.team(team).passes, 1, "{team:?}");
        assert_eq!(stats.team(team).accurate_passes, 1, "{team:?}");
        assert_eq!(stats.team(team.opposite()).accurate_passes, 0, "{team:?}");
    }
}

#[test]
fn passer_regaining_the_ball_does_not_count_as_an_accurate_pass() {
    for passer in [A_9, B_9] {
        let team = team_of(passer);
        let journal = [kick(1.0, passer, "pass_to_#9"), possession(2.0, passer)];
        let stats = stats_of(&journal, 2.0);

        assert_eq!(stats.team(team).passes, 1, "{team:?}");
        assert_eq!(stats.team(team).accurate_passes, 0, "{team:?}");
    }
}

#[test]
fn intermediate_possession_none_preserves_pending_pass() {
    let journal = [
        kick(1.0, A_9, "pass_to_#9"),
        possession_none(1.5),
        possession(2.0, A_10),
    ];

    let stats = stats_of(&journal, 2.0);

    assert_eq!(stats.team_a.passes, 1);
    assert_eq!(stats.team_a.accurate_passes, 1);
}

#[test]
fn consecutive_pass_decisions_resolve_only_the_latest_pass() {
    let journal = [
        kick(1.0, A_9, "pass_to_#9"),
        kick(1.5, A_10, "pass_to_#9"),
        possession(2.0, A_11),
    ];

    let stats = stats_of(&journal, 2.0);

    assert_eq!(stats.team_a.passes, 2);
    assert_eq!(stats.team_a.accurate_passes, 1);
}

#[test]
fn intercepted_or_out_of_bounds_pass_is_inaccurate() {
    let cases = [
        vec![kick(1.0, A_9, "pass_to_9"), possession(2.0, B_9)],
        vec![kick(1.0, A_9, "pass_to_9"), stoppage(2.0)],
    ];

    for journal in cases {
        let stats = stats_of(&journal, 3.0);

        assert_eq!(stats.team_a.passes, 1);
        assert_eq!(stats.team_a.accurate_passes, 0);
    }
}

#[test]
fn tackles_count_contests_against_a_ball_owner() {
    let journal = [contest(1.0, Some(A_9), &[], B_9)];

    let stats = stats_of(&journal, 1.0);

    assert_eq!(stats.team_b.tackles, 1);
    assert_eq!(stats.team_a.tackles, 0);
}

#[test]
fn successful_tackles_require_winning_the_ball() {
    let cases = [(A_9, B_9, 1), (A_9, A_9, 0)];

    for (owner, winner, expected_successful) in cases {
        let stats = stats_of(&[contest(1.0, Some(owner), &[], winner)], 1.0);

        assert_eq!(stats.team_b.tackles, 1);
        assert_eq!(stats.team_b.successful_tackles, expected_successful);
    }
}

#[test]
fn dribble_attempts_count_contests_against_a_ball_owner() {
    let journal = [contest(1.0, Some(A_9), &[], B_9)];

    let stats = stats_of(&journal, 1.0);

    assert_eq!(stats.team_a.dribbles, 1);
    assert_eq!(stats.team_a.successful_dribbles, 0);
    assert_eq!(stats.team_b.dribbles, 0);
}

#[test]
fn successful_dribbles_require_retaining_the_ball() {
    let cases = [(A_9, 1), (B_9, 0)];

    for (winner, expected_successful) in cases {
        let stats = stats_of(&[contest(1.0, Some(A_9), &[], winner)], 1.0);

        assert_eq!(stats.team_a.dribbles, 1);
        assert_eq!(stats.team_a.successful_dribbles, expected_successful);
        assert_eq!(stats.team_b.tackles, 1);
        assert_eq!(stats.team_b.successful_tackles, 1 - expected_successful);
    }
}

#[test]
fn contested_loose_balls_are_neither_tackles_nor_dribbles() {
    let journal = [contest(1.0, None, &[], B_9)];

    let stats = stats_of(&journal, 1.0);

    assert_eq!(stats.team_a.tackles, 0);
    assert_eq!(stats.team_b.tackles, 0);
    assert_eq!(stats.team_a.dribbles, 0);
    assert_eq!(stats.team_b.dribbles, 0);
}

#[test]
fn play_time_sums_play_intervals_and_excludes_setup_and_restart() {
    let journal = [
        play(1.0),
        setup(4.0, "throw in"),
        restart(5.0, "throw in"),
        play(7.0),
    ];

    let stats = stats_of(&journal, 10.0);

    assert!(close(stats.team_a.play_time, 6.0));
    assert!(close(stats.team_b.play_time, 6.0));
}

#[test]
fn play_time_handles_duplicates_closed_setup_and_mid_interval_now() {
    let cases: Vec<(Vec<JournalEntry>, f32, f32)> = vec![
        (Vec::new(), 10.0, 0.0),
        (
            vec![play(1.0), play(3.0), setup(4.0, "throw in")],
            10.0,
            3.0,
        ),
        (vec![setup(1.0, "kick off")], 10.0, 0.0),
        (vec![play(1.0)], 3.5, 2.5),
        (
            vec![
                play(1.0),
                setup(2.0, "throw in"),
                restart(2.5, "throw in"),
                play(4.0),
                setup(4.5, "corner"),
            ],
            10.0,
            1.5,
        ),
    ];

    for (journal, now, expected) in cases {
        let stats = stats_of(&journal, now);
        assert!(
            close(stats.team_a.play_time, expected),
            "{journal:?} -> {}",
            stats.team_a.play_time
        );
        assert!(close(stats.team_b.play_time, expected));
    }
}

#[test]
fn set_piece_stoppages_are_attributed_to_restarting_team() {
    let reasons = [
        ("corner", 0usize),
        ("throw in", 1usize),
        ("goal kick", 2usize),
    ];

    for team in [Team::A, Team::B] {
        for (reason, slot) in reasons {
            let journal = [restart_set(1.0, Some(team)), setup(1.0, reason)];
            let stats = stats_of(&journal, 1.0);
            let own = stats.team(team);
            let counters = [own.corners, own.throw_ins, own.goal_kicks];
            assert_eq!(counters[slot], 1, "{team:?} {reason}");
            for (index, value) in counters.iter().enumerate() {
                if index != slot {
                    assert_eq!(*value, 0, "{team:?} {reason}");
                }
            }
            let other = stats.team(team.opposite());
            assert_eq!(
                [other.corners, other.throw_ins, other.goal_kicks],
                [0, 0, 0],
                "{team:?} {reason}"
            );
        }
    }
}

#[test]
fn set_piece_stoppage_ignores_kick_off_unknown_reason_and_missing_team() {
    let cases: Vec<Vec<JournalEntry>> = vec![
        vec![restart_set(1.0, Some(Team::A)), setup(1.0, "kick off")],
        vec![restart_set(1.0, Some(Team::A)), setup(1.0, "free kick")],
        vec![restart_set(1.0, None), setup(1.0, "corner")],
        vec![setup(1.0, "corner")],
    ];

    for journal in cases {
        let stats = stats_of(&journal, 1.0);
        for team in [Team::A, Team::B] {
            let stats = stats.team(team);
            assert_eq!(
                [stats.corners, stats.throw_ins, stats.goal_kicks],
                [0, 0, 0],
                "{journal:?}"
            );
        }
    }
}

#[test]
fn new_section_two_counters_ignore_events_after_now() {
    let journal = [
        play(0.5),
        restart_set(1.0, Some(Team::A)),
        setup(1.0, "corner"),
        kick(1.2, A_9, "pass_to_#9"),
        possession(1.5, A_10),
        kick(3.1, B_9, "pass_to_#9"),
        possession(3.2, B_10),
        restart_set(4.0, Some(Team::B)),
        setup(4.0, "corner"),
        play(5.0),
    ];

    let stats = stats_of(&journal, 2.0);

    assert!(close(stats.team_a.play_time, 0.5));
    assert!(close(stats.team_b.play_time, 0.5));
    assert_eq!(stats.team_a.corners, 1);
    assert_eq!(stats.team_b.corners, 0);
    assert_eq!(stats.team_a.passes, 1);
    assert_eq!(stats.team_b.passes, 0);
    assert_eq!(stats.team_a.accurate_passes, 1);
    assert_eq!(stats.team_b.accurate_passes, 0);
}

#[test]
fn out_of_bounds_player_indices_are_handled_safely() {
    let out_of_bounds = 99usize;
    let other_out_of_bounds = 98usize;
    let out_of_bounds_decision = |timestamp: f32, decision: Decision, reason: &str| {
        entry(
            timestamp,
            JournalEvent::DecisionAssigned {
                player_index: out_of_bounds,
                team: Team::A,
                number: 9,
                decision,
                reason: Some(reason.to_string()),
            },
        )
    };
    let journal = [
        out_of_bounds_decision(1.0, Decision::Shoot, "shoot"),
        out_of_bounds_decision(
            1.1,
            Decision::Kick {
                target: Point3D::on_ground(50.0, 30.0),
                speed: 20.0,
            },
            "pass_to_#9",
        ),
        entry(
            1.2,
            JournalEvent::PossessionChange {
                possessed_by: Some(out_of_bounds),
                possessed_by_team: Some(Team::A),
                possessed_by_number: Some(9),
                last_possessing_team: Some(Team::A),
            },
        ),
        entry(
            1.3,
            JournalEvent::PossessionContest {
                previous_owner: Some(JournalPlayerRef {
                    player_index: out_of_bounds,
                    team: Team::A,
                    number: 9,
                }),
                candidates: vec![
                    JournalPlayerRef {
                        player_index: out_of_bounds,
                        team: Team::A,
                        number: 9,
                    },
                    JournalPlayerRef {
                        player_index: other_out_of_bounds,
                        team: Team::B,
                        number: 9,
                    },
                ],
                winner: JournalPlayerRef {
                    player_index: other_out_of_bounds,
                    team: Team::B,
                    number: 9,
                },
            },
        ),
        entry(
            1.4,
            JournalEvent::KickOutcome {
                player_index: out_of_bounds,
                team: Team::A,
                number: 9,
                ball_velocity: ynwa_core::field::zones::Velocity3D::default(),
            },
        ),
    ];

    let stats = stats_of(&journal, 2.0);

    assert_eq!(stats.players.len(), PLAYER_COUNT);
    assert_eq!(stats.team_a.shots, 1);
    assert_eq!(stats.team_a.passes, 1);
    assert_eq!(stats.team_b.tackles, 1);
}

#[test]
fn player_touches_and_possession_time_follow_direct_handoffs() {
    for (first, second) in [(A_9, A_10), (B_9, B_10)] {
        let journal = [
            possession(1.0, first),
            possession(3.0, second),
            possession_none(4.0),
        ];
        let stats = stats_of(&journal, 5.0);

        assert_eq!(stats.players[first].touches, 1, "{first}");
        assert!(close(stats.players[first].possession_time, 2.0));
        assert_eq!(stats.players[second].touches, 1, "{second}");
        assert!(close(stats.players[second].possession_time, 1.0));
    }
}

#[test]
fn repeated_possession_of_the_same_player_is_idempotent() {
    let journal = [
        possession(1.0, A_9),
        possession(3.0, A_9),
        possession_none(4.0),
    ];

    let stats = stats_of(&journal, 5.0);

    assert_eq!(stats.players[A_9].touches, 1);
    assert!(close(stats.players[A_9].possession_time, 3.0));
}

#[test]
fn kick_outcome_closes_only_carrier_possession() {
    let journal = [
        possession(1.0, A_9),
        kick_outcome(2.0, A_10),
        kick_outcome(4.0, A_9),
        possession(5.0, A_9),
        possession_none(6.0),
    ];

    let stats = stats_of(&journal, 7.0);

    assert_eq!(stats.players[A_9].touches, 2);
    assert!(close(stats.players[A_9].possession_time, 4.0));
    assert_eq!(stats.players[A_10].touches, 0);
    assert_eq!(stats.players[A_10].possession_time, 0.0);
}

#[test]
fn player_possession_time_closes_on_setup_and_at_now() {
    let cases: Vec<(Vec<JournalEntry>, f32, f32)> = vec![
        (
            vec![possession(1.0, A_9), setup(3.0, "throw in")],
            10.0,
            2.0,
        ),
        (vec![possession(2.0, A_9)], 5.0, 3.0),
        (vec![possession(1.0, A_9), possession_none(2.5)], 9.0, 1.5),
    ];

    for (journal, now, expected) in cases {
        let stats = stats_of(&journal, now);
        assert_eq!(stats.players[A_9].touches, 1, "{journal:?}");
        assert!(
            close(stats.players[A_9].possession_time, expected),
            "{journal:?}"
        );
    }
}

#[test]
fn player_shots_track_individual_shoot_decisions() {
    for shooter in [A_9, A_10, B_9, B_11] {
        let stats = stats_of(&[shot(1.0, shooter)], 1.0);
        assert_eq!(stats.players[shooter].shots, 1, "{shooter}");
        for (index, player) in stats.players.iter().enumerate() {
            if index != shooter {
                assert_eq!(player.shots, 0, "{index}");
            }
        }
    }
}

#[test]
fn player_passing_network_tracks_passes_accurate_passes_and_receptions() {
    for (passer, receiver) in [(A_9, A_10), (B_9, B_10)] {
        let journal = [kick(1.0, passer, "pass_to_#9"), possession(2.0, receiver)];
        let stats = stats_of(&journal, 2.0);

        let passer_stats = stats.players[passer];
        let receiver_stats = stats.players[receiver];
        assert_eq!(passer_stats.passes, 1);
        assert_eq!(passer_stats.accurate_passes, 1);
        assert_eq!(passer_stats.passes_received, 0);
        assert_eq!(receiver_stats.passes, 0);
        assert_eq!(receiver_stats.accurate_passes, 0);
        assert_eq!(receiver_stats.passes_received, 1);
        assert_eq!(receiver_stats.recoveries, 0);
        assert_eq!(passer_stats.recoveries, 0);
    }
}

#[test]
fn self_pickup_does_not_credit_accurate_pass_or_reception() {
    for passer in [A_9, B_11] {
        let journal = [kick(1.0, passer, "pass_to_#9"), possession(2.0, passer)];
        let stats = stats_of(&journal, 2.0);

        assert_eq!(stats.players[passer].passes, 1, "{passer}");
        assert_eq!(stats.players[passer].accurate_passes, 0, "{passer}");
        assert_eq!(stats.players[passer].passes_received, 0, "{passer}");
    }
}

#[test]
fn intercepted_or_out_of_bounds_pass_credits_no_reception() {
    let cases = [
        vec![kick(1.0, A_9, "pass_to_#9"), possession(2.0, B_9)],
        vec![kick(1.0, A_9, "pass_to_#9"), setup(2.0, "throw in")],
    ];

    for journal in cases {
        let stats = stats_of(&journal, 3.0);
        assert_eq!(stats.players[A_9].passes, 1, "{journal:?}");
        assert_eq!(stats.players[A_9].accurate_passes, 0, "{journal:?}");
        for player in &stats.players {
            assert_eq!(player.passes_received, 0, "{journal:?}");
            assert_eq!(player.accurate_passes, 0, "{journal:?}");
        }
    }
}

#[test]
fn consecutive_pass_decisions_attribute_only_the_latest_player_pass() {
    let journal = [
        kick(1.0, A_9, "pass_to_#9"),
        kick(1.5, A_10, "pass_to_#9"),
        possession(2.0, A_11),
    ];

    let stats = stats_of(&journal, 2.0);

    assert_eq!(stats.players[A_9].passes, 1);
    assert_eq!(stats.players[A_9].accurate_passes, 0);
    assert_eq!(stats.players[A_10].passes, 1);
    assert_eq!(stats.players[A_10].accurate_passes, 1);
    assert_eq!(stats.players[A_11].passes_received, 1);
}

#[test]
fn intermediate_possession_none_preserves_player_pass_attribution() {
    let journal = [
        kick(1.0, A_9, "pass_to_#9"),
        possession_none(1.5),
        possession(2.0, A_10),
    ];

    let stats = stats_of(&journal, 2.0);

    assert_eq!(stats.players[A_9].accurate_passes, 1);
    assert_eq!(stats.players[A_10].passes_received, 1);
}

#[test]
fn solo_kick_goal_credits_the_striker_for_both_teams() {
    for (striker, conceding) in [(A_9, Team::B), (B_9, Team::A)] {
        let journal = [
            possession(1.0, striker),
            shot(1.2, striker),
            kick_outcome(1.5, striker),
            football_event(2.0, FootballEvent::Goal(conceding)),
        ];
        let stats = stats_of(&journal, 2.0);

        assert_eq!(stats.players[striker].goals, 1, "{striker}");
        assert_eq!(stats.players[striker].shots, 1);
        for (index, player) in stats.players.iter().enumerate() {
            if index != striker {
                assert_eq!(player.goals, 0, "{index}");
            }
            assert_eq!(player.assists, 0, "{index}");
        }
    }
}

#[test]
fn carry_in_goal_credits_the_carrier_without_a_kick_outcome() {
    for (carrier, conceding) in [(A_9, Team::B), (B_10, Team::A)] {
        let journal = [
            possession(1.0, carrier),
            football_event(2.0, FootballEvent::Goal(conceding)),
        ];
        let stats = stats_of(&journal, 2.0);

        assert_eq!(stats.players[carrier].goals, 1, "{carrier}");
        assert_eq!(stats.players[carrier].shots, 0);
    }
}

#[test]
fn accurate_pass_before_goal_credits_scorer_and_assister_for_both_teams() {
    let lines = [[A_9, A_10, A_11], [B_9, B_10, B_11]];
    for [passer, scorer, _third] in lines {
        let conceding = team_of(passer).opposite();
        let journal = [
            kick(1.0, passer, "pass_to_#9"),
            possession(1.5, scorer),
            kick_outcome(2.0, scorer),
            football_event(2.5, FootballEvent::Goal(conceding)),
        ];
        let stats = stats_of(&journal, 2.5);

        assert_eq!(stats.players[scorer].goals, 1, "{scorer}");
        assert_eq!(stats.players[passer].assists, 1, "{passer}");
        assert_eq!(stats.players[scorer].assists, 0, "{scorer}");
        assert_eq!(stats.players[passer].goals, 0, "{passer}");
    }
}

#[test]
fn two_pass_chain_credits_only_the_immediately_preceding_assister() {
    for [first, second, scorer] in [[A_9, A_10, A_11], [B_9, B_10, B_11]] {
        let conceding = team_of(first).opposite();
        let journal = [
            kick(1.0, first, "pass_to_#9"),
            possession(1.5, second),
            kick(2.0, second, "pass_to_#9"),
            possession(2.5, scorer),
            kick_outcome(3.0, scorer),
            football_event(3.5, FootballEvent::Goal(conceding)),
        ];
        let stats = stats_of(&journal, 3.5);

        assert_eq!(stats.players[first].assists, 0);
        assert_eq!(stats.players[second].assists, 1);
        assert_eq!(stats.players[scorer].goals, 1);
        assert_eq!(stats.players[scorer].assists, 0);
    }
}

#[test]
fn pass_back_goal_credits_teammate_and_never_self_assists() {
    for [first, second, _third] in [[A_9, A_10, A_11], [B_9, B_10, B_11]] {
        let conceding = team_of(first).opposite();
        let journal = [
            kick(1.0, first, "pass_to_#9"),
            possession(1.5, second),
            kick(2.0, second, "pass_to_#9"),
            possession(2.5, first),
            kick_outcome(3.0, first),
            football_event(3.5, FootballEvent::Goal(conceding)),
        ];
        let stats = stats_of(&journal, 3.5);

        assert_eq!(stats.players[first].goals, 1);
        assert_eq!(stats.players[second].assists, 1);
        assert_eq!(stats.players[first].assists, 0);
    }
}

#[test]
fn own_rebound_after_a_shot_does_not_credit_a_stale_assist() {
    let [passer, scorer, _third] = [A_9, A_10, A_11];
    let journal = [
        kick(1.0, passer, "pass_to_#9"),
        possession(1.5, scorer),
        shot(1.8, scorer),
        kick_outcome(2.0, scorer),
        possession(2.5, scorer),
        kick_outcome(3.0, scorer),
        football_event(3.5, FootballEvent::Goal(Team::B)),
    ];
    let stats = stats_of(&journal, 3.5);

    assert_eq!(stats.players[scorer].goals, 1);
    assert_eq!(stats.players[passer].assists, 0);
}

#[test]
fn opponent_touch_interrupts_assist_eligibility() {
    let journal = [
        kick(1.0, A_9, "pass_to_#9"),
        possession(1.5, A_10),
        possession(2.0, B_9),
        possession(2.5, A_11),
        kick_outcome(3.0, A_11),
        football_event(3.5, FootballEvent::Goal(Team::B)),
    ];
    let stats = stats_of(&journal, 3.5);

    assert_eq!(stats.players[A_11].goals, 1);
    assert_eq!(stats.players[A_9].assists, 0);
    assert_eq!(stats.players[A_10].assists, 0);
}

#[test]
fn defender_own_goal_credits_no_player_goal_or_assist() {
    for (defender, conceding) in [(B_9, Team::B), (A_9, Team::A)] {
        let journal = [
            possession(1.0, defender),
            kick_outcome(1.5, defender),
            football_event(2.0, FootballEvent::Goal(conceding)),
        ];
        let stats = stats_of(&journal, 2.0);

        for player in &stats.players {
            assert_eq!(player.goals, 0, "{defender}");
            assert_eq!(player.assists, 0, "{defender}");
        }
    }
}

#[test]
fn own_goal_credits_no_goals_and_assists_only_when_scoring_team_passed() {
    for (passer, receiver, defender, conceding) in
        [(A_9, A_10, B_9, Team::B), (B_9, B_10, A_9, Team::A)]
    {
        let deflection = [
            play(0.5),
            kick(1.0, passer, "pass_to_#9"),
            possession(1.5, receiver),
            kick_outcome(1.8, defender),
            football_event(2.0, FootballEvent::Goal(conceding)),
        ];
        let stats = stats_of(&deflection, 2.0);
        for player in &stats.players {
            assert_eq!(player.goals, 0, "{passer}");
        }
        assert_eq!(stats.players[passer].assists, 1, "{passer}");
        assert_eq!(stats.players[receiver].assists, 0, "{receiver}");
        assert_eq!(stats.players[defender].assists, 0, "{defender}");

        let defender_possession = [
            play(0.5),
            kick(1.0, passer, "pass_to_#9"),
            possession(1.5, receiver),
            possession(1.8, defender),
            kick_outcome(2.0, defender),
            football_event(2.5, FootballEvent::Goal(conceding)),
        ];
        let stats = stats_of(&defender_possession, 2.5);
        for player in &stats.players {
            assert_eq!(player.goals, 0, "{passer}");
            assert_eq!(player.assists, 0, "{passer}");
        }
    }
}

#[test]
fn malformed_or_unknown_external_events_are_ignored() {
    let journal = [
        possession(1.0, A_9),
        kick_outcome(1.5, A_9),
        entry(
            2.0,
            JournalEvent::External {
                kind: crate::game_manager::FOOTBALL_EVENT_KIND.to_string(),
                data: serde_json::json!("not an event"),
            },
        ),
        entry(
            2.1,
            JournalEvent::External {
                kind: "other".to_string(),
                data: serde_json::json!({"Goal": "Team::B"}),
            },
        ),
        entry(
            2.2,
            JournalEvent::External {
                kind: crate::game_manager::FOOTBALL_EVENT_KIND.to_string(),
                data: serde_json::json!({"Unknown": 1}),
            },
        ),
    ];

    let stats = stats_of(&journal, 2.2);

    for player in &stats.players {
        assert_eq!(player.goals, 0);
        assert_eq!(player.assists, 0);
    }
}

#[test]
fn player_counters_ignore_events_after_now() {
    let journal = [
        shot(0.9, A_9),
        kick(1.0, A_9, "pass_to_#9"),
        possession(1.1, A_10),
        kick_outcome(1.2, A_10),
        football_event(1.5, FootballEvent::Goal(Team::B)),
        possession(3.0, B_9),
        shot(3.1, B_9),
        kick(3.2, B_9, "pass_to_#9"),
        possession(3.3, B_10),
        kick_outcome(3.4, B_10),
        football_event(3.5, FootballEvent::Goal(Team::A)),
    ];

    let stats = stats_of(&journal, 2.0);

    assert_eq!(stats.players[A_9].shots, 1);
    assert_eq!(stats.players[A_9].passes, 1);
    assert_eq!(stats.players[A_9].accurate_passes, 1);
    assert_eq!(stats.players[A_9].assists, 1);
    assert_eq!(stats.players[A_10].goals, 1);
    assert_eq!(stats.players[A_10].passes_received, 1);
    for index in [B_9, B_10, B_11] {
        let player = stats.players[index];
        assert_eq!(player.goals, 0, "{index}");
        assert_eq!(player.assists, 0, "{index}");
        assert_eq!(player.shots, 0, "{index}");
        assert_eq!(player.passes, 0, "{index}");
        assert_eq!(player.touches, 0, "{index}");
    }
}

#[test]
fn won_tackle_updates_contest_counters_without_double_counting_recovery() {
    for (owner, defender, other_defender) in [(A_9, B_9, B_10), (B_9, A_9, A_10)] {
        let journal = [
            play(0.5),
            possession(1.0, owner),
            contest(
                1.5,
                Some(owner),
                &[owner, defender, other_defender],
                defender,
            ),
            possession(1.5, defender),
        ];
        let stats = stats_of(&journal, 2.5);
        let owner_team = team_of(owner);
        let defending_team = team_of(defender);

        let defense = stats.team(defending_team);
        assert_eq!(defense.tackles, 1);
        assert_eq!(defense.successful_tackles, 1);
        assert_eq!(defense.recoveries, 0);
        assert_eq!(defense.turnovers, 0);

        let carrying = stats.team(owner_team);
        assert_eq!(carrying.dribbles, 1);
        assert_eq!(carrying.successful_dribbles, 0);
        assert_eq!(carrying.turnovers, 1);

        assert_eq!(stats.players[defender].tackles, 1);
        assert_eq!(stats.players[defender].successful_tackles, 1);
        assert_eq!(stats.players[defender].recoveries, 0);
        assert_eq!(stats.players[other_defender].tackles, 1);
        assert_eq!(stats.players[other_defender].successful_tackles, 0);
        assert_eq!(stats.players[owner].dribbles, 1);
        assert_eq!(stats.players[owner].successful_dribbles, 0);
        assert_eq!(stats.players[owner].turnovers, 1);
    }
}

#[test]
fn retained_dribble_updates_team_and_player_counters() {
    for (owner, defender, other_defender) in [(A_9, B_9, B_10), (B_9, A_9, A_10)] {
        let journal = [
            play(0.5),
            possession(1.0, owner),
            contest(1.5, Some(owner), &[owner, defender, other_defender], owner),
        ];
        let stats = stats_of(&journal, 2.5);
        let owner_team = team_of(owner);
        let defending_team = team_of(defender);

        let defense = stats.team(defending_team);
        assert_eq!(defense.tackles, 1);
        assert_eq!(defense.successful_tackles, 0);
        assert_eq!(defense.recoveries, 0);
        assert_eq!(defense.turnovers, 0);

        let carrying = stats.team(owner_team);
        assert_eq!(carrying.dribbles, 1);
        assert_eq!(carrying.successful_dribbles, 1);
        assert_eq!(carrying.turnovers, 0);

        assert_eq!(stats.players[owner].dribbles, 1);
        assert_eq!(stats.players[owner].successful_dribbles, 1);
        assert_eq!(stats.players[owner].turnovers, 0);
        assert_eq!(stats.players[defender].tackles, 1);
        assert_eq!(stats.players[defender].successful_tackles, 0);
        assert_eq!(stats.players[other_defender].tackles, 1);
        assert_eq!(stats.players[other_defender].successful_tackles, 0);
    }
}

#[test]
fn contested_loose_ball_credits_winner_recovery_only_once() {
    for winner in [A_9, B_9] {
        let opponent = if team_of(winner) == Team::A { B_9 } else { A_9 };
        let journal = [
            play(0.5),
            contest(1.0, None, &[winner, opponent], winner),
            possession(1.0, winner),
        ];
        let stats = stats_of(&journal, 1.5);
        let winner_team = team_of(winner);

        assert_eq!(stats.team(winner_team).recoveries, 1, "{winner}");
        assert_eq!(stats.team(winner_team.opposite()).recoveries, 0);
        assert_eq!(stats.players[winner].recoveries, 1);
        for team in [Team::A, Team::B] {
            let team_stats = stats.team(team);
            assert_eq!(team_stats.tackles, 0);
            assert_eq!(team_stats.dribbles, 0);
            assert_eq!(team_stats.turnovers, 0);
        }
    }
}

#[test]
fn loose_ball_pickup_credits_recovery() {
    for player in [A_9, B_10] {
        let stats = stats_of(&[play(0.5), possession(1.0, player)], 1.5);
        let team = team_of(player);

        assert_eq!(stats.team(team).recoveries, 1, "{player}");
        assert_eq!(stats.team(team.opposite()).recoveries, 0);
        assert_eq!(stats.players[player].recoveries, 1);
    }
}

#[test]
fn intercepted_pass_credits_turnover_and_recovery() {
    for (passer, interceptor) in [(A_9, B_9), (B_9, A_9)] {
        let journal = [
            play(0.5),
            kick(1.0, passer, "pass_to_#9"),
            possession(1.5, interceptor),
        ];
        let stats = stats_of(&journal, 2.0);
        let passing_team = team_of(passer);
        let intercepting_team = team_of(interceptor);

        assert_eq!(stats.team(passing_team).turnovers, 1, "{passer}");
        assert_eq!(stats.players[passer].turnovers, 1);
        assert_eq!(stats.team(intercepting_team).recoveries, 1);
        assert_eq!(stats.players[interceptor].recoveries, 1);
        assert_eq!(stats.players[interceptor].passes_received, 0);
    }
}

#[test]
fn pass_out_of_bounds_via_setup_credits_passer_turnover() {
    let journal = [
        play(0.5),
        kick(1.0, A_9, "pass_to_#9"),
        setup(1.5, "throw in"),
    ];

    let stats = stats_of(&journal, 2.0);

    assert_eq!(stats.team_a.turnovers, 1);
    assert_eq!(stats.team_a.recoveries, 0);
    assert_eq!(stats.players[A_9].turnovers, 1);
    assert_eq!(stats.players[A_9].accurate_passes, 0);
}

#[test]
fn initial_kickoff_handoff_without_stage_change_is_not_a_recovery() {
    for player in [A_9, B_9] {
        let journal = [possession(9.25, player), restart(9.25, "kick off")];
        let stats = stats_of(&journal, 10.0);
        let team = team_of(player);

        assert_eq!(stats.team(team).recoveries, 0, "{player}");
        assert_eq!(stats.team(team.opposite()).recoveries, 0, "{player}");
        assert_eq!(stats.players[player].recoveries, 0, "{player}");
        assert_eq!(stats.players[player].touches, 1, "{player}");
    }
}

#[test]
fn setup_to_restart_handoff_does_not_count_as_recovery() {
    let cases: Vec<Vec<JournalEntry>> = vec![
        vec![
            play(0.5),
            setup(1.0, "throw in"),
            possession(2.0, A_9),
            restart(2.0, "throw in"),
        ],
        vec![play(0.5), restart(1.0, "throw in"), possession(1.5, B_9)],
    ];

    for journal in cases {
        let stats = stats_of(&journal, 3.0);
        assert_eq!(stats.team_a.recoveries, 0, "{journal:?}");
        assert_eq!(stats.team_b.recoveries, 0, "{journal:?}");
        for player in &stats.players {
            assert_eq!(player.recoveries, 0, "{journal:?}");
        }
    }
}

#[test]
fn out_of_bounds_turnovers_depend_on_restart_team() {
    for (last_player, last_team) in [(A_9, Team::A), (B_9, Team::B)] {
        for event in [
            FootballEvent::Touchline(Point3D::from_meters(0.0, 0.0, 30.0), last_team),
            FootballEvent::GoalLine(Point3D::from_meters(50.0, 0.0, 0.0), last_team),
        ] {
            for (restart_team, expected) in [(last_team.opposite(), 1u32), (last_team, 0u32)] {
                let journal = [
                    play(0.5),
                    possession(1.0, last_player),
                    kick_outcome(1.5, last_player),
                    football_event(2.0, event.clone()),
                    restart_set(2.0, Some(restart_team)),
                    setup(2.0, "throw in"),
                ];
                let stats = stats_of(&journal, 3.0);

                assert_eq!(stats.team(last_team).turnovers, expected, "{event:?}");
                assert_eq!(stats.team(last_team.opposite()).turnovers, 0, "{event:?}");
                assert_eq!(stats.players[last_player].turnovers, expected);
            }
        }
    }
}

#[test]
fn out_of_bounds_pass_is_counted_as_a_single_turnover() {
    let journal = [
        play(0.5),
        kick(1.0, A_9, "pass_to_#9"),
        kick_outcome(1.2, A_9),
        football_event(
            1.5,
            FootballEvent::Touchline(Point3D::from_meters(0.0, 0.0, 30.0), Team::A),
        ),
        restart_set(1.5, Some(Team::B)),
        setup(1.5, "throw in"),
    ];

    let stats = stats_of(&journal, 2.0);

    assert_eq!(stats.team_a.turnovers, 1);
    assert_eq!(stats.players[A_9].turnovers, 1);
    assert_eq!(stats.team_b.recoveries, 0);
}

#[test]
fn goalkeeper_saves_count_opponent_shot_pickups_for_both_teams() {
    for (shooter, goalkeeper, saving_team) in [(A_9, B_GK, Team::B), (B_9, A_GK, Team::A)] {
        let journal = [play(0.5), shot(1.0, shooter), possession(1.5, goalkeeper)];
        let stats = stats_of(&journal, 2.0);

        assert_eq!(stats.team(saving_team).saves, 1, "{shooter}");
        assert_eq!(stats.team(saving_team.opposite()).saves, 0);
        assert_eq!(stats.players[goalkeeper].saves, 1);
        for (index, player) in stats.players.iter().enumerate() {
            if index != goalkeeper {
                assert_eq!(player.saves, 0, "{index}");
            }
        }
    }
}

#[test]
fn goalkeeper_save_survives_intermediate_loose_ball_possession() {
    for (shooter, goalkeeper, saving_team) in [(A_9, B_GK, Team::B), (B_9, A_GK, Team::A)] {
        let journal = [
            play(0.5),
            shot(1.0, shooter),
            possession_none(1.2),
            possession(1.5, goalkeeper),
        ];
        let stats = stats_of(&journal, 2.0);

        assert_eq!(stats.team(saving_team).saves, 1, "{shooter}");
        assert_eq!(stats.players[goalkeeper].saves, 1);
    }
}

#[test]
fn outfield_pickup_and_later_pass_to_goalkeeper_does_not_count_as_save() {
    for (shooter, outfield, goalkeeper) in [(A_9, B_9, B_GK), (B_9, A_9, A_GK)] {
        let journal = [
            play(0.5),
            shot(1.0, shooter),
            possession(1.5, outfield),
            kick(2.0, outfield, "pass_to_#1"),
            possession(2.5, goalkeeper),
        ];
        let stats = stats_of(&journal, 3.0);

        assert_eq!(stats.team_a.saves, 0);
        assert_eq!(stats.team_b.saves, 0);
        assert_eq!(stats.players[goalkeeper].saves, 0);
    }
}

#[test]
fn own_team_shot_and_own_goalkeeper_pickup_is_not_a_save() {
    for (shooter, goalkeeper) in [(A_9, A_GK), (B_9, B_GK)] {
        let journal = [play(0.5), shot(1.0, shooter), possession(1.5, goalkeeper)];
        let stats = stats_of(&journal, 2.0);

        assert_eq!(stats.team_a.saves, 0);
        assert_eq!(stats.team_b.saves, 0);
        assert_eq!(stats.players[goalkeeper].saves, 0);
    }
}

#[test]
fn goalkeeper_pickup_after_setup_does_not_count_as_save() {
    for (shooter, goalkeeper) in [(A_9, B_GK), (B_9, A_GK)] {
        let journal = [
            play(0.5),
            shot(1.0, shooter),
            setup(1.5, "throw in"),
            possession(2.0, goalkeeper),
        ];
        let stats = stats_of(&journal, 3.0);

        assert_eq!(stats.team_a.saves, 0);
        assert_eq!(stats.team_b.saves, 0);
        assert_eq!(stats.players[goalkeeper].saves, 0);
    }
}

#[test]
fn section_four_counters_ignore_events_after_now() {
    let journal = [
        play(0.5),
        contest(1.0, None, &[A_9, B_9], A_9),
        possession(1.0, A_9),
        shot(3.0, B_9),
        possession(3.2, A_GK),
        contest(3.3, Some(A_9), &[A_9, B_9], B_9),
        possession(3.4, B_9),
    ];

    let stats = stats_of(&journal, 1.5);

    assert_eq!(stats.team_a.recoveries, 1);
    assert_eq!(stats.team_b.recoveries, 0);
    assert_eq!(stats.team_a.saves, 0);
    assert_eq!(stats.team_b.saves, 0);
    assert_eq!(stats.team_b.turnovers, 0);
    assert_eq!(stats.players[A_GK].saves, 0);
    assert_eq!(stats.players[B_9].recoveries, 0);
    assert_eq!(stats.players[A_9].turnovers, 0);
    assert_eq!(stats.players[B_9].tackles, 0);
}

fn game_config() -> GameConfig {
    let mut config = crate::test_utils::single_player_config();
    config.players = roster();
    config
}

fn apply_to_state(
    stats: &MatchStats,
    now: f32,
    score_a: f64,
    score_b: f64,
) -> ynwa_core::game::GameState {
    let mut game = GameBuilder::new(game_config(), deterministic_rng())
        .with_stage(GameStage::Play)
        .build();
    game.state
        .team_stats
        .entry(Team::A)
        .or_default()
        .set("score", score_a);
    game.state
        .team_stats
        .entry(Team::B)
        .or_default()
        .set("score", score_b);
    apply_match_stats_to_state(&mut game.state, stats, now);
    game.state
}

fn close_f64(actual: f64, expected: f64) -> bool {
    (actual - expected).abs() < 1e-4
}

#[test]
fn team_percentages_use_approved_formulas() {
    let stats = MatchStats {
        team_a: TeamStats {
            possession_time: 60.0,
            play_time: 120.0,
            shots: 4,
            passes: 10,
            accurate_passes: 7,
            ..TeamStats::default()
        },
        team_b: TeamStats {
            possession_time: 40.0,
            play_time: 120.0,
            ..TeamStats::default()
        },
        players: vec![PlayerStats::default(); PLAYER_COUNT],
    };

    let state = apply_to_state(&stats, 180.0, 1.0, 0.0);
    let team_a = &state.team_stats[&Team::A];
    assert!(close_f64(team_a.get("possession_pct"), 60.0));
    assert!(close_f64(
        team_a.get("play_time_pct"),
        100.0 * 120.0 / 180.0
    ));
    assert!(close_f64(team_a.get("pass_accuracy_pct"), 70.0));
    assert!(close_f64(team_a.get("shot_conversion_pct"), 25.0));
    assert_eq!(team_a.get("tackle_success_pct"), 0.0);
    assert_eq!(team_a.get("dribble_success_pct"), 0.0);
    assert_eq!(team_a.get("score"), 1.0);

    let team_b = &state.team_stats[&Team::B];
    assert!(close_f64(team_b.get("possession_pct"), 40.0));
    assert_eq!(team_b.get("score"), 0.0);
}

#[test]
fn percentages_are_zero_on_zero_denominators() {
    let cases = [
        (MatchStats::default(), 0.0),
        (MatchStats::default(), 180.0),
        (
            MatchStats {
                team_a: TeamStats {
                    play_time: 50.0,
                    ..TeamStats::default()
                },
                team_b: TeamStats {
                    play_time: 50.0,
                    ..TeamStats::default()
                },
                players: vec![PlayerStats::default(); PLAYER_COUNT],
            },
            0.0,
        ),
    ];

    for (mut stats, now) in cases {
        if stats.players.is_empty() {
            stats.players = vec![PlayerStats::default(); PLAYER_COUNT];
        }
        let state = apply_to_state(&stats, now, 0.0, 0.0);
        for team in [Team::A, Team::B] {
            let team_stats = &state.team_stats[&team];
            for key in [
                "possession_pct",
                "play_time_pct",
                "pass_accuracy_pct",
                "tackle_success_pct",
                "dribble_success_pct",
                "shot_conversion_pct",
            ] {
                assert_eq!(team_stats.get(key), 0.0, "{team:?} {key}");
            }
        }
        for (index, player_stats) in state.player_stats.iter().enumerate() {
            for key in [
                "pass_accuracy_pct",
                "tackle_success_pct",
                "dribble_success_pct",
                "shot_conversion_pct",
            ] {
                assert_eq!(player_stats.get(key), 0.0, "{index} {key}");
            }
        }
    }
}

#[test]
fn possession_and_play_time_percentages_cover_boundary_ratios() {
    for (a_possession, b_possession, expected) in [
        (0.0, 0.0, 0.0),
        (50.0, 50.0, 50.0),
        (80.0, 20.0, 80.0),
        (0.0, 60.0, 0.0),
        (60.0, 0.0, 100.0),
    ] {
        let stats = MatchStats {
            team_a: TeamStats {
                possession_time: a_possession,
                ..TeamStats::default()
            },
            team_b: TeamStats {
                possession_time: b_possession,
                ..TeamStats::default()
            },
            players: vec![PlayerStats::default(); PLAYER_COUNT],
        };
        let state = apply_to_state(&stats, 100.0, 0.0, 0.0);
        assert!(
            close_f64(state.team_stats[&Team::A].get("possession_pct"), expected),
            "{a_possession}/{b_possession}"
        );
    }

    for (play_time, now, expected) in [
        (0.0, 100.0, 0.0),
        (50.0, 100.0, 50.0),
        (100.0, 100.0, 100.0),
        (120.0, 180.0, 100.0 * 120.0 / 180.0),
        (50.0, 0.0, 0.0),
        (0.0, 0.0, 0.0),
    ] {
        let stats = MatchStats {
            team_a: TeamStats {
                play_time,
                ..TeamStats::default()
            },
            team_b: TeamStats {
                play_time,
                ..TeamStats::default()
            },
            players: vec![PlayerStats::default(); PLAYER_COUNT],
        };
        let state = apply_to_state(&stats, now, 0.0, 0.0);
        assert!(
            close_f64(state.team_stats[&Team::A].get("play_time_pct"), expected),
            "{play_time}/{now}"
        );
        assert!(close_f64(
            state.team_stats[&Team::B].get("play_time_pct"),
            expected
        ));
    }
}

#[test]
fn team_ratio_percentages_cover_zero_half_and_full_ratios() {
    let cases = [
        (0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0.0f64, 0.0f64),
        (2, 1, 2, 1, 2, 1, 2, 1.0, 50.0),
        (4, 4, 4, 4, 4, 4, 4, 4.0, 100.0),
    ];

    for (passes, accurate, tackles, succ_t, dribbles, succ_d, shots, goals, expected) in cases {
        for team in [Team::A, Team::B] {
            let mut stats = MatchStats {
                players: vec![PlayerStats::default(); PLAYER_COUNT],
                ..MatchStats::default()
            };
            let team_stats = if team == Team::A {
                &mut stats.team_a
            } else {
                &mut stats.team_b
            };
            team_stats.passes = passes;
            team_stats.accurate_passes = accurate;
            team_stats.tackles = tackles;
            team_stats.successful_tackles = succ_t;
            team_stats.dribbles = dribbles;
            team_stats.successful_dribbles = succ_d;
            team_stats.shots = shots;
            let state = apply_to_state(
                &stats,
                100.0,
                if team == Team::A { goals } else { 0.0 },
                if team == Team::B { goals } else { 0.0 },
            );
            let applied = &state.team_stats[&team];
            assert!(close_f64(applied.get("pass_accuracy_pct"), expected));
            assert!(close_f64(applied.get("tackle_success_pct"), expected));
            assert!(close_f64(applied.get("dribble_success_pct"), expected));
            assert!(close_f64(applied.get("shot_conversion_pct"), expected));
        }
    }
}

#[test]
fn player_percentages_cover_zero_half_and_full_ratios() {
    let cases = [
        (0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0.0f64),
        (2, 1, 2, 1, 2, 1, 2, 1, 50.0),
        (4, 4, 4, 4, 4, 4, 4, 4, 100.0),
    ];

    for (passes, accurate, tackles, succ_t, dribbles, succ_d, shots, goals, expected) in cases {
        for player_index in [A_9, A_GK, B_9, B_GK] {
            let mut stats = MatchStats {
                players: vec![PlayerStats::default(); PLAYER_COUNT],
                ..MatchStats::default()
            };
            stats.players[player_index] = PlayerStats {
                passes,
                accurate_passes: accurate,
                tackles,
                successful_tackles: succ_t,
                dribbles,
                successful_dribbles: succ_d,
                shots,
                goals,
                ..PlayerStats::default()
            };
            let state = apply_to_state(&stats, 100.0, 0.0, 0.0);
            let applied = &state.player_stats[player_index];
            assert!(close_f64(applied.get("pass_accuracy_pct"), expected));
            assert!(close_f64(applied.get("tackle_success_pct"), expected));
            assert!(close_f64(applied.get("dribble_success_pct"), expected));
            assert!(close_f64(applied.get("shot_conversion_pct"), expected));
        }
    }
}

#[test]
fn apply_match_stats_writes_all_keys_and_translates_distance_covered() {
    let mut game = GameBuilder::new(game_config(), deterministic_rng())
        .with_stage(GameStage::Play)
        .build();
    for (index, player_state) in game.state.player_states.iter_mut().enumerate() {
        player_state.telemetry.play_distance = Length::new::<meter>(index as f32 + 0.5);
    }
    game.state
        .team_stats
        .entry(Team::A)
        .or_default()
        .set("score", 2.0);
    game.state
        .team_stats
        .entry(Team::B)
        .or_default()
        .set("score", 1.0);

    let team_a = TeamStats {
        possession_time: 10.0,
        play_time: 20.0,
        shots: 4,
        passes: 8,
        accurate_passes: 6,
        tackles: 5,
        successful_tackles: 4,
        dribbles: 3,
        successful_dribbles: 2,
        corners: 1,
        throw_ins: 2,
        goal_kicks: 3,
        recoveries: 4,
        turnovers: 5,
        saves: 6,
    };
    let team_b = TeamStats {
        possession_time: 30.0,
        play_time: 20.0,
        shots: 8,
        passes: 4,
        accurate_passes: 1,
        tackles: 2,
        successful_tackles: 1,
        dribbles: 1,
        successful_dribbles: 0,
        corners: 4,
        throw_ins: 5,
        goal_kicks: 6,
        recoveries: 7,
        turnovers: 8,
        saves: 9,
    };
    let mut stats = MatchStats {
        team_a,
        team_b,
        players: vec![PlayerStats::default(); PLAYER_COUNT],
    };
    for (index, player) in stats.players.iter_mut().enumerate() {
        let base = index as u32 + 1;
        *player = PlayerStats {
            touches: base,
            possession_time: base as f32,
            goals: base,
            assists: base + 1,
            shots: base + 2,
            passes: base + 3,
            accurate_passes: base + 4,
            passes_received: base + 5,
            tackles: base + 6,
            successful_tackles: base + 7,
            dribbles: base + 8,
            successful_dribbles: base + 9,
            recoveries: base + 10,
            turnovers: base + 11,
            saves: base + 12,
        };
    }

    apply_match_stats_to_state(&mut game.state, &stats, 90.0);

    let has_key =
        |set: &ynwa_core::game::StatSet, key: &str| set.iter().any(|(present, _)| present == key);
    for team in [Team::A, Team::B] {
        let applied = &game.state.team_stats[&team];
        for key in [
            "possession_time",
            "play_time",
            "shots",
            "passes",
            "accurate_passes",
            "tackles",
            "successful_tackles",
            "dribbles",
            "successful_dribbles",
            "corners",
            "throw_ins",
            "goal_kicks",
            "recoveries",
            "turnovers",
            "saves",
            "possession_pct",
            "play_time_pct",
            "pass_accuracy_pct",
            "tackle_success_pct",
            "dribble_success_pct",
            "shot_conversion_pct",
        ] {
            assert!(has_key(applied, key), "{team:?} missing {key}");
        }
    }
    assert_eq!(game.state.team_stats[&Team::A].get("score"), 2.0);
    assert_eq!(game.state.team_stats[&Team::B].get("score"), 1.0);

    for (index, stats) in stats.players.iter().enumerate() {
        let applied = &game.state.player_stats[index];
        assert!(
            close_f64(applied.get("distance_covered"), index as f64 + 0.5),
            "player {index} distance"
        );
        for (key, expected) in [
            ("touches", stats.touches as f64),
            ("possession_time", stats.possession_time as f64),
            ("goals", stats.goals as f64),
            ("assists", stats.assists as f64),
            ("shots", stats.shots as f64),
            ("passes", stats.passes as f64),
            ("accurate_passes", stats.accurate_passes as f64),
            ("passes_received", stats.passes_received as f64),
            ("tackles", stats.tackles as f64),
            ("successful_tackles", stats.successful_tackles as f64),
            ("dribbles", stats.dribbles as f64),
            ("successful_dribbles", stats.successful_dribbles as f64),
            ("recoveries", stats.recoveries as f64),
            ("turnovers", stats.turnovers as f64),
            ("saves", stats.saves as f64),
        ] {
            assert_eq!(applied.get(key), expected, "player {index} {key}");
        }
        for key in [
            "pass_accuracy_pct",
            "tackle_success_pct",
            "dribble_success_pct",
            "shot_conversion_pct",
        ] {
            assert!(has_key(applied, key), "player {index} missing {key}");
        }
    }
}

#[test]
fn apply_match_stats_writes_team_keys_into_team_stats() {
    let mut game = GameBuilder::new(game_config(), deterministic_rng())
        .with_stage(GameStage::Play)
        .build();
    let stats = MatchStats {
        team_a: TeamStats {
            possession_time: 12.5,
            shots: 3,
            passes: 40,
            accurate_passes: 30,
            tackles: 5,
            successful_tackles: 2,
            dribbles: 8,
            successful_dribbles: 2,
            ..TeamStats::default()
        },
        team_b: TeamStats {
            possession_time: 7.5,
            shots: 1,
            passes: 25,
            accurate_passes: 20,
            tackles: 8,
            successful_tackles: 6,
            dribbles: 5,
            successful_dribbles: 3,
            ..TeamStats::default()
        },
        players: vec![PlayerStats::default(); PLAYER_COUNT],
    };

    apply_match_stats_to_state(&mut game.state, &stats, 10.0);

    let team_a = &game.state.team_stats[&Team::A];
    assert_eq!(team_a.get("possession_time"), 12.5);
    assert_eq!(team_a.get("shots"), 3.0);
    assert_eq!(team_a.get("passes"), 40.0);
    assert_eq!(team_a.get("accurate_passes"), 30.0);
    assert_eq!(team_a.get("tackles"), 5.0);
    assert_eq!(team_a.get("successful_tackles"), 2.0);
    assert_eq!(team_a.get("dribbles"), 8.0);
    assert_eq!(team_a.get("successful_dribbles"), 2.0);

    let team_b = &game.state.team_stats[&Team::B];
    assert_eq!(team_b.get("possession_time"), 7.5);
    assert_eq!(team_b.get("shots"), 1.0);
    assert_eq!(team_b.get("passes"), 25.0);
    assert_eq!(team_b.get("accurate_passes"), 20.0);
    assert_eq!(team_b.get("tackles"), 8.0);
    assert_eq!(team_b.get("successful_tackles"), 6.0);
    assert_eq!(team_b.get("dribbles"), 5.0);
    assert_eq!(team_b.get("successful_dribbles"), 3.0);
}
