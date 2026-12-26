//! Single-pass projection of a running simulation into the presentation replay format.

use std::collections::BTreeMap;
use uom::si::angle::radian;
use uom::si::length::meter;
use ynwa_core::field::zones::ZoneGeometry as CoreZoneGeometry;
use ynwa_core::game::{Decision, DecisionTarget, Game, GameStage};
use ynwa_core::journal::{JournalEntry, JournalEvent};
use ynwa_core::team::Team;
use ynwa_replay_format::{
    MatchReplay, ReplayBallPos, ReplayEvent, ReplayFrame, ReplayHeader, ReplayPlayer,
    ReplayPlayerPos, ReplayStage, ReplayTeam, ReplayZone, ReplayZoneGeometry, TargetCueKind,
};

pub const DEFAULT_SAMPLE_RATE_HZ: u16 = 20;
const SAMPLE_EPSILON: f32 = 1e-5;

pub struct ReplaySampler {
    header: ReplayHeader,
    frames: Vec<ReplayFrame>,
    events: Vec<ReplayEvent>,
    next_sample_index: u32,
    last_captured_step: u64,
    last_team_stats: Vec<BTreeMap<String, f64>>,
    last_stage: ReplayStage,
}

impl ReplaySampler {
    pub fn new(game: &Game, sample_rate_hz: u16) -> Self {
        assert!(
            sample_rate_hz > 0,
            "sample_rate_hz must be positive, got {sample_rate_hz}"
        );
        let header = build_header(game, sample_rate_hz);
        let team_stats = snapshot_team_stats(game);
        let initial_frame = capture_frame(game, 0);
        let initial_stats = ReplayEvent::StatsSnapshot {
            timestamp_ms: 0,
            team_stats: team_stats.clone(),
        };
        let stage = project_stage(&game.state().stage);
        let initial_stage = ReplayEvent::StageChange {
            timestamp_ms: 0,
            stage,
        };

        Self {
            header,
            frames: vec![initial_frame],
            events: vec![initial_stats, initial_stage],
            next_sample_index: 1,
            last_captured_step: game.state().step_count,
            last_team_stats: team_stats,
            last_stage: stage,
        }
    }

    pub fn sample(&mut self, game: &Game) {
        let timestamp_ms = elapsed_ms(game);
        let step_count = game.state().step_count;
        let current_stats = snapshot_team_stats(game);
        let stats_changed = current_stats != self.last_team_stats;
        if stats_changed {
            self.events.push(ReplayEvent::StatsSnapshot {
                timestamp_ms,
                team_stats: current_stats.clone(),
            });
            self.last_team_stats = current_stats;
        }

        let stage = project_stage(&game.state().stage);
        if stage != self.last_stage {
            self.events.push(ReplayEvent::StageChange {
                timestamp_ms,
                stage,
            });
            self.last_stage = stage;
        }

        if stats_changed && step_count != self.last_captured_step {
            self.frames.push(capture_frame(game, timestamp_ms));
            self.last_captured_step = step_count;
        }

        let rate = self.header.sample_rate_hz as f32;
        let elapsed_time = game.state().elapsed_time;
        if elapsed_time + SAMPLE_EPSILON >= self.next_sample_index as f32 / rate {
            if step_count != self.last_captured_step {
                self.frames.push(capture_frame(game, timestamp_ms));
                self.last_captured_step = step_count;
            }
            self.next_sample_index += 1;
            while self.next_sample_index as f32 / rate <= elapsed_time + SAMPLE_EPSILON {
                self.next_sample_index += 1;
            }
        }
    }

    pub fn record_journal_entries(&mut self, game: &Game, entries: &[JournalEntry]) {
        for entry in entries {
            if let Some(event) = project_journal_entry(game, entry) {
                self.events.push(event);
            }
        }
    }

    pub fn finish(mut self, game: &Game) -> MatchReplay {
        let timestamp_ms = elapsed_ms(game);
        let current_stats = snapshot_team_stats(game);
        if current_stats != self.last_team_stats {
            self.events.push(ReplayEvent::StatsSnapshot {
                timestamp_ms,
                team_stats: current_stats,
            });
        }
        let stage = project_stage(&game.state().stage);
        if stage != self.last_stage {
            self.events.push(ReplayEvent::StageChange {
                timestamp_ms,
                stage,
            });
        }
        if game.state().step_count != self.last_captured_step {
            self.frames.push(capture_frame(game, timestamp_ms));
        }
        self.header.duration_ms = timestamp_ms;

        MatchReplay {
            header: self.header,
            frames: self.frames,
            events: self.events,
        }
    }
}

fn build_header(game: &Game, sample_rate_hz: u16) -> ReplayHeader {
    let config = game.config();
    let field = &config.field;
    let teams = vec![
        ReplayTeam {
            team_id: config.team_a_id.clone(),
            display_name: config.team_a_display_name.clone(),
        },
        ReplayTeam {
            team_id: config.team_b_id.clone(),
            display_name: config.team_b_display_name.clone(),
        },
    ];
    let players = config
        .players
        .iter()
        .map(|player| ReplayPlayer {
            team_index: team_index(player.team),
            number: player.number,
            name: player.name.clone(),
        })
        .collect();

    let mut zones: Vec<ReplayZone> = field
        .zones()
        .values()
        .map(|zone| ReplayZone {
            name: zone.name.clone(),
            team_index: zone.team.map(team_index),
            geometry: project_zone_geometry(&zone.geometry),
        })
        .collect();
    zones.sort_by(|a, b| (a.name.as_str(), a.team_index).cmp(&(b.name.as_str(), b.team_index)));

    ReplayHeader {
        width_cm: quantize_dimension_cm(field.width().get::<meter>()),
        length_cm: quantize_dimension_cm(field.length().get::<meter>()),
        sample_rate_hz,
        duration_ms: 0,
        teams,
        players,
        zones,
    }
}

fn project_zone_geometry(geometry: &CoreZoneGeometry) -> ReplayZoneGeometry {
    match geometry {
        CoreZoneGeometry::Rectangle(rectangle) => ReplayZoneGeometry::Rectangle {
            min_x_cm: quantize_cm(rectangle.min.x.get::<meter>()),
            min_z_cm: quantize_cm(rectangle.min.z.get::<meter>()),
            max_x_cm: quantize_cm(rectangle.max.x.get::<meter>()),
            max_z_cm: quantize_cm(rectangle.max.z.get::<meter>()),
        },
        CoreZoneGeometry::Circle(circle) => ReplayZoneGeometry::Circle {
            center_x_cm: quantize_cm(circle.center.x.get::<meter>()),
            center_z_cm: quantize_cm(circle.center.z.get::<meter>()),
            radius_cm: quantize_radius_cm(circle.radius.get::<meter>()),
        },
        CoreZoneGeometry::Arc(arc) => ReplayZoneGeometry::Arc {
            center_x_cm: quantize_cm(arc.center.x.get::<meter>()),
            center_z_cm: quantize_cm(arc.center.z.get::<meter>()),
            radius_cm: quantize_radius_cm(arc.radius.get::<meter>()),
            start_angle_rad: arc.start_angle.get::<radian>(),
            end_angle_rad: arc.end_angle.get::<radian>(),
        },
        CoreZoneGeometry::Point(point) => ReplayZoneGeometry::Point {
            x_cm: quantize_cm(point.position.x.get::<meter>()),
            z_cm: quantize_cm(point.position.z.get::<meter>()),
        },
    }
}

fn capture_frame(game: &Game, timestamp_ms: u32) -> ReplayFrame {
    let state = game.state();
    let players = state
        .player_states
        .iter()
        .map(|player| ReplayPlayerPos {
            x_cm: quantize_cm(player.position.x.get::<meter>()),
            z_cm: quantize_cm(player.position.z.get::<meter>()),
        })
        .collect();
    let ball = ReplayBallPos {
        x_cm: quantize_cm(state.ball_state.position.x.get::<meter>()),
        y_cm: quantize_cm(state.ball_state.position.y.get::<meter>()),
        z_cm: quantize_cm(state.ball_state.position.z.get::<meter>()),
    };
    let ball_owner = state
        .ball_state
        .possessed_by
        .map(|index| u16::try_from(index).expect("possessed player index does not fit in u16"));

    ReplayFrame {
        timestamp_ms,
        players,
        ball,
        ball_owner,
    }
}

fn snapshot_team_stats(game: &Game) -> Vec<BTreeMap<String, f64>> {
    [Team::A, Team::B]
        .into_iter()
        .map(|team| {
            game.state()
                .team_stats
                .get(&team)
                .map(|stats| {
                    stats
                        .iter()
                        .map(|(key, value)| (key.to_string(), value))
                        .collect()
                })
                .unwrap_or_default()
        })
        .collect()
}

fn project_stage(stage: &GameStage) -> ReplayStage {
    match stage {
        GameStage::Setup(_) => ReplayStage::Setup,
        GameStage::Restart(_) | GameStage::Play => ReplayStage::Play,
    }
}

fn elapsed_ms(game: &Game) -> u32 {
    (game.state().elapsed_time * 1000.0).round() as u32
}

fn team_index(team: Team) -> u8 {
    match team {
        Team::A => 0,
        Team::B => 1,
    }
}

fn quantize_cm(meters: f32) -> i16 {
    assert!(meters.is_finite(), "coordinate must be finite");
    (meters * 100.0)
        .round()
        .clamp(i16::MIN as f32, i16::MAX as f32) as i16
}

fn quantize_radius_cm(meters: f32) -> u16 {
    assert!(meters.is_finite(), "radius must be finite");
    (meters * 100.0).round().clamp(0.0, u16::MAX as f32) as u16
}

fn quantize_dimension_cm(meters: f32) -> u32 {
    assert!(meters.is_finite(), "field dimension must be finite");
    (meters * 100.0).round().max(0.0) as u32
}

fn project_journal_entry(game: &Game, entry: &JournalEntry) -> Option<ReplayEvent> {
    match &entry.event {
        JournalEvent::DecisionAssigned {
            player_index,
            team,
            decision,
            ..
        } => project_decision(game, entry.timestamp, *player_index, *team, decision),
        JournalEvent::PossessionContest { winner, .. } => Some(ReplayEvent::PossessionContest {
            timestamp_ms: timestamp_ms(entry.timestamp),
            winner: player_index_u16(winner.player_index),
        }),
        _ => None,
    }
}

fn project_decision(
    game: &Game,
    timestamp: f32,
    player_index: usize,
    team: Team,
    decision: &Decision,
) -> Option<ReplayEvent> {
    if matches!(game.state().stage, GameStage::Setup(_)) {
        return None;
    }
    let (cue_kind, target_x_cm, target_z_cm) = match decision {
        Decision::Stop => return None,
        Decision::Run(target) => {
            let point = resolve_target(game, target);
            (
                TargetCueKind::Move,
                quantize_cm(point.x.get::<meter>()),
                quantize_cm(point.z.get::<meter>()),
            )
        }
        Decision::Kick { target, .. } => (
            TargetCueKind::Launch,
            quantize_cm(target.x.get::<meter>()),
            quantize_cm(target.z.get::<meter>()),
        ),
        Decision::Shoot => {
            let (center_x_cm, center_z_cm) = shoot_goal_center(game, team.opposite())?;
            (TargetCueKind::Launch, center_x_cm, center_z_cm)
        }
    };
    Some(ReplayEvent::TargetCue {
        timestamp_ms: timestamp_ms(timestamp),
        player_index: player_index_u16(player_index),
        cue_kind,
        target_x_cm,
        target_z_cm,
    })
}

fn resolve_target(game: &Game, target: &DecisionTarget) -> ynwa_core::Point3D {
    match target {
        DecisionTarget::Point(point) => *point,
        DecisionTarget::Region(region) => region.center(
            game.config().field.grid_dimensions(),
            game.config().field.width().get::<meter>(),
        ),
    }
}

fn shoot_goal_center(game: &Game, opponent: Team) -> Option<(i16, i16)> {
    let zone = game.config().field.get_zone("goal", Some(opponent))?;
    let CoreZoneGeometry::Rectangle(rectangle) = &zone.geometry else {
        return None;
    };
    Some((
        quantize_cm((rectangle.min.x.get::<meter>() + rectangle.max.x.get::<meter>()) / 2.0),
        quantize_cm((rectangle.min.z.get::<meter>() + rectangle.max.z.get::<meter>()) / 2.0),
    ))
}

fn player_index_u16(player_index: usize) -> u16 {
    u16::try_from(player_index).expect("player index does not fit in u16")
}

fn timestamp_ms(timestamp: f32) -> u32 {
    (timestamp * 1000.0).round() as u32
}
