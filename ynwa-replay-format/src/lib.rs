//! Engine-independent presentation format for match playback.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatchReplay {
    pub header: ReplayHeader,
    pub frames: Vec<ReplayFrame>,
    pub events: Vec<ReplayEvent>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReplayHeader {
    pub width_cm: u32,
    pub length_cm: u32,
    pub sample_rate_hz: u16,
    pub duration_ms: u32,
    pub teams: Vec<ReplayTeam>,
    pub players: Vec<ReplayPlayer>,
    pub zones: Vec<ReplayZone>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReplayTeam {
    pub team_id: String,
    pub display_name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReplayPlayer {
    pub team_index: u8,
    pub number: u32,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReplayZone {
    pub name: String,
    pub team_index: Option<u8>,
    pub geometry: ReplayZoneGeometry,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ReplayZoneGeometry {
    Rectangle {
        min_x_cm: i16,
        min_z_cm: i16,
        max_x_cm: i16,
        max_z_cm: i16,
    },
    Circle {
        center_x_cm: i16,
        center_z_cm: i16,
        radius_cm: u16,
    },
    Arc {
        center_x_cm: i16,
        center_z_cm: i16,
        radius_cm: u16,
        start_angle_rad: f32,
        end_angle_rad: f32,
    },
    Point {
        x_cm: i16,
        z_cm: i16,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReplayPlayerPos {
    pub x_cm: i16,
    pub z_cm: i16,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReplayBallPos {
    pub x_cm: i16,
    pub y_cm: i16,
    pub z_cm: i16,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReplayFrame {
    pub timestamp_ms: u32,
    pub players: Vec<ReplayPlayerPos>,
    pub ball: ReplayBallPos,
    pub ball_owner: Option<u16>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReplayStage {
    Setup,
    Play,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetCueKind {
    Move,
    Launch,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ReplayEvent {
    StatsSnapshot {
        timestamp_ms: u32,
        team_stats: Vec<BTreeMap<String, f64>>,
    },
    StageChange {
        timestamp_ms: u32,
        stage: ReplayStage,
    },
    TargetCue {
        timestamp_ms: u32,
        player_index: u16,
        cue_kind: TargetCueKind,
        target_x_cm: i16,
        target_z_cm: i16,
    },
    PossessionContest {
        timestamp_ms: u32,
        winner: u16,
    },
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
