use crate::{
    MatchReplay, ReplayBallPos, ReplayEvent, ReplayFrame, ReplayHeader, ReplayPlayer,
    ReplayPlayerPos, ReplayStage, ReplayTeam, ReplayZone, ReplayZoneGeometry, TargetCueKind,
};
use std::collections::BTreeMap;

fn sample_replay() -> MatchReplay {
    let mut team_a_stats = BTreeMap::new();
    team_a_stats.insert("score".to_string(), 1.0);
    team_a_stats.insert("possession".to_string(), 55.5);

    MatchReplay {
        header: ReplayHeader {
            width_cm: 6000,
            length_cm: 10000,
            sample_rate_hz: 20,
            duration_ms: 1234,
            teams: vec![
                ReplayTeam {
                    team_id: "team_a".to_string(),
                    display_name: "Team A".to_string(),
                },
                ReplayTeam {
                    team_id: "team_b".to_string(),
                    display_name: "Team B".to_string(),
                },
            ],
            players: vec![
                ReplayPlayer {
                    team_index: 0,
                    number: 9,
                    name: "Striker".to_string(),
                },
                ReplayPlayer {
                    team_index: 1,
                    number: 1,
                    name: "Keeper".to_string(),
                },
            ],
            zones: vec![
                ReplayZone {
                    name: "arc_zone".to_string(),
                    team_index: Some(0),
                    geometry: ReplayZoneGeometry::Arc {
                        center_x_cm: 1000,
                        center_z_cm: 2000,
                        radius_cm: 915,
                        start_angle_rad: 0.0,
                        end_angle_rad: 1.5,
                    },
                },
                ReplayZone {
                    name: "circle_zone".to_string(),
                    team_index: None,
                    geometry: ReplayZoneGeometry::Circle {
                        center_x_cm: 3000,
                        center_z_cm: 5000,
                        radius_cm: 915,
                    },
                },
                ReplayZone {
                    name: "point_zone".to_string(),
                    team_index: Some(1),
                    geometry: ReplayZoneGeometry::Point {
                        x_cm: -500,
                        z_cm: 10000,
                    },
                },
                ReplayZone {
                    name: "rect_zone".to_string(),
                    team_index: None,
                    geometry: ReplayZoneGeometry::Rectangle {
                        min_x_cm: -500,
                        min_z_cm: -244,
                        max_x_cm: 6500,
                        max_z_cm: 10244,
                    },
                },
            ],
        },
        frames: vec![
            ReplayFrame {
                timestamp_ms: 0,
                players: vec![
                    ReplayPlayerPos {
                        x_cm: -500,
                        z_cm: 5000,
                    },
                    ReplayPlayerPos {
                        x_cm: 12345,
                        z_cm: 32767,
                    },
                ],
                ball: ReplayBallPos {
                    x_cm: -500,
                    y_cm: 325,
                    z_cm: 5000,
                },
                ball_owner: None,
            },
            ReplayFrame {
                timestamp_ms: 50,
                players: vec![
                    ReplayPlayerPos {
                        x_cm: 6000,
                        z_cm: -244,
                    },
                    ReplayPlayerPos {
                        x_cm: -32768,
                        z_cm: 10000,
                    },
                ],
                ball: ReplayBallPos {
                    x_cm: 6000,
                    y_cm: 0,
                    z_cm: -244,
                },
                ball_owner: Some(1),
            },
        ],
        events: vec![
            ReplayEvent::StatsSnapshot {
                timestamp_ms: 0,
                team_stats: vec![BTreeMap::new(), BTreeMap::new()],
            },
            ReplayEvent::StageChange {
                timestamp_ms: 0,
                stage: ReplayStage::Setup,
            },
            ReplayEvent::StatsSnapshot {
                timestamp_ms: 50,
                team_stats: vec![team_a_stats, BTreeMap::new()],
            },
            ReplayEvent::StageChange {
                timestamp_ms: 50,
                stage: ReplayStage::Play,
            },
        ],
    }
}

#[test]
fn match_replay_round_trips_through_json() {
    let replay = sample_replay();

    let encoded = serde_json::to_string(&replay).unwrap();
    let decoded: MatchReplay = serde_json::from_str(&encoded).unwrap();

    assert_eq!(decoded, replay);
}

#[test]
fn zone_geometries_use_kind_tag() {
    let replay = sample_replay();

    let json = serde_json::to_value(&replay.header.zones).unwrap();

    let kinds: Vec<&str> = json
        .as_array()
        .unwrap()
        .iter()
        .map(|zone| zone["geometry"]["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, vec!["arc", "circle", "point", "rectangle"]);
    assert_eq!(json[0]["geometry"]["center_x_cm"], 1000);
    assert_eq!(json[0]["team_index"], 0);
    assert_eq!(json[1]["team_index"], serde_json::Value::Null);
}

#[test]
fn replay_events_use_kind_tag() {
    let replay = sample_replay();

    let json = serde_json::to_value(&replay.events).unwrap();

    assert_eq!(json[0]["kind"], "stats_snapshot");
    assert_eq!(json[0]["timestamp_ms"], 0);
    assert_eq!(json[2]["team_stats"][0]["score"], 1.0);
    assert_eq!(json[1]["kind"], "stage_change");
    assert_eq!(json[3]["kind"], "stage_change");
}

#[test]
fn stage_change_uses_wire_tags_for_every_stage() {
    let cases = [(ReplayStage::Setup, "setup"), (ReplayStage::Play, "play")];

    for (stage, wire_tag) in cases {
        let event = ReplayEvent::StageChange {
            timestamp_ms: 250,
            stage,
        };

        let json = serde_json::to_value(&event).unwrap();
        assert_eq!(json["kind"], "stage_change");
        assert_eq!(json["timestamp_ms"], 250);
        assert_eq!(json["stage"], wire_tag);

        let decoded: ReplayEvent = serde_json::from_value(json).unwrap();
        assert_eq!(decoded, event);
    }
}

#[test]
fn frame_preserves_axes_and_possession() {
    let replay = sample_replay();
    let decoded: MatchReplay =
        serde_json::from_str(&serde_json::to_string(&replay).unwrap()).unwrap();

    let frame = &decoded.frames[1];
    assert_eq!(frame.players[0].x_cm, 6000);
    assert_eq!(frame.players[0].z_cm, -244);
    assert_eq!(frame.ball.x_cm, 6000);
    assert_eq!(frame.ball.y_cm, 0);
    assert_eq!(frame.ball.z_cm, -244);
    assert_eq!(frame.ball_owner, Some(1));
    assert_eq!(decoded.frames[0].ball_owner, None);
}

#[test]
fn target_cue_events_round_trip_and_use_wire_tags() {
    let cases = [
        (TargetCueKind::Move, "move", -500i16, -244i16),
        (TargetCueKind::Launch, "launch", 6000i16, 10244i16),
    ];

    for (cue_kind, wire_tag, target_x_cm, target_z_cm) in cases {
        let event = ReplayEvent::TargetCue {
            timestamp_ms: 250,
            player_index: 7,
            cue_kind,
            target_x_cm,
            target_z_cm,
        };

        let json = serde_json::to_value(&event).unwrap();
        assert_eq!(json["kind"], "target_cue");
        assert_eq!(json["timestamp_ms"], 250);
        assert_eq!(json["player_index"], 7);
        assert_eq!(json["cue_kind"], wire_tag);
        assert_eq!(json["target_x_cm"], target_x_cm);
        assert_eq!(json["target_z_cm"], target_z_cm);

        let decoded: ReplayEvent = serde_json::from_value(json).unwrap();
        assert_eq!(decoded, event);
    }
}

#[test]
fn possession_contest_events_round_trip_with_winner_only() {
    let event = ReplayEvent::PossessionContest {
        timestamp_ms: 750,
        winner: 5,
    };

    let json = serde_json::to_value(&event).unwrap();
    assert_eq!(json["kind"], "possession_contest");
    assert_eq!(json["timestamp_ms"], 750);
    assert_eq!(json["winner"], 5);
    assert!(json.get("losers").is_none());

    let decoded: ReplayEvent = serde_json::from_value(json).unwrap();
    assert_eq!(decoded, event);
}
