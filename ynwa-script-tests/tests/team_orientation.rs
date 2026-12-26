/// Integration tests for `Team::A`/`Team::B` symmetry of stdlib actions and helpers.
/// The same physical setup is given to a Team A and a Team B caller; the resulting display-orientation
/// targets must be identical (or the 180-degree reflection where the helper is orientation-aware).
use ynwa_core::game::{Decision, DecisionTarget, GameStage, PlayerDef, TACTICAL_POSITION_BASIC};
use ynwa_core::region::GridCell;
use ynwa_core::system::System;
use ynwa_core::systems::decision::{DecisionSystem, ScriptedDecisionMaker};
use ynwa_core::team::Team;
use ynwa_script_tests::create_test_game_with_all_preambles_and_stage;

fn script_test_player(team: Team, number: u32, script: &str) -> PlayerDef {
    let start_region = GridCell::new(1, 1).unwrap();
    PlayerDef::new(
        team,
        number,
        format!("Player {number}"),
        script.to_string(),
        std::collections::HashMap::from([(TACTICAL_POSITION_BASIC.to_string(), start_region)]),
    )
}

/// Builds a game whose caller is the first player of `team` and returns the caller's decision.
/// Positions and velocities are given in display orientation; `build_context` converts them into
/// the caller's team orientation and `DecisionSystem` converts the decision back.
fn run_caller_decision(
    team: Team,
    caller_script: &str,
    caller: (f32, f32),
    teammate: (f32, f32),
    teammate_velocity: (f32, f32),
    ball: (f32, f32, f32, f32),
) -> Decision {
    run_caller_decision_in_stage(
        team,
        caller_script,
        caller,
        teammate,
        teammate_velocity,
        ball,
        GameStage::Play,
    )
}

fn run_caller_decision_in_stage(
    team: Team,
    caller_script: &str,
    caller: (f32, f32),
    teammate: (f32, f32),
    teammate_velocity: (f32, f32),
    ball: (f32, f32, f32, f32),
    stage: GameStage,
) -> Decision {
    use ynwa_core::field::zones::{Point3D, Velocity3D};

    let players = vec![
        script_test_player(team, 1, caller_script),
        script_test_player(team, 2, ""),
        script_test_player(team.opposite(), 1, ""),
    ];
    let mut game = create_test_game_with_all_preambles_and_stage(players, stage);
    for state in game.state.player_states.iter_mut() {
        state.decision = ynwa_core::game::DecisionState::Idle;
    }

    game.state.player_states[0].position = Point3D::from_meters(caller.0, 0.0, caller.1);
    game.state.player_states[1].position = Point3D::from_meters(teammate.0, 0.0, teammate.1);
    game.state.player_states[1].velocity =
        Velocity3D::from_meters_per_second(teammate_velocity.0, 0.0, teammate_velocity.1);
    game.state.ball_state.position = Point3D::from_meters(ball.0, 0.0, ball.1);
    game.state.ball_state.velocity = Velocity3D::from_meters_per_second(ball.2, 0.0, ball.3);
    game.state.player_states[0].decision = ynwa_core::game::DecisionState::Requested;

    let dm = ScriptedDecisionMaker::new(&game).unwrap();
    let mut ds = DecisionSystem::new().with_decision_maker(Box::new(dm));
    ds.update(&mut game, 1.0);

    game.state().player_states[0]
        .current_decision()
        .cloned()
        .unwrap_or_else(|| {
            panic!(
                "no decision assigned: {:?}",
                game.state().player_states[0].last_error
            )
        })
}

fn point_of(decision: &Decision) -> (f32, f32) {
    use uom::si::length::meter;
    match decision {
        Decision::Run(DecisionTarget::Point(point)) | Decision::Kick { target: point, .. } => {
            (point.x.get::<meter>(), point.z.get::<meter>())
        }
        other => panic!("expected a point target, got {other:?}"),
    }
}

fn assert_same_point(a: (f32, f32), b: (f32, f32)) {
    assert!(
        (a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01,
        "expected identical display targets, got {a:?} and {b:?}"
    );
}

#[test]
fn test_chase_ball_lead_is_symmetric_across_teams() {
    let physical = (
        (20.0, 30.0),           // caller
        (0.0, 0.0),             // teammate (unused by chase_ball)
        (0.0, 0.0),             // teammate velocity
        (40.0, 50.0, 4.0, 6.0), // ball position and velocity
    );
    let script = "function make_decision() return chase_ball() end";

    let decision_a = run_caller_decision(
        Team::A,
        script,
        physical.0,
        physical.1,
        physical.2,
        physical.3,
    );
    let decision_b = run_caller_decision(
        Team::B,
        script,
        physical.0,
        physical.1,
        physical.2,
        physical.3,
    );

    let target_a = point_of(&decision_a);
    let target_b = point_of(&decision_b);
    assert_same_point(target_a, target_b);
    // Ball speed 7.21 m/s: two-step forward-biased refinement caps at the stopping time
    // 7.21/3.5 ≈ 2.06 s → the stopping point 4.12 m / 6.18 m ahead of (40, 50).
    assert!((target_a.0 - 44.121).abs() < 0.01 && (target_a.1 - 56.181).abs() < 0.01);
}

#[test]
fn test_pass_to_lead_is_symmetric_across_teams() {
    let physical = (
        (20.0, 30.0),         // caller
        (40.0, 50.0),         // teammate position
        (4.0, 6.0),           // teammate velocity
        (0.0, 0.0, 0.0, 0.0), // ball
    );
    let script = "function make_decision() return pass_to(teammate(2)) end";

    let decision_a = run_caller_decision(
        Team::A,
        script,
        physical.0,
        physical.1,
        physical.2,
        physical.3,
    );
    let decision_b = run_caller_decision(
        Team::B,
        script,
        physical.0,
        physical.1,
        physical.2,
        physical.3,
    );

    let target_a = point_of(&decision_a);
    let target_b = point_of(&decision_b);
    assert_same_point(target_a, target_b);
    // Forward-biased two-step refinement caps the lead at MAX_PASS_LEAD_TIME = 2.2 s → 8.8 m / 13.2 m ahead of (40, 50).
    assert!((target_a.0 - 48.8).abs() < 0.01 && (target_a.1 - 63.2).abs() < 0.01);
}

#[test]
fn test_directional_position_helpers_symmetric_across_teams() {
    let caller = (20.0, 30.0);
    let ball = (40.0, 50.0, 0.0, 0.0);
    // Team A keeps display coordinates; Team B's target is the 180-degree opposite offset.
    let cases = [
        ("ahead", (40.0, 55.0), (40.0, 45.0)),
        ("behind", (40.0, 45.0), (40.0, 55.0)),
        ("left", (35.0, 50.0), (45.0, 50.0)),
        ("right", (45.0, 50.0), (35.0, 50.0)),
    ];

    for (direction, expected_a, expected_b) in cases {
        let script = format!(
            "function make_decision() return run_to(position_{direction}(ball_position(), 5.0)) end"
        );
        let decision_a =
            run_caller_decision(Team::A, &script, caller, (0.0, 0.0), (0.0, 0.0), ball);
        let decision_b =
            run_caller_decision(Team::B, &script, caller, (0.0, 0.0), (0.0, 0.0), ball);

        let target_a = point_of(&decision_a);
        let target_b = point_of(&decision_b);
        assert!(
            (target_a.0 - expected_a.0).abs() < 0.01 && (target_a.1 - expected_a.1).abs() < 0.01,
            "Team A {direction}: expected {expected_a:?}, got {target_a:?}"
        );
        assert!(
            (target_b.0 - expected_b.0).abs() < 0.01 && (target_b.1 - expected_b.1).abs() < 0.01,
            "Team B {direction}: expected {expected_b:?}, got {target_b:?}"
        );

        let offset_a = (target_a.0 - ball.0, target_a.1 - ball.1);
        let offset_b = (target_b.0 - ball.0, target_b.1 - ball.1);
        assert!(
            (offset_a.0 + offset_b.0).abs() < 0.01 && (offset_a.1 + offset_b.1).abs() < 0.01,
            "{direction}: offsets {offset_a:?} and {offset_b:?} should be opposite"
        );
    }
}

#[test]
fn test_directional_pass_actions_are_symmetric_across_teams() {
    let caller = (20.0, 30.0);
    let teammate = (40.0, 50.0);
    let ball = (0.0, 0.0, 0.0, 0.0);
    let offset = 5.0;
    // Team A keeps display coordinates; Team B's target is the 180-degree opposite offset.
    let cases = [
        ("ahead", (40.0, 50.0 + offset), (40.0, 50.0 - offset)),
        ("behind", (40.0, 50.0 - offset), (40.0, 50.0 + offset)),
        ("left", (40.0 - offset, 50.0), (40.0 + offset, 50.0)),
        ("right", (40.0 + offset, 50.0), (40.0 - offset, 50.0)),
    ];

    for (direction, expected_a, expected_b) in cases {
        let script = format!(
            "function make_decision() return kick_to(position_{direction}(teammate(2), 5.0)) end"
        );
        let decision_a = run_caller_decision(Team::A, &script, caller, teammate, (4.0, 6.0), ball);
        let decision_b = run_caller_decision(Team::B, &script, caller, teammate, (4.0, 6.0), ball);

        let target_a = point_of(&decision_a);
        let target_b = point_of(&decision_b);
        assert!(
            (target_a.0 - expected_a.0).abs() < 0.01 && (target_a.1 - expected_a.1).abs() < 0.01,
            "Team A {direction}: expected {expected_a:?}, got {target_a:?}"
        );
        assert!(
            (target_b.0 - expected_b.0).abs() < 0.01 && (target_b.1 - expected_b.1).abs() < 0.01,
            "Team B {direction}: expected {expected_b:?}, got {target_b:?}"
        );

        let offset_a = (target_a.0 - teammate.0, target_a.1 - teammate.1);
        let offset_b = (target_b.0 - teammate.0, target_b.1 - teammate.1);
        assert!(
            (offset_a.0 + offset_b.0).abs() < 0.01 && (offset_a.1 + offset_b.1).abs() < 0.01,
            "{direction}: offsets {offset_a:?} and {offset_b:?} should be opposite"
        );
    }
}

/// Returns whether `is_in_area(ball_position(), area)` holds for a `team` caller with the ball
/// at the given display position.
fn is_in_area_for_team(team: Team, area: &str, ball: (f32, f32)) -> bool {
    let script = format!(
        r#"
function make_decision()
    if is_in_area(ball_position(), {area}) then
        return {{action = "stop"}}
    end
    return {{action = "kick", target = {{x = 10.0, z = 10.0}}, speed = 17.0}}
end
"#
    );
    let decision = run_caller_decision(
        team,
        &script,
        (10.0, 10.0),
        (0.0, 0.0),
        (0.0, 0.0),
        (ball.0, ball.1, 0.0, 0.0),
    );
    matches!(decision, Decision::Stop)
}

#[test]
fn test_named_zone_membership_is_opposite_for_both_teams() {
    // The football field is 68 m wide and 104.61538 m long.
    let (width, length) = (68.0_f32, 104.615_38_f32);
    // (physical ball position, area expression, Team A sees it inside, Team B sees it inside)
    let cases: &[((f32, f32), &str, bool, bool)] = &[
        ((10.0, 0.5 * length), "left_half()", true, false),
        ((10.0, 0.5 * length), "right_half()", false, true),
        ((width - 10.0, 0.5 * length), "left_half()", false, true),
        ((0.5 * width, 10.0), "own_half()", true, false),
        ((0.5 * width, 10.0), "opponent_half()", false, true),
        ((0.5 * width, length - 10.0), "own_half()", false, true),
        ((0.5 * width, 5.0), "own_penalty_area()", true, false),
        ((0.5 * width, 5.0), "opponent_penalty_area()", false, true),
        (
            (0.5 * width, length - 5.0),
            "own_penalty_area()",
            false,
            true,
        ),
        (
            (0.5 * width, length - 5.0),
            "opponent_penalty_area()",
            true,
            false,
        ),
    ];

    for &(ball, area, expected_a, expected_b) in cases {
        assert_eq!(
            is_in_area_for_team(Team::A, area, ball),
            expected_a,
            "Team A {area} at {ball:?}"
        );
        assert_eq!(
            is_in_area_for_team(Team::B, area, ball),
            expected_b,
            "Team B {area} at {ball:?}"
        );
    }
}

#[test]
fn test_grid_region_membership_is_opposite_for_both_teams() {
    // Football-field cell size: 68 / 26 = 104.61538 / 40 ≈ 2.6154 m.
    let (width, length) = (68.0_f32, 104.615_38_f32);
    let cases: &[((f32, f32), &str, bool, bool)] = &[
        ((1.0, 1.0), "region(\"A1\", \"A1\")", true, false),
        ((1.0, 1.0), "region(\"Z40\", \"Z40\")", false, true),
        (
            (width - 1.0, length - 1.0),
            "region(\"A1\", \"A1\")",
            false,
            true,
        ),
        (
            (width - 1.0, length - 1.0),
            "region(\"Z40\", \"Z40\")",
            true,
            false,
        ),
    ];

    for &(ball, area, expected_a, expected_b) in cases {
        assert_eq!(
            is_in_area_for_team(Team::A, area, ball),
            expected_a,
            "Team A {area} at {ball:?}"
        );
        assert_eq!(
            is_in_area_for_team(Team::B, area, ball),
            expected_b,
            "Team B {area} at {ball:?}"
        );
    }
}

#[test]
fn test_kick_to_region_is_symmetric_across_teams() {
    let script = r#"
function make_decision()
    return kick_to(region("L36", "O39"))
end
"#;
    let (field_width, field_length) = (68.0_f32, 104.615_38_f32);
    let physical = ((10.0, 10.0), (0.0, 0.0), (0.0, 0.0), (0.0, 0.0, 0.0, 0.0));

    let team_a = point_of(&run_caller_decision(
        Team::A,
        script,
        physical.0,
        physical.1,
        physical.2,
        physical.3,
    ));
    let team_b = point_of(&run_caller_decision(
        Team::B,
        script,
        physical.0,
        physical.1,
        physical.2,
        physical.3,
    ));

    assert_point_near(team_a, grid_region_center(12, 36, 15, 39), "Team A");
    assert!(
        (team_a.0 + team_b.0 - field_width).abs() < 0.01
            && (team_a.1 + team_b.1 - field_length).abs() < 0.01,
        "Team B {team_b:?} should be the 180-degree reflection of Team A {team_a:?}"
    );
}

#[test]
fn test_corner_side_is_symmetric_across_teams() {
    // The same physical corner must read as opposite sides because `ball_position()` is in
    // team orientation. The branch taken maps to a distinct, easy-to-identify run target.
    let script = r#"
function make_decision()
    assert(is_corner(), "a corner kick must be in progress")
    if is_corner() and is_in_area(ball_position(), left_half()) then
        return run_to({x = 1.0, y = 0.0, z = 1.0})
    end
    return run_to({x = 2.0, y = 0.0, z = 2.0})
end
"#;
    let field_width = 68.0_f32;
    let field_length = 104.615_38_f32;
    let caller = (10.0, 10.0);
    let teammate = (0.0, 0.0);
    let teammate_velocity = (0.0, 0.0);
    let corner_stage = GameStage::Setup("corner".to_string());

    // (physical ball position, Team A sees the left half)
    let cases = [((0.0, 0.0), true), ((field_width, 0.0), false)];

    for ((ball_x, ball_z), a_sees_left) in cases {
        let ball = (ball_x, ball_z, 0.0, 0.0);
        let target_a = point_of(&run_caller_decision_in_stage(
            Team::A,
            script,
            caller,
            teammate,
            teammate_velocity,
            ball,
            corner_stage.clone(),
        ));
        let target_b = point_of(&run_caller_decision_in_stage(
            Team::B,
            script,
            caller,
            teammate,
            teammate_velocity,
            ball,
            corner_stage.clone(),
        ));

        let (expected_a, expected_b) = if a_sees_left {
            // A: left branch (1, 1) in display orientation; B: right branch (2, 2) flipped.
            ((1.0, 1.0), (field_width - 2.0, field_length - 2.0))
        } else {
            // A: right branch (2, 2); B: left branch (1, 1) flipped.
            ((2.0, 2.0), (field_width - 1.0, field_length - 1.0))
        };

        assert!(
            (target_a.0 - expected_a.0).abs() < 0.01 && (target_a.1 - expected_a.1).abs() < 0.01,
            "ball at ({ball_x}, {ball_z}): Team A expected {expected_a:?}, got {target_a:?}"
        );
        assert!(
            (target_b.0 - expected_b.0).abs() < 0.01 && (target_b.1 - expected_b.1).abs() < 0.01,
            "ball at ({ball_x}, {ball_z}): Team B expected {expected_b:?}, got {target_b:?}"
        );
    }
}

/// Center of a rectangular field zone as stored in display orientation for `team`.
fn zone_center(name: &str, team: Team) -> (f32, f32) {
    use uom::si::length::meter;
    use ynwa_core::field::zones::ZoneGeometry;
    let field = ynwa_football::field_builder::create_football_field();
    let zone = field.get_zone(name, Some(team)).expect("zone must exist");
    let ZoneGeometry::Rectangle(ref rect) = zone.geometry else {
        panic!("zone must be a Rectangle");
    };
    (
        (rect.min.x.get::<meter>() + rect.max.x.get::<meter>()) / 2.0,
        (rect.min.z.get::<meter>() + rect.max.z.get::<meter>()) / 2.0,
    )
}

/// Center of a grid region on the football field in Team A (display) orientation.
fn grid_region_center(from_col: u32, from_row: u32, to_col: u32, to_row: u32) -> (f32, f32) {
    use uom::si::length::meter;
    let field = ynwa_football::field_builder::create_football_field();
    let cell_w = field.width().get::<meter>() / field.grid_columns() as f32;
    let cell_h = field.length().get::<meter>() / field.grid_rows() as f32;
    (
        ((from_col - 1 + to_col) as f32) * cell_w / 2.0,
        ((from_row - 1 + to_row) as f32) * cell_h / 2.0,
    )
}

fn assert_point_near(actual: (f32, f32), expected: (f32, f32), label: &str) {
    assert!(
        (actual.0 - expected.0).abs() < 0.01 && (actual.1 - expected.1).abs() < 0.01,
        "{label}: expected {expected:?}, got {actual:?}"
    );
}

#[test]
fn test_run_to_area_is_symmetric_across_teams() {
    let script = "function make_decision() return run_to(left_half()) end";
    let (field_width, field_length) = (68.0_f32, 104.615_38_f32);
    let physical = ((10.0, 10.0), (0.0, 0.0), (0.0, 0.0), (0.0, 0.0, 0.0, 0.0));

    let team_a = point_of(&run_caller_decision(
        Team::A,
        script,
        physical.0,
        physical.1,
        physical.2,
        physical.3,
    ));
    let team_b = point_of(&run_caller_decision(
        Team::B,
        script,
        physical.0,
        physical.1,
        physical.2,
        physical.3,
    ));

    // `left_half()` center in team orientation is (W/4, L/2).
    assert_point_near(team_a, (field_width / 4.0, field_length / 2.0), "Team A");
    assert!(
        (team_a.0 + team_b.0 - field_width).abs() < 0.01
            && (team_a.1 + team_b.1 - field_length).abs() < 0.01,
        "Team B {team_b:?} should be the 180-degree reflection of Team A {team_a:?}"
    );
}

#[test]
fn test_kick_to_area_is_symmetric_across_teams() {
    let script = "function make_decision() return kick_to(opponent_penalty_area()) end";
    let (field_width, field_length) = (68.0_f32, 104.615_38_f32);
    let physical = ((10.0, 10.0), (0.0, 0.0), (0.0, 0.0), (0.0, 0.0, 0.0, 0.0));

    let team_a = point_of(&run_caller_decision(
        Team::A,
        script,
        physical.0,
        physical.1,
        physical.2,
        physical.3,
    ));
    let team_b = point_of(&run_caller_decision(
        Team::B,
        script,
        physical.0,
        physical.1,
        physical.2,
        physical.3,
    ));

    // Team A's opponent penalty area is `penalty_area_b` in display orientation.
    assert_point_near(team_a, zone_center("penalty_area", Team::B), "Team A");
    assert!(
        (team_a.0 + team_b.0 - field_width).abs() < 0.01
            && (team_a.1 + team_b.1 - field_length).abs() < 0.01,
        "Team B {team_b:?} should be the 180-degree reflection of Team A {team_a:?}"
    );
}

/// Returns whether `predicate(pos, of)` holds for a caller of `team` in the shared layout.
fn directional_predicate_holds(team: Team, predicate: &str, pos: &str, of: &str) -> bool {
    let script = format!(
        r#"
function make_decision()
    if {predicate}({pos}, {of}) then
        return {{action = "stop"}}
    end
    return {{action = "kick", target = {{x = 10.0, z = 10.0}}, speed = 17.0}}
end
"#
    );
    let decision = run_caller_decision(
        team,
        &script,
        (20.0, 30.0),
        (60.0, 70.0),
        (0.0, 0.0),
        (40.0, 50.0, 0.0, 0.0),
    );
    matches!(decision, Decision::Stop)
}

#[test]
fn test_directional_predicates_are_opposite_for_both_teams() {
    let cases = [
        ("is_ahead", "ball_position()", "my_position()", true, false),
        ("is_behind", "ball_position()", "my_position()", false, true),
        ("is_left", "ball_position()", "my_position()", false, true),
        ("is_right", "ball_position()", "my_position()", true, false),
        ("is_ahead", "teammate(2)", "my_position()", true, false),
        ("is_behind", "teammate(2)", "my_position()", false, true),
        ("is_left", "teammate(2)", "my_position()", false, true),
        ("is_right", "teammate(2)", "my_position()", true, false),
    ];

    for (predicate, pos, of, expected_a, expected_b) in cases {
        assert_eq!(
            directional_predicate_holds(Team::A, predicate, pos, of),
            expected_a,
            "Team A {predicate}({pos}, {of})"
        );
        assert_eq!(
            directional_predicate_holds(Team::B, predicate, pos, of),
            expected_b,
            "Team B {predicate}({pos}, {of})"
        );
    }
}
