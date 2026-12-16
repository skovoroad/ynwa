use super::{
    apply_match_stats_to_state, compute_match_stats, BallControlEvent, MatchStats, TeamStats,
    FOOTBALL_STAT_EVENT_KIND,
};
use ynwa_core::field::zones::Point3D;
use ynwa_core::game::{Decision, GameBuilder, GameStage};
use ynwa_core::journal::{JournalEntry, JournalEvent, JournalPlayerRef};
use ynwa_core::team::Team;

use crate::test_utils::{deterministic_rng, single_player_config};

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

fn decision(timestamp: f32, team: Team, decision: Decision, reason: &str) -> JournalEntry {
    entry(
        timestamp,
        JournalEvent::DecisionAssigned {
            player_index: 0,
            team,
            number: 1,
            decision,
            reason: Some(reason.to_string()),
        },
    )
}

fn kick(timestamp: f32, team: Team, reason: &str) -> JournalEntry {
    decision(
        timestamp,
        team,
        Decision::Kick {
            target: Point3D::on_ground(50.0, 30.0),
            speed: 20.0,
        },
        reason,
    )
}

fn possession(timestamp: f32, team: Option<Team>) -> JournalEntry {
    entry(
        timestamp,
        JournalEvent::PossessionChange {
            possessed_by: team.map(|_| 0),
            possessed_by_team: team,
            possessed_by_number: team.map(|_| 1),
            last_possessing_team: team,
        },
    )
}

fn stoppage(timestamp: f32) -> JournalEntry {
    entry(
        timestamp,
        JournalEvent::StageChange {
            stage: GameStage::Setup("throw in".to_string()),
        },
    )
}

fn player_ref(team: Team, number: u32) -> JournalPlayerRef {
    JournalPlayerRef {
        player_index: number as usize,
        team,
        number,
    }
}

fn contest(
    timestamp: f32,
    previous_owner: Option<JournalPlayerRef>,
    winner: JournalPlayerRef,
) -> JournalEntry {
    entry(
        timestamp,
        JournalEvent::PossessionContest {
            previous_owner,
            candidates: Vec::new(),
            winner,
        },
    )
}

#[test]
fn possession_time_sums_control_intervals() {
    let journal = [
        control(1.0, BallControlEvent::Achieved(Team::A)),
        control(3.0, BallControlEvent::Lost(Team::A)),
        control(4.0, BallControlEvent::Achieved(Team::B)),
    ];

    let stats = compute_match_stats(&journal, 6.0);

    assert_eq!(stats.team_a.possession_time, 2.0);
    assert_eq!(stats.team_b.possession_time, 2.0);
}

#[test]
fn events_after_now_are_ignored() {
    let journal = [
        control(1.0, BallControlEvent::Achieved(Team::A)),
        kick(1.5, Team::A, "pass_to_9"),
        control(3.0, BallControlEvent::Lost(Team::A)),
        possession(3.0, Some(Team::A)),
    ];

    let stats = compute_match_stats(&journal, 2.0);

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

    let stats = compute_match_stats(&journal, 4.0);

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
        let stats = compute_match_stats(&journal, 4.0);
        assert_eq!(stats.team_a.possession_time, expected, "{journal:?}");
    }
}

#[test]
fn shots_count_shoot_decisions() {
    let cases = [
        (Team::A, "shoot_to_goal"),
        (Team::A, "clear | shoot_to_goal"),
        (Team::B, "shoot_to_goal"),
        (Team::B, "clear | shoot_to_goal"),
    ];

    for (team, reason) in cases {
        let shot = decision(1.0, team, Decision::Shoot, reason);
        let stats = compute_match_stats(&[shot], 1.0);
        assert_eq!(stats.team(team).shots, 1, "{team:?} {reason}");
        assert_eq!(stats.team(team.opposite()).shots, 0, "{team:?} {reason}");
    }
}

#[test]
fn kick_to_goal_reason_does_not_count_as_a_shot() {
    let kick_to_goal = kick(1.0, Team::A, "kick_to_goal(50.0,30.0)");
    let pass = kick(1.0, Team::A, "pass_to_9");

    for entry in [kick_to_goal, pass] {
        let stats = compute_match_stats(std::slice::from_ref(&entry), 1.0);
        assert_eq!(stats.team_a.shots, 0, "{entry:?}");
    }
}

#[test]
fn run_decision_with_kick_to_goal_reason_does_not_count_as_a_shot() {
    let run_to_goal = decision(
        1.0,
        Team::A,
        Decision::Run(ynwa_core::game::DecisionTarget::Region(
            ynwa_core::region::Region::new(
                ynwa_core::region::GridCell::new(1, 1).unwrap(),
                ynwa_core::region::GridCell::new(1, 1).unwrap(),
            ),
        )),
        "kick_to_goal(50.0,30.0)",
    );

    let stats = compute_match_stats(&[run_to_goal], 1.0);
    assert_eq!(stats.team_a.shots, 0);
}

#[test]
fn passes_count_pass_to_decisions() {
    for team in [Team::A, Team::B] {
        let stats = compute_match_stats(&[kick(1.0, team, "pass_to_9")], 1.0);
        assert_eq!(stats.team(team).passes, 1, "{team:?}");
        assert_eq!(stats.team(team.opposite()).passes, 0, "{team:?}");
    }
}

#[test]
fn accurate_pass_is_received_by_the_same_team() {
    for team in [Team::A, Team::B] {
        let journal = [kick(1.0, team, "pass_to_9"), possession(2.0, Some(team))];
        let stats = compute_match_stats(&journal, 2.0);

        assert_eq!(stats.team(team).passes, 1, "{team:?}");
        assert_eq!(stats.team(team).accurate_passes, 1, "{team:?}");
    }
}

#[test]
fn intercepted_or_out_of_bounds_pass_is_inaccurate() {
    let cases = [
        [
            kick(1.0, Team::A, "pass_to_9"),
            possession(2.0, Some(Team::B)),
        ],
        [kick(1.0, Team::A, "pass_to_9"), stoppage(2.0)],
    ];

    for journal in cases {
        let stats = compute_match_stats(&journal, 3.0);

        assert_eq!(stats.team_a.passes, 1);
        assert_eq!(stats.team_a.accurate_passes, 0);
    }
}

#[test]
fn tackles_count_contests_against_a_ball_owner() {
    let journal = [contest(
        1.0,
        Some(player_ref(Team::A, 1)),
        player_ref(Team::B, 2),
    )];

    let stats = compute_match_stats(&journal, 1.0);

    assert_eq!(stats.team_b.tackles, 1);
    assert_eq!(stats.team_a.tackles, 0);
}

#[test]
fn successful_tackles_require_winning_the_ball() {
    let cases = [
        (Some(player_ref(Team::A, 1)), player_ref(Team::B, 2), 1),
        (Some(player_ref(Team::A, 1)), player_ref(Team::A, 1), 0),
    ];

    for (previous_owner, winner, expected_successful) in cases {
        let stats = compute_match_stats(&[contest(1.0, previous_owner, winner)], 1.0);

        assert_eq!(stats.team_b.tackles, 1);
        assert_eq!(stats.team_b.successful_tackles, expected_successful);
    }
}

#[test]
fn dribble_attempts_count_contests_against_a_ball_owner() {
    let journal = [contest(
        1.0,
        Some(player_ref(Team::A, 1)),
        player_ref(Team::B, 2),
    )];

    let stats = compute_match_stats(&journal, 1.0);

    assert_eq!(stats.team_a.dribbles, 1);
    assert_eq!(stats.team_a.successful_dribbles, 0);
    assert_eq!(stats.team_b.dribbles, 0);
}

#[test]
fn successful_dribbles_require_retaining_the_ball() {
    let cases = [(player_ref(Team::A, 1), 1), (player_ref(Team::B, 2), 0)];

    for (winner, expected_successful) in cases {
        let owner = player_ref(Team::A, 1);
        let stats = compute_match_stats(&[contest(1.0, Some(owner), winner)], 1.0);

        assert_eq!(stats.team_a.dribbles, 1);
        assert_eq!(stats.team_a.successful_dribbles, expected_successful);
        assert_eq!(stats.team_b.tackles, 1);
        assert_eq!(stats.team_b.successful_tackles, 1 - expected_successful);
    }
}

#[test]
fn contested_loose_balls_are_neither_tackles_nor_dribbles() {
    let journal = [contest(1.0, None, player_ref(Team::B, 2))];

    let stats = compute_match_stats(&journal, 1.0);

    assert_eq!(stats.team_a.tackles, 0);
    assert_eq!(stats.team_b.tackles, 0);
    assert_eq!(stats.team_a.dribbles, 0);
    assert_eq!(stats.team_b.dribbles, 0);
}

#[test]
fn apply_match_stats_writes_all_eight_keys_into_team_stats() {
    let mut game = GameBuilder::new(single_player_config(), deterministic_rng())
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
        },
    };

    apply_match_stats_to_state(&mut game.state, &stats);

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
