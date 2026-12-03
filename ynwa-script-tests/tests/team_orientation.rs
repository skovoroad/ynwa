/// Integration tests for team orientation coordinate conversion.
/// Tests that Team B decisions are correctly converted from Team B's perspective
/// (right-to-left) to display orientation (Team A's left-to-right perspective).
use ynwa_core::game::{
    BallDef, Decision, DecisionTarget, Game, GameBuilder, GameConfig, GameStage, PlayerDef,
    RefereeDef, REGION_START_POSITION,
};
use ynwa_core::region::GridCell;
use ynwa_core::system::System;
use ynwa_core::systems::decision::{DecisionSystem, ScriptedDecisionMaker};
use ynwa_core::team::Team;
use ynwa_script_tests::{
    create_test_game_with_all_preambles_and_stage, deterministic_rng, request_decisions_for_all,
};

/// Helper function to create a test game with a specific script for a team.
/// Uses a standard football field (68×104.6m, 26×40 grid) without zones — zones are not needed here.
fn create_game_with_team_script(team: Team, script: String) -> Game {
    let field = ynwa_core::field::Field::from_meters(68.0, 104.615_38, 26, 40);
    let grid_dims = field.grid_dimensions();

    // For Team A, start near their goal (left side)
    // For Team B, start near their goal (right side, but in Team B coordinates = left in their view)
    let start_region = if team == Team::A {
        grid_dims
            .create_region(GridCell::new(1, 20).unwrap(), GridCell::new(1, 20).unwrap())
            .unwrap()
    } else {
        // Team B starts at A20 in Team B coordinates (which is their left side)
        grid_dims
            .create_region(GridCell::new(1, 20).unwrap(), GridCell::new(1, 20).unwrap())
            .unwrap()
    };

    let player = PlayerDef::new(
        team,
        1,
        format!("Player {:?}1", team),
        script,
        std::collections::HashMap::from([(REGION_START_POSITION.to_string(), start_region)]),
    )
    .with_reaction_rate(100); // Fast reaction rate

    let config = GameConfig {
        field,
        players: vec![player],
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: ynwa_core::game::ScriptingConfig::empty(),
    };

    GameBuilder::new(config, deterministic_rng())
        .with_stage(ynwa_core::game::GameStage::Play)
        .build()
}

#[test]
fn test_team_a_cell_unchanged() {
    // Team A script returns A1, should remain A1 in display coords
    let script = r#"
        function make_decision()
            return {
                action = "run",
                target_type = "cell",
                target = "A1"
            }
        end
    "#
    .to_string();

    let mut game = create_game_with_team_script(Team::A, script);
    let mut decision_system = DecisionSystem::new()
        .with_decision_maker(Box::new(ScriptedDecisionMaker::new(&game).unwrap()));

    request_decisions_for_all(&mut game);
    decision_system.update(&mut game, 0.0);

    // Check decision
    let decision = game.state().player_states[0].current_decision();
    assert!(decision.is_some(), "Expected a decision");

    match decision.unwrap() {
        Decision::Run(DecisionTarget::GridCell(cell)) => {
            assert_eq!(
                cell,
                &GridCell::new(1, 1).unwrap(),
                "Team A: A1 should remain A1"
            );
        }
        _ => panic!("Expected Run(GridCell)"),
    }
}

#[test]
fn test_team_b_cell_flipped() {
    // Team B script returns A1 (in their coordinates), should become R44 in display coords
    let script = r#"
        function make_decision()
            return {
                action = "run",
                target_type = "cell",
                target = "A1"
            }
        end
    "#
    .to_string();

    let mut game = create_game_with_team_script(Team::B, script);
    let mut decision_system = DecisionSystem::new()
        .with_decision_maker(Box::new(ScriptedDecisionMaker::new(&game).unwrap()));

    request_decisions_for_all(&mut game);
    decision_system.update(&mut game, 0.0);

    // Check decision
    let decision = game.state().player_states[0].current_decision();
    assert!(decision.is_some(), "Expected a decision");

    match decision.unwrap() {
        Decision::Run(DecisionTarget::GridCell(cell)) => {
            // Team B's A1 should flip to Team A's Z40 (column 26, row 40 in 26x40 grid)
            assert_eq!(
                cell,
                &GridCell::new(26, 40).unwrap(),
                "Team B: A1 in Team B coords should become Z40 in display coords"
            );
        }
        _ => panic!("Expected Run(GridCell)"),
    }
}

#[test]
fn test_team_a_region_unchanged() {
    // Team A script returns region A1:B2, should remain A1:B2 in display coords
    let script = r#"
        function make_decision()
            return {
                action = "run",
                target_type = "region",
                target = {
                    from = "A1",
                    to = "B2"
                }
            }
        end
    "#
    .to_string();

    let mut game = create_game_with_team_script(Team::A, script);
    let mut decision_system = DecisionSystem::new()
        .with_decision_maker(Box::new(ScriptedDecisionMaker::new(&game).unwrap()));

    request_decisions_for_all(&mut game);
    decision_system.update(&mut game, 0.0);

    // Check decision
    let decision = game.state().player_states[0].current_decision();
    assert!(decision.is_some(), "Expected a decision");

    match decision.unwrap() {
        Decision::Run(DecisionTarget::Region(region)) => {
            assert_eq!(region.top_left, GridCell::new(1, 1).unwrap());
            assert_eq!(region.bottom_right, GridCell::new(2, 2).unwrap());
        }
        _ => panic!("Expected Run(Region)"),
    }
}

#[test]
fn test_team_b_region_flipped() {
    // Team B script returns region A1:B2 (Team B perspective),
    // should flip to Team A region with flipped coordinates
    let script = r#"
        function make_decision()
            return {
                action = "run",
                target_type = "region",
                target = {
                    from = "A1",
                    to = "B2"
                }
            }
        end
    "#
    .to_string();

    let mut game = create_game_with_team_script(Team::B, script);
    let mut decision_system = DecisionSystem::new()
        .with_decision_maker(Box::new(ScriptedDecisionMaker::new(&game).unwrap()));

    request_decisions_for_all(&mut game);
    decision_system.update(&mut game, 0.0);

    // Check decision
    let decision = game.state().player_states[0].current_decision();
    assert!(decision.is_some(), "Expected a decision");

    match decision.unwrap() {
        Decision::Run(DecisionTarget::Region(region)) => {
            // After flip: team remains A (lua_format always creates Team A regions),
            // but coordinates flip
            // A1 -> Z40, B2 -> Y39 (in 26x40 grid)
            assert_eq!(
                region.top_left,
                GridCell::new(25, 39).unwrap(),
                "Team B: B2 in Team B coords should become Y39 (25,39) in display coords"
            );
            assert_eq!(
                region.bottom_right,
                GridCell::new(26, 40).unwrap(),
                "Team B: A1 in Team B coords should become Z40 (26,40) in display coords"
            );
        }
        _ => panic!("Expected Run(Region)"),
    }
}

#[test]
fn test_team_b_point_flipped() {
    // Team B script returns point (20, 0, 15), should flip using real field dimensions
    let script = r#"
        function make_decision()
            return {
                action = "run",
                target_type = "point",
                target = {
                    x = 20.0,
                    y = 0.0,
                    z = 15.0
                }
            }
        end
    "#
    .to_string();

    let mut game = create_game_with_team_script(Team::B, script);
    let mut decision_system = DecisionSystem::new()
        .with_decision_maker(Box::new(ScriptedDecisionMaker::new(&game).unwrap()));

    request_decisions_for_all(&mut game);
    decision_system.update(&mut game, 0.0);

    // Check decision
    let decision = game.state().player_states[0].current_decision();
    assert!(decision.is_some(), "Expected a decision");

    match decision.unwrap() {
        Decision::Run(DecisionTarget::Point(point)) => {
            use uom::si::length::meter;

            let field_width = 68.0_f32;
            let field_length = 104.615_38_f32;

            // Point (20, 0, 15) for Team B should flip to:
            // x: field_width - 20, y: unchanged, z: field_length - 15
            let expected_x = field_width - 20.0;
            let expected_z = field_length - 15.0;

            let tolerance = 0.01;
            assert!(
                (point.x.get::<meter>() - expected_x).abs() < tolerance,
                "Expected x={}, got {}",
                expected_x,
                point.x.get::<meter>()
            );
            assert!(
                (point.y.get::<meter>() - 0.0).abs() < tolerance,
                "Expected y=0.0, got {}",
                point.y.get::<meter>()
            );
            assert!(
                (point.z.get::<meter>() - expected_z).abs() < tolerance,
                "Expected z={}, got {}",
                expected_z,
                point.z.get::<meter>()
            );
        }
        _ => panic!("Expected Run(Point)"),
    }
}

#[test]
fn test_team_b_stop_unchanged() {
    // Stop decision should remain unchanged for both teams
    let script = r#"
        function make_decision()
            return {
                action = "stop"
            }
        end
    "#
    .to_string();

    let mut game = create_game_with_team_script(Team::B, script);
    let mut decision_system = DecisionSystem::new()
        .with_decision_maker(Box::new(ScriptedDecisionMaker::new(&game).unwrap()));

    request_decisions_for_all(&mut game);
    decision_system.update(&mut game, 0.0);

    // Check decision
    let decision = game.state().player_states[0].current_decision();
    assert!(decision.is_some(), "Expected a decision");
    assert!(matches!(decision.unwrap(), Decision::Stop));
}

fn script_test_player(team: Team, number: u32, script: &str) -> PlayerDef {
    let field = ynwa_football::field_builder::create_football_field();
    let grid_dims = field.grid_dimensions();
    let start_region = grid_dims
        .create_region(GridCell::new(1, 1).unwrap(), GridCell::new(2, 2).unwrap())
        .unwrap();
    PlayerDef::new(
        team,
        number,
        format!("Player {number}"),
        script.to_string(),
        std::collections::HashMap::from([(REGION_START_POSITION.to_string(), start_region)]),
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
    // Ball speed 7.21 m/s: stopping-time cap 0.5·7.21/3.5 ≈ 1.03 s → 4.12 m / 6.18 m ahead of (40, 50).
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
    let script = "function make_decision() return pass_to(2) end";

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
    // Distance 28.28 m at 12 m/s caps the lead at 1.5 s → 6 m / 9 m ahead of (40, 50).
    assert!((target_a.0 - 46.0).abs() < 0.01 && (target_a.1 - 59.0).abs() < 0.01);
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
            "function make_decision() return run_to_position(position_{direction}(ball_position(), 5.0)) end"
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
fn test_corner_side_is_symmetric_across_teams() {
    // The same physical corner must read as opposite sides because `ball_position()` is in
    // team orientation. The branch taken maps to a distinct, easy-to-identify run target.
    let script = r#"
function make_decision()
    assert(is_corner(), "a corner kick must be in progress")
    if is_corner() and is_in_left_half(ball_position()) then
        return run_to_position({x = 1.0, y = 0.0, z = 1.0})
    end
    return run_to_position({x = 2.0, y = 0.0, z = 2.0})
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

#[test]
fn test_kick_to_region_is_symmetric_across_teams() {
    let script = r#"
function make_decision()
    return kick_to_region("L36", "O39")
end
"#;
    let field_width = 68.0_f32;
    let field_length = 104.615_38_f32;
    let team_a = point_of(&run_caller_decision(
        Team::A,
        script,
        (10.0, 10.0),
        (0.0, 0.0),
        (0.0, 0.0),
        (0.0, 0.0, 0.0, 0.0),
    ));
    let team_b = point_of(&run_caller_decision(
        Team::B,
        script,
        (10.0, 10.0),
        (0.0, 0.0),
        (0.0, 0.0),
        (0.0, 0.0, 0.0, 0.0),
    ));

    // L12..O39 center: x = (11 + 15) * cell_w / 2 = W/2, z = (35 + 39) * cell_h / 2.
    let cell_height = field_length / 40.0;
    let expected_a = (field_width / 2.0, 37.0 * cell_height);
    assert!(
        (team_a.0 - expected_a.0).abs() < 0.01 && (team_a.1 - expected_a.1).abs() < 0.01,
        "Team A expected the region center {expected_a:?}, got {team_a:?}"
    );
    assert!(
        (team_a.0 + team_b.0 - field_width).abs() < 0.01
            && (team_a.1 + team_b.1 - field_length).abs() < 0.01,
        "Team B {team_b:?} should be the 180-degree reflection of Team A {team_a:?}"
    );
}
