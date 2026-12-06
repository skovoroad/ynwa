use super::{event_text, score_text, stats_block};
use serde_json::json;
use ynwa_core::field::zones::{Point3D, Velocity3D};
use ynwa_core::game::{Decision, GameStage};
use ynwa_core::journal::{JournalEvent, JournalPlayerRef};
use ynwa_core::team::Team;
use ynwa_football::events::FootballEvent;
use ynwa_football::statistics::{MatchStats, TeamStats};

fn external(kind: &str, data: serde_json::Value) -> JournalEvent {
    JournalEvent::External {
        kind: kind.to_string(),
        data,
    }
}

fn football_external(event: FootballEvent) -> JournalEvent {
    external(
        "football_event",
        serde_json::to_value(event).expect("serialize football event"),
    )
}

#[test]
fn score_text_uses_display_names() {
    let cases = [
        (("Home", 2, 1, "Away"), "Score: Home 2  :  1 Away"),
        (("Team A", 0, 3, "Team B"), "Score: Team A 0  :  3 Team B"),
    ];

    for ((team_a, score_a, score_b, team_b), expected) in cases {
        assert_eq!(score_text(team_a, score_a, score_b, team_b), expected);
    }
}

#[test]
fn decision_assigned_renders_player_and_decision() {
    let cases = [
        (Some("press".to_string()), "A#3 Stop (press)"),
        (None, "A#3 Stop"),
    ];

    for (reason, expected) in cases {
        let event = JournalEvent::DecisionAssigned {
            player_index: 3,
            team: Team::A,
            number: 3,
            decision: Decision::Stop,
            reason,
        };
        assert_eq!(event_text(&event), expected);
    }
}

#[test]
fn possession_change_renders_possessor_and_last_team() {
    let cases = [
        (
            JournalEvent::PossessionChange {
                possessed_by: Some(4),
                possessed_by_team: Some(Team::B),
                possessed_by_number: Some(4),
                last_possessing_team: Some(Team::B),
            },
            "Possession: B#4 (last team B)",
        ),
        (
            JournalEvent::PossessionChange {
                possessed_by: None,
                possessed_by_team: None,
                possessed_by_number: None,
                last_possessing_team: None,
            },
            "Possession: none (last team none)",
        ),
    ];

    for (event, expected) in cases {
        assert_eq!(event_text(&event), expected);
    }
}

#[test]
fn kick_outcome_renders_kicker() {
    let event = JournalEvent::KickOutcome {
        player_index: 2,
        team: Team::A,
        number: 2,
        ball_velocity: Velocity3D::default(),
    };

    assert_eq!(event_text(&event), "Kick by A#2");
}

#[test]
fn stage_change_renders_stage() {
    let cases = [
        (GameStage::Play, "Stage: Play"),
        (
            GameStage::Setup("corner".to_string()),
            "Stage: Setup(\"corner\")",
        ),
        (
            GameStage::Restart("corner".to_string()),
            "Stage: Restart (corner)",
        ),
    ];

    for (stage, expected) in cases {
        assert_eq!(event_text(&JournalEvent::StageChange { stage }), expected);
    }
}

#[test]
fn restart_set_renders_team_or_cleared() {
    let cases = [
        (
            JournalEvent::RestartSet {
                restart_position: Some(Point3D::default()),
                restart_team: Some(Team::A),
            },
            "Restart: team A",
        ),
        (
            JournalEvent::RestartSet {
                restart_position: Some(Point3D::default()),
                restart_team: None,
            },
            "Restart: cleared",
        ),
        (
            JournalEvent::RestartSet {
                restart_position: None,
                restart_team: None,
            },
            "Restart: cleared",
        ),
    ];

    for (event, expected) in cases {
        assert_eq!(event_text(&event), expected);
    }
}

#[test]
fn decisions_reset_renders_label() {
    assert_eq!(event_text(&JournalEvent::DecisionsReset), "Decisions reset");
}

#[test]
fn stat_update_renders_team_key_and_signed_delta() {
    let cases = [
        (
            JournalEvent::StatUpdate {
                team: Team::A,
                key: "score".to_string(),
                delta: 1.0,
            },
            "Stat: team A score +1",
        ),
        (
            JournalEvent::StatUpdate {
                team: Team::B,
                key: "fouls".to_string(),
                delta: -1.0,
            },
            "Stat: team B fouls -1",
        ),
    ];

    for (event, expected) in cases {
        assert_eq!(event_text(&event), expected);
    }
}

#[test]
fn football_external_events_keep_their_labels() {
    let point = Point3D::default();
    let cases = [
        (FootballEvent::Goal(Team::A), "Goal: team B"),
        (
            FootballEvent::Touchline(point, Team::B),
            "Throw-in; last touch: B",
        ),
        (
            FootballEvent::GoalLine(point, Team::A),
            "Goal line; last touch: A",
        ),
    ];

    for (event, expected) in cases {
        assert_eq!(event_text(&football_external(event)), expected);
    }
}

fn player_ref(player_index: usize, team: Team, number: u32) -> JournalPlayerRef {
    JournalPlayerRef {
        player_index,
        team,
        number,
    }
}

#[test]
fn possession_contest_renders_defended_tackle() {
    let event = JournalEvent::PossessionContest {
        previous_owner: Some(player_ref(0, Team::A, 1)),
        candidates: vec![
            player_ref(0, Team::A, 1),
            player_ref(1, Team::B, 2),
            player_ref(2, Team::B, 3),
        ],
        winner: player_ref(0, Team::A, 1),
    };

    assert_eq!(event_text(&event), "Contest: A#1 kept ball vs B#2, B#3");
}

#[test]
fn possession_contest_renders_won_tackle() {
    let event = JournalEvent::PossessionContest {
        previous_owner: Some(player_ref(0, Team::A, 1)),
        candidates: vec![player_ref(0, Team::A, 1), player_ref(1, Team::B, 2)],
        winner: player_ref(1, Team::B, 2),
    };

    assert_eq!(event_text(&event), "Contest: B#2 tackled A#1");
}

#[test]
fn possession_contest_renders_contested_loose_ball() {
    let event = JournalEvent::PossessionContest {
        previous_owner: None,
        candidates: vec![player_ref(0, Team::A, 1), player_ref(1, Team::B, 2)],
        winner: player_ref(1, Team::B, 2),
    };

    assert_eq!(event_text(&event), "Contest: B#2 won loose ball");
}

#[test]
fn non_football_external_renders_kind_and_data() {
    let event = external("weather", json!({ "wind": 3 }));

    assert_eq!(event_text(&event), "External(weather): {\"wind\":3}");
}

#[test]
fn undecodable_football_external_falls_back_to_generic() {
    let event = external("football_event", json!("not an event"));

    assert_eq!(
        event_text(&event),
        "External(football_event): \"not an event\""
    );
}

fn match_stats(team_a: TeamStats, team_b: TeamStats) -> MatchStats {
    MatchStats { team_a, team_b }
}

#[test]
fn stats_block_renders_every_metric() {
    let stats = match_stats(
        TeamStats {
            possession_time: 30.0,
            shots: 3,
            passes: 10,
            accurate_passes: 5,
            tackles: 4,
            successful_tackles: 1,
            dribbles: 8,
            successful_dribbles: 2,
        },
        TeamStats {
            possession_time: 10.0,
            shots: 1,
            passes: 8,
            accurate_passes: 2,
            tackles: 5,
            successful_tackles: 5,
            dribbles: 5,
            successful_dribbles: 3,
        },
    );

    assert_eq!(
        stats_block(&stats),
        vec![
            "Possession: 75% : 25%",
            "Shots: 3 : 1",
            "Passes: 10 : 8",
            "Pass accuracy: 50% : 25%",
            "Tackles: 4 : 5",
            "Tackle success: 25% : 100%",
            "Dribbles: 8 : 5",
            "Dribble success: 25% : 60%",
        ]
    );
}

#[test]
fn stats_block_handles_zero_denominators() {
    let stats = match_stats(TeamStats::default(), TeamStats::default());

    assert_eq!(
        stats_block(&stats),
        vec![
            "Possession: 0% : 0%",
            "Shots: 0 : 0",
            "Passes: 0 : 0",
            "Pass accuracy: 0% : 0%",
            "Tackles: 0 : 0",
            "Tackle success: 0% : 0%",
            "Dribbles: 0 : 0",
            "Dribble success: 0% : 0%",
        ]
    );
}

#[test]
fn stats_block_rounds_percentages_to_the_nearest_whole() {
    let stats = match_stats(
        TeamStats {
            possession_time: 1.0,
            passes: 3,
            accurate_passes: 2,
            tackles: 3,
            successful_tackles: 1,
            dribbles: 3,
            successful_dribbles: 1,
            ..Default::default()
        },
        TeamStats {
            possession_time: 2.0,
            dribbles: 2,
            successful_dribbles: 1,
            ..Default::default()
        },
    );

    assert_eq!(
        stats_block(&stats),
        vec![
            "Possession: 33% : 67%",
            "Shots: 0 : 0",
            "Passes: 3 : 0",
            "Pass accuracy: 67% : 0%",
            "Tackles: 3 : 0",
            "Tackle success: 33% : 0%",
            "Dribbles: 3 : 2",
            "Dribble success: 33% : 50%",
        ]
    );
}
