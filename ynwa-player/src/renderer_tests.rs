use super::*;
use std::f32::consts::{FRAC_PI_2, PI};
use ynwa_core::ball_control::BallControlSector;
use ynwa_core::team::Team;

fn sector(dir_x: f32, dir_z: f32, half_angle: f32, radius: f32) -> BallControlSector {
    BallControlSector {
        apex_x: 10.0,
        apex_z: 20.0,
        dir_x,
        dir_z,
        half_angle,
        radius,
        team: Team::A,
    }
}

fn assert_close(actual: (f32, f32), expected: (f32, f32)) {
    assert!(
        (actual.0 - expected.0).abs() < 1e-4 && (actual.1 - expected.1).abs() < 1e-4,
        "expected {expected:?}, got {actual:?}"
    );
}

#[test]
fn sector_outline_is_closed_and_follows_axis_aligned_direction() {
    let half_angle = 0.5_f32;
    let radius = 10.0_f32;
    let outline = sector_outline(&sector(1.0, 0.0, half_angle, radius), 8);

    assert_eq!(outline.len(), 8 + 3);
    assert_close(outline[0], (10.0, 20.0));
    assert_close(*outline.last().unwrap(), (10.0, 20.0));

    let arc_start = outline[1];
    assert_close(
        arc_start,
        (
            10.0 + radius * (-half_angle).cos(),
            20.0 + radius * (-half_angle).sin(),
        ),
    );

    let arc_end = outline[outline.len() - 2];
    assert_close(
        arc_end,
        (
            10.0 + radius * half_angle.cos(),
            20.0 + radius * half_angle.sin(),
        ),
    );
}

#[test]
fn goal_net_color_is_pale_red_only_for_the_selected_net_while_blinking() {
    assert_eq!(
        goal_net_color(Some(Team::A), Team::A, true),
        GOAL_NET_FLASH_COLOR
    );
    assert_eq!(
        goal_net_color(Some(Team::B), Team::B, true),
        GOAL_NET_FLASH_COLOR
    );
}

#[test]
fn goal_net_color_is_normal_otherwise() {
    assert_eq!(
        goal_net_color(Some(Team::A), Team::A, false),
        GOAL_NET_COLOR
    );
    assert_eq!(goal_net_color(Some(Team::A), Team::B, true), GOAL_NET_COLOR);
    assert_eq!(goal_net_color(None, Team::A, true), GOAL_NET_COLOR);
    assert_eq!(goal_net_color(None, Team::B, true), GOAL_NET_COLOR);
}

#[test]
fn sector_outline_respects_non_axis_direction_and_segment_count() {
    let half_angle = PI / 6.0;
    let radius = 10.0_f32;
    let outline = sector_outline(&sector(0.0, 1.0, half_angle, radius), 4);

    assert_eq!(outline.len(), 4 + 3);

    let mid = outline[outline.len() / 2];
    assert_close(mid, (10.0, 20.0 + radius));

    for (point, angle) in outline[1..outline.len() - 1]
        .iter()
        .zip((0..=4).map(|i| FRAC_PI_2 - half_angle + 2.0 * half_angle * i as f32 / 4.0))
    {
        assert_close(
            *point,
            (10.0 + radius * angle.cos(), 20.0 + radius * angle.sin()),
        );
    }
}
