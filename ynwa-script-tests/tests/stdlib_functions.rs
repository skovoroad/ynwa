// Integration tests: verify stdlib functions

use ynwa_core::game::{Decision, DecisionTarget, GameStage, REGION_START_POSITION};
use ynwa_core::systems::decision::{DecisionSystem, ScriptedDecisionMaker};
use ynwa_core::System;
use ynwa_script_tests::{
    create_test_game_football_field_with_preambles, create_test_game_with_all_preambles,
    create_test_game_with_all_preambles_and_stage, create_test_game_with_full_preambles_and_stage,
    create_test_game_with_preambles, create_test_game_with_preambles_and_stage,
    request_decisions_for_all,
};

// Stub make_decision() that does nothing - required by game engine
const MAKE_DECISION_STUB: &str = r#"
function make_decision()
    return {action = "stop"}
end
"#;

#[test]
fn test_core_preamble_functions() {
    // Test all functions from core preamble
    let test_script = r#"
function test_core_functions()
    -- Test core functions
    local my_pos = my_position()
    if not my_pos or not my_pos.x or not my_pos.z then
        error("my_position() failed")
    end

    local ball_pos = ball_position()
    if not ball_pos or not ball_pos.x or not ball_pos.z then
        error("ball_position() failed")
    end

    local teammates = get_teammates()
    if type(teammates) ~= "table" then
        error("get_teammates() failed")
    end

    local idx = my_index()
    if type(idx) ~= "number" then
        error("my_index() failed")
    end
end

test_core_functions()
"#;

    let script = format!("{}{}", test_script, MAKE_DECISION_STUB);
    let mut game = create_test_game_with_preambles(&script);

    request_decisions_for_all(&mut game);

    let decision_maker =
        ScriptedDecisionMaker::new(&game).expect("Failed to create ScriptedDecisionMaker");

    let mut decision_system = DecisionSystem::new().with_decision_maker(Box::new(decision_maker));

    decision_system.update(&mut game, 1.0);

    let player_state = &game.state().player_states[0];
    assert!(
        player_state.last_error.is_none(),
        "Core functions test failed: {:?}",
        player_state.last_error
    );
}

#[test]
fn test_distance_function() {
    // Test the distance calculation function
    let test_script = r#"
function test_distance()
    local pos1 = {x = 0.0, z = 0.0}
    local pos2 = {x = 3.0, z = 4.0}
    local dist = distance(pos1, pos2)

    -- Distance should be 5.0 (3-4-5 triangle)
    if math.abs(dist - 5.0) > 0.01 then
        error("Distance calculation failed: expected 5.0, got " .. tostring(dist))
    end
end

test_distance()
"#;

    let script = format!("{}{}", test_script, MAKE_DECISION_STUB);
    let mut game = create_test_game_with_preambles(&script);

    request_decisions_for_all(&mut game);

    let decision_maker =
        ScriptedDecisionMaker::new(&game).expect("Failed to create ScriptedDecisionMaker");

    let mut decision_system = DecisionSystem::new().with_decision_maker(Box::new(decision_maker));

    decision_system.update(&mut game, 1.0);

    let player_state = &game.state().player_states[0];
    assert!(
        player_state.last_error.is_none(),
        "Distance test failed: {:?}",
        player_state.last_error
    );
}

#[test]
fn test_kick_to_opponent_goal() {
    // kick_to_opponent_goal() must aim at the center of the opponent goal zone.
    // We derive expected coordinates from the actual field, not from hardcoded constants,
    // so the test stays valid if field dimensions change.
    let script = r#"
        function make_decision()
            return kick_to_opponent_goal()
        end
    "#;
    let mut game = create_test_game_football_field_with_preambles(script);
    request_decisions_for_all(&mut game);

    let decision_maker =
        ScriptedDecisionMaker::new(&game).expect("Failed to create ScriptedDecisionMaker");
    let mut decision_system = DecisionSystem::new().with_decision_maker(Box::new(decision_maker));
    decision_system.update(&mut game, 1.0);

    let player_state = &game.state().player_states[0];
    assert!(
        player_state.last_error.is_none(),
        "kick_to_opponent_goal() error: {:?}",
        player_state.last_error
    );

    let Some(ynwa_core::game::Decision::Kick { target, speed }) = player_state.current_decision()
    else {
        panic!(
            "Expected Kick decision, got: {:?}",
            player_state.current_decision()
        );
    };

    use uom::si::length::meter;
    use ynwa_core::field::zones::ZoneGeometry;
    use ynwa_core::team::Team;

    // Team A player → opponent goal is goal_b
    let goal_zone = game
        .config()
        .field
        .get_zone("goal", Some(Team::B))
        .expect("goal_b must exist on football field");
    let ZoneGeometry::Rectangle(ref rect) = goal_zone.geometry else {
        panic!("goal zone must be a Rectangle");
    };

    let target_x = target.x.get::<meter>();
    let target_z = target.z.get::<meter>();
    let goal_min_x = rect.min.x.get::<meter>();
    let goal_max_x = rect.max.x.get::<meter>();
    let goal_min_z = rect.min.z.get::<meter>();
    let goal_max_z = rect.max.z.get::<meter>();

    let expected_x = (goal_min_x + goal_max_x) / 2.0;
    let expected_z = (goal_min_z + goal_max_z) / 2.0;

    assert!(
        (target_x - expected_x).abs() < 0.1,
        "kick target x={target_x:.4} must equal goal center x={expected_x:.4}"
    );
    assert!(
        (target_z - expected_z).abs() < 0.1,
        "kick target z={target_z:.4} must equal goal center z={expected_z:.4}"
    );
    assert!(
        (*speed - ynwa_core::physics_util::MAX_KICK_SPEED).abs() < 0.01,
        "kick speed {speed} must equal the engine maximum reference speed"
    );
}

// --- Dispatch table tests ---

fn run_dispatch_test(
    player_script: &str,
    stage: ynwa_core::game::GameStage,
) -> ynwa_core::game::PlayerState {
    use ynwa_core::systems::decision::{DecisionSystem, ScriptedDecisionMaker};
    use ynwa_core::System;
    let mut game = create_test_game_with_full_preambles_and_stage(player_script, stage);
    request_decisions_for_all(&mut game);
    let decision_maker = ScriptedDecisionMaker::new(&game).expect("ScriptedDecisionMaker");
    let mut decision_system = DecisionSystem::new().with_decision_maker(Box::new(decision_maker));
    decision_system.update(&mut game, 1.0);
    game.state().player_states[0].clone()
}

#[test]
fn test_dispatch_handler_returns_run_decision() {
    // ball_is_free → the global handler returns run_to_attack_position → Run decision
    let state = run_dispatch_test(
        "function ball_is_free() return run_to_start_position() end",
        GameStage::Play,
    );
    assert!(
        state.last_error.is_none(),
        "dispatch error: {:?}",
        state.last_error
    );
    assert!(
        matches!(state.current_decision(), Some(Decision::Run(_))),
        "Expected Run, got: {:?}",
        state.current_decision()
    );
}

// --- area concept: `region`, named zone getters, `is_in_area` ---

/// Area bounds as `(min_x, max_x, min_z, max_z)`.
type AreaBounds = (f32, f32, f32, f32);

/// Pitch corner and its membership in `left_half`, `right_half`, `own_half`, `opponent_half`.
type CornerMembership = ((f32, f32), bool, bool, bool, bool);

/// Runs `script` for a single caller of `team` on the football field placed at `display`.
fn run_team_caller(
    team: ynwa_core::team::Team,
    script: &str,
    display: (f32, f32),
) -> ynwa_core::game::PlayerState {
    let mut game = create_test_game_with_all_preambles(vec![make_player(team, 1, script)]);
    place_player(&mut game, 0, display.0, display.1);
    run_caller(game)
}

/// Runs `is_in_area(my_position(), area)` for a caller of `team` placed at `display`.
fn assert_area_membership(
    team: ynwa_core::team::Team,
    display: (f32, f32),
    area: &str,
    expected: bool,
) {
    let script = format!(
        r#"
function make_decision()
    if is_in_area(my_position(), {area}) then
        return {{action = "stop"}}
    else
        return {{action = "kick", target = {{x = 0, z = 0}}, speed = 17.0}}
    end
end
"#
    );
    let state = run_team_caller(team, &script, display);
    assert!(
        state.last_error.is_none(),
        "{team:?} is_in_area({area}) at display {display:?}: {:?}",
        state.last_error
    );
    let inside = matches!(state.current_decision(), Some(Decision::Stop));
    assert_eq!(
        inside, expected,
        "{team:?} is_in_area({area}) at display {display:?}"
    );
}

/// Team-orientation bounds `(min_x, max_x, min_z, max_z)` of a rectangular field zone
/// as `viewer` sees it.
fn team_oriented_zone_bounds(
    field: &ynwa_core::field::Field,
    name: &str,
    zone_team: ynwa_core::team::Team,
    viewer: ynwa_core::team::Team,
) -> AreaBounds {
    use uom::si::length::meter;
    use ynwa_core::field::zones::ZoneGeometry;

    let zone = field
        .get_zone(name, Some(zone_team))
        .unwrap_or_else(|| panic!("{name} zone must exist"));
    let ZoneGeometry::Rectangle(ref rect) = zone.geometry else {
        panic!("{name} must be a Rectangle");
    };
    let (min_x, max_x) = (rect.min.x.get::<meter>(), rect.max.x.get::<meter>());
    let (min_z, max_z) = (rect.min.z.get::<meter>(), rect.max.z.get::<meter>());
    if viewer == ynwa_core::team::Team::B {
        (
            field.width().get::<meter>() - max_x,
            field.width().get::<meter>() - min_x,
            field.length().get::<meter>() - max_z,
            field.length().get::<meter>() - min_z,
        )
    } else {
        (min_x, max_x, min_z, max_z)
    }
}

/// Football-field grid cell size `(width, height)` in meters.
fn football_cell_size() -> (f32, f32) {
    use uom::si::length::meter;
    let field = ynwa_football::field_builder::create_football_field();
    (
        field.width().get::<meter>() / field.grid_columns() as f32,
        field.length().get::<meter>() / field.grid_rows() as f32,
    )
}

#[test]
fn test_region_returns_from_and_to() {
    let script = r#"
function make_decision()
    local r = region("M20", "N25")
    assert(r.from == "M20", "region.from")
    assert(r.to == "N25", "region.to")
    assert(r.min_x == nil and r.max_x == nil and r.min_z == nil and r.max_z == nil,
        "a grid region must not carry metric bounds")
    assert(r.x == nil and r.z == nil, "a grid region is not a position")
    return {action = "stop"}
end
"#;
    let state = run_caller(create_test_game_with_preambles(script));
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
}

#[test]
fn test_half_zone_getters_return_metric_bounds() {
    let script = r#"
function make_decision()
    local w, l = GAME_DATA.field.width, GAME_DATA.field.length
    local expected = {
        left_half = {0.0, w / 2, 0.0, l},
        right_half = {w / 2, w, 0.0, l},
        own_half = {0.0, w, 0.0, l / 2},
        opponent_half = {0.0, w, l / 2, l},
    }
    local getters = {
        left_half = left_half,
        right_half = right_half,
        own_half = own_half,
        opponent_half = opponent_half,
    }
    for name, getter in pairs(getters) do
        local zone = getter()
        local want = expected[name]
        assert(zone.min_x == want[1], name .. ".min_x")
        assert(zone.max_x == want[2], name .. ".max_x")
        assert(zone.min_z == want[3], name .. ".min_z")
        assert(zone.max_z == want[4], name .. ".max_z")
        assert(zone.from == nil and zone.x == nil,
            name .. " must be a zone, not a region or position")
    end
    return {action = "stop"}
end
"#;
    let state = run_caller(create_test_game_with_preambles(script));
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
}

#[test]
fn test_penalty_area_getters_match_team_oriented_field_zones() {
    use ynwa_core::team::Team;

    let field = ynwa_football::field_builder::create_football_field();
    let lua_bounds = |b: AreaBounds| {
        format!(
            "{{min_x = {}, max_x = {}, min_z = {}, max_z = {}}}",
            b.0, b.1, b.2, b.3
        )
    };

    for team in [Team::A, Team::B] {
        let own = team_oriented_zone_bounds(&field, "penalty_area", team, team);
        let opponent = team_oriented_zone_bounds(&field, "penalty_area", team.opposite(), team);
        let script = format!(
            r#"
function make_decision()
    local function assert_bounds(label, actual, expected)
        assert(math.abs(actual.min_x - expected.min_x) < 0.001, label .. ".min_x")
        assert(math.abs(actual.max_x - expected.max_x) < 0.001, label .. ".max_x")
        assert(math.abs(actual.min_z - expected.min_z) < 0.001, label .. ".min_z")
        assert(math.abs(actual.max_z - expected.max_z) < 0.001, label .. ".max_z")
        assert(actual.from == nil and actual.x == nil, label .. " must be a zone")
    end
    assert_bounds("own", own_penalty_area(), {own})
    assert_bounds("opponent", opponent_penalty_area(), {opponent})
    return {{action = "stop"}}
end
"#,
            own = lua_bounds(own),
            opponent = lua_bounds(opponent),
        );
        let state = run_team_caller(team, &script, (10.0, 10.0));
        assert!(
            state.last_error.is_none(),
            "{team:?}: {:?}",
            state.last_error
        );
    }
}

#[test]
fn test_is_in_area_grid_region_membership() {
    use ynwa_core::team::Team;

    // Football-field grid: 26 columns × 40 rows. M20:N25 → min (12, 19) cell to max (14, 25) cell.
    // Engine positions are f32 while the region bounds are computed in Lua doubles, so interior
    // grid boundaries that are not exactly representable are probed epsilon away from the edge.
    let (cell_w, cell_h) = football_cell_size();
    let cases: &[((f32, f32), bool)] = &[
        ((12.0 * cell_w + 0.01, 19.0 * cell_h + 0.01), true),
        ((34.0, 57.5), true),
        ((14.0 * cell_w - 0.01, 57.5), true), // interior max_x is exclusive
        ((14.0 * cell_w + 0.01, 57.5), false),
        ((34.0, 25.0 * cell_h - 0.01), true), // interior max_z is exclusive
        ((34.0, 25.0 * cell_h + 0.01), false),
        ((12.0 * cell_w - 0.01, 57.5), false),
        ((34.0, 19.0 * cell_h - 0.01), false),
    ];

    for &(display, expected) in cases {
        assert_area_membership(Team::A, display, "region(\"M20\", \"N25\")", expected);
    }
}

#[test]
fn test_is_in_area_grid_region_is_inclusive_at_outer_pitch_boundary() {
    use uom::si::length::meter;
    use ynwa_core::team::Team;

    let field = ynwa_football::field_builder::create_football_field();
    let (width, length) = (field.width().get::<meter>(), field.length().get::<meter>());
    let cases: &[((f32, f32), bool)] = &[
        ((width, length), true), // Z40: touchline and goal line are inside
        ((width - 0.01, length - 0.01), true),
        ((width - 0.01, 101.0), false),
        ((65.0, length - 0.01), false),
    ];

    for &(display, expected) in cases {
        assert_area_membership(Team::A, display, "region(\"Z40\", \"Z40\")", expected);
    }

    // The first cell starts at the touchline/goal line corner, which is inclusive.
    let (cell_w, cell_h) = football_cell_size();
    assert_area_membership(Team::A, (0.0, 0.0), "region(\"A1\", \"A1\")", true);
    assert_area_membership(
        Team::A,
        (cell_w + 0.01, 0.5 * cell_h),
        "region(\"A1\", \"A1\")",
        false,
    );
    assert_area_membership(
        Team::A,
        (0.5 * cell_w, cell_h + 0.01),
        "region(\"A1\", \"A1\")",
        false,
    );
}

#[test]
fn test_is_in_area_halves_at_midlines_and_outer_edges() {
    use ynwa_core::team::Team;

    let field = ynwa_football::field_builder::create_football_field();
    use uom::si::length::meter;
    let (w, l) = (field.width().get::<meter>(), field.length().get::<meter>());
    let cases: &[(&str, (f32, f32), bool)] = &[
        ("left_half()", (0.0, 0.5 * l), true),
        ("left_half()", (0.5 * w, 0.5 * l), false),
        ("left_half()", (w, 0.5 * l), false),
        ("right_half()", (0.5 * w, 0.5 * l), true),
        ("right_half()", (0.5 * w - 0.001, 0.5 * l), false),
        ("right_half()", (w, 0.5 * l), true),
        ("own_half()", (0.5 * w, 0.0), true),
        ("own_half()", (0.5 * w, 0.5 * l), false),
        ("own_half()", (0.5 * w, l), false),
        ("opponent_half()", (0.5 * w, 0.5 * l), true),
        ("opponent_half()", (0.5 * w, 0.5 * l - 0.001), false),
        ("opponent_half()", (0.5 * w, l), true),
    ];

    for &(area, display, expected) in cases {
        assert_area_membership(Team::A, display, area, expected);
    }
}

#[test]
fn test_is_in_area_halves_cover_pitch_corners() {
    use uom::si::length::meter;
    use ynwa_core::team::Team;

    let field = ynwa_football::field_builder::create_football_field();
    let (w, l) = (field.width().get::<meter>(), field.length().get::<meter>());
    // (corner, left_half, right_half, own_half, opponent_half)
    let cases: &[CornerMembership] = &[
        ((0.0, 0.0), true, false, true, false),
        ((w, l), false, true, false, true),
        ((0.0, l), true, false, false, true),
        ((w, 0.0), false, true, true, false),
    ];

    for &(corner, left, right, own, opponent) in cases {
        assert_area_membership(Team::A, corner, "left_half()", left);
        assert_area_membership(Team::A, corner, "right_half()", right);
        assert_area_membership(Team::A, corner, "own_half()", own);
        assert_area_membership(Team::A, corner, "opponent_half()", opponent);
    }
}

#[test]
fn test_is_in_area_penalty_areas_are_team_oriented() {
    use uom::si::length::meter;
    use ynwa_core::team::Team;

    let field = ynwa_football::field_builder::create_football_field();
    let (width, length) = (field.width().get::<meter>(), field.length().get::<meter>());
    // Converts a point in the caller's team orientation into display orientation.
    let display = |team: Team, point: (f32, f32)| match team {
        Team::A => point,
        Team::B => (width - point.0, length - point.1),
    };
    let center = |b: AreaBounds| ((b.0 + b.1) / 2.0, (b.2 + b.3) / 2.0);

    for team in [Team::A, Team::B] {
        let own = team_oriented_zone_bounds(&field, "penalty_area", team, team);
        let opponent = team_oriented_zone_bounds(&field, "penalty_area", team.opposite(), team);
        let own_center = center(own);
        let opponent_center = center(opponent);

        assert_area_membership(team, display(team, own_center), "own_penalty_area()", true);
        assert_area_membership(
            team,
            display(team, own_center),
            "opponent_penalty_area()",
            false,
        );
        assert_area_membership(
            team,
            display(team, (own.0 + 0.01, own.2 + 0.01)),
            "own_penalty_area()",
            true,
        );
        assert_area_membership(
            team,
            display(team, (own.0 - 0.01, own_center.1)),
            "own_penalty_area()",
            false,
        );
        assert_area_membership(
            team,
            display(team, opponent_center),
            "opponent_penalty_area()",
            true,
        );
        assert_area_membership(
            team,
            display(team, opponent_center),
            "own_penalty_area()",
            false,
        );
        // Interior max edges are exclusive.
        assert_area_membership(
            team,
            display(team, (own.1 + 0.01, own_center.1)),
            "own_penalty_area()",
            false,
        );
        assert_area_membership(
            team,
            display(team, (opponent.1 + 0.01, opponent_center.1)),
            "opponent_penalty_area()",
            false,
        );
        // The far goal line bounds the opponent penalty area inclusively.
        assert_area_membership(
            team,
            display(team, (opponent_center.0, length)),
            "opponent_penalty_area()",
            true,
        );
    }
}

#[test]
fn test_is_in_area_invalid_region_notation_causes_error() {
    let script = r#"
function make_decision()
    is_in_area(my_position(), region("1A", "Z44"))
    return {action = "stop"}
end
"#;
    let state = run_caller(create_test_game_with_preambles(script));
    assert!(state.last_error.is_some());
}

#[test]
fn test_region_notation_in_context() {
    // Regions carry a "display_notation" field.
    // Team A: plain notation, e.g. "J10:K11" or "M3" (single cell).
    // Team B: "display (team)" format, e.g. "R42 (M3)".
    // The test game uses Team A, so display_notation is plain.
    let script = r#"
function make_decision()
    local r = my_regions()["start"]
    if not r then error("no start position") end
    if not r.display_notation then error("display_notation field missing") end
    if type(r.display_notation) ~= "string" then error("display_notation must be a string") end
    return {action = "stop"}
end
"#;
    let mut game = create_test_game_with_preambles(script);
    request_decisions_for_all(&mut game);
    let dm = ScriptedDecisionMaker::new(&game).unwrap();
    let mut ds = DecisionSystem::new().with_decision_maker(Box::new(dm));
    ds.update(&mut game, 1.0);
    assert!(
        game.state().player_states[0].last_error.is_none(),
        "region notation test failed: {:?}",
        game.state().player_states[0].last_error
    );
}

// --- get_own_goal / default_goalkeeper_cover_position ---

#[test]
fn test_get_own_goal_team_a() {
    // Team A own goal is goal_a (small Z). Assert min_z < field_length/2.
    let script = r#"
function make_decision()
    local g = get_own_goal()
    assert(g ~= nil, "get_own_goal() returned nil")
    assert(g.min_z < GAME_DATA.field.length / 2, "team A own goal must be at low Z end")
    return {action = "stop"}
end
"#;
    let mut game = create_test_game_football_field_with_preambles(script);
    request_decisions_for_all(&mut game);
    let dm = ScriptedDecisionMaker::new(&game).unwrap();
    let mut ds = DecisionSystem::new().with_decision_maker(Box::new(dm));
    ds.update(&mut game, 1.0);
    assert!(
        game.state().player_states[0].last_error.is_none(),
        "{:?}",
        game.state().player_states[0].last_error
    );
}

#[test]
fn test_get_own_goal_team_b() {
    // Team B zones are pre-flipped: goal_b in their view also has small Z (near their goal line).
    // Also verify get_own_goal() != get_opponent_goal() — they return different zones.
    let script = r#"
function make_decision()
    local own  = get_own_goal()
    local opp  = get_opponent_goal()
    assert(own ~= nil, "get_own_goal() returned nil")
    assert(opp ~= nil, "get_opponent_goal() returned nil")
    assert(own.min_z < GAME_DATA.field.length / 2,
        "team B own goal must be at low Z in their view, got " .. own.min_z)
    assert(opp.min_z > GAME_DATA.field.length / 2,
        "team B opponent goal must be at high Z in their view, got " .. opp.min_z)
    -- own and opponent goals must be at different Z positions
    assert(math.abs(own.min_z - opp.min_z) > 1.0, "own and opponent goals must differ")
    return {action = "stop"}
end
"#;
    use ynwa_core::region::GridCell;

    let field = ynwa_football::field_builder::create_football_field();
    let grid_dims = field.grid_dimensions();
    let start_region = grid_dims
        .create_region(GridCell::new(1, 1).unwrap(), GridCell::new(2, 2).unwrap())
        .unwrap();
    let player = ynwa_core::game::PlayerDef::new(
        ynwa_core::team::Team::B,
        1,
        "GK B".to_string(),
        script.to_string(),
        std::collections::HashMap::from([(REGION_START_POSITION.to_string(), start_region)]),
    );
    let mut game = create_test_game_with_all_preambles(vec![player]);
    game.state.player_states[0].decision = ynwa_core::game::DecisionState::Requested;
    let dm = ScriptedDecisionMaker::new(&game).unwrap();
    let mut ds = DecisionSystem::new().with_decision_maker(Box::new(dm));
    ds.update(&mut game, 1.0);
    assert!(
        game.state().player_states[0].last_error.is_none(),
        "{:?}",
        game.state().player_states[0].last_error
    );
}

#[test]
fn test_goalkeeper_cover_position_clamps_to_goal() {
    // default_goalkeeper_cover_position: target X is clamped to own goal width, Z is defence position Z.
    // Ball at X=0 (far left) → target X == goal.min_x; ball at X=field.width (far right) → goal.max_x.
    let script = r#"
function make_decision()
    local goal = get_own_goal()
    local defence = my_regions()["defence"]
    local defence_z = (defence.min_z + defence.max_z) / 2

    -- Ball at extreme left: target X must clamp to goal.min_x
    context.ball.position.x = -999
    local d = default_goalkeeper_cover_position()
    assert(d.action == "run", "expected run")
    assert(math.abs(d.target.x - goal.min_x) < 0.01,
        "left clamp: expected " .. goal.min_x .. " got " .. d.target.x)
    assert(math.abs(d.target.z - defence_z) < 0.01,
        "Z must equal defence Z")

    -- Ball at extreme right: target X must clamp to goal.max_x
    context.ball.position.x = 999
    d = default_goalkeeper_cover_position()
    assert(math.abs(d.target.x - goal.max_x) < 0.01,
        "right clamp: expected " .. goal.max_x .. " got " .. d.target.x)

    -- Ball at goal center: target X equals ball X
    local center_x = (goal.min_x + goal.max_x) / 2
    context.ball.position.x = center_x
    d = default_goalkeeper_cover_position()
    assert(math.abs(d.target.x - center_x) < 0.01,
        "center: expected " .. center_x .. " got " .. d.target.x)

    return {action = "stop"}
end
"#;
    use ynwa_core::field::zones::Point3D;
    use ynwa_core::region::GridCell;

    let field = ynwa_football::field_builder::create_football_field();
    let grid_dims = field.grid_dimensions();
    let start_region = grid_dims
        .create_region(GridCell::new(1, 1).unwrap(), GridCell::new(2, 2).unwrap())
        .unwrap();
    // defence position: row 1 (goal line area)
    let defence_region = grid_dims
        .create_region(GridCell::new(13, 1).unwrap(), GridCell::new(14, 2).unwrap())
        .unwrap();

    let player = ynwa_core::game::PlayerDef::new(
        ynwa_core::team::Team::A,
        1,
        "GK".to_string(),
        script.to_string(),
        {
            let mut r = std::collections::HashMap::new();
            r.insert(REGION_START_POSITION.to_string(), start_region);
            r.insert("defence".to_string(), defence_region);
            r
        },
    );

    let mut game = create_test_game_with_all_preambles(vec![player]);
    game.state.player_states[0].position = Point3D::from_meters(5.0, 0.0, 5.0);
    game.state.player_states[0].decision = ynwa_core::game::DecisionState::Requested;
    let dm = ScriptedDecisionMaker::new(&game).unwrap();
    let mut ds = DecisionSystem::new().with_decision_maker(Box::new(dm));
    ds.update(&mut game, 1.0);
    assert!(
        game.state().player_states[0].last_error.is_none(),
        "{:?}",
        game.state().player_states[0].last_error
    );
}

// --- Multi-player helpers ---

fn make_player(
    team: ynwa_core::team::Team,
    number: u32,
    script: &str,
) -> ynwa_core::game::PlayerDef {
    use ynwa_core::region::GridCell;
    let field = ynwa_football::field_builder::create_football_field();
    let start_region = field
        .grid_dimensions()
        .create_region(GridCell::new(1, 1).unwrap(), GridCell::new(2, 2).unwrap())
        .unwrap();
    ynwa_core::game::PlayerDef::new(
        team,
        number,
        format!("Player {number}"),
        script.to_string(),
        std::collections::HashMap::from([(REGION_START_POSITION.to_string(), start_region)]),
    )
}

fn place_player(game: &mut ynwa_core::game::Game, index: usize, x: f32, z: f32) {
    game.state.player_states[index].position =
        ynwa_core::field::zones::Point3D::from_meters(x, 0.0, z);
}

/// Runs only player 0's script and returns its state.
fn run_caller(mut game: ynwa_core::game::Game) -> ynwa_core::game::PlayerState {
    for state in game.state.player_states.iter_mut() {
        state.decision = ynwa_core::game::DecisionState::Idle;
    }
    game.state.player_states[0].decision = ynwa_core::game::DecisionState::Requested;
    let dm = ScriptedDecisionMaker::new(&game).unwrap();
    let mut ds = DecisionSystem::new().with_decision_maker(Box::new(dm));
    ds.update(&mut game, 1.0);
    game.state().player_states[0].clone()
}

/// Runs `run_to(<query>)` for a team A player at `caller` and returns its state.
fn run_target_query(caller: (f32, f32), query: &str) -> ynwa_core::game::PlayerState {
    let script = format!("function make_decision() return run_to({query}) end");
    let mut game = create_test_game_with_preambles(&script);
    place_player(&mut game, 0, caller.0, caller.1);
    run_caller(game)
}

fn set_player_velocity(game: &mut ynwa_core::game::Game, index: usize, x: f32, z: f32) {
    game.state.player_states[index].velocity =
        ynwa_core::field::zones::Velocity3D::from_meters_per_second(x, 0.0, z);
}

fn set_ball(game: &mut ynwa_core::game::Game, pos: (f32, f32), vel: (f32, f32)) {
    game.state.ball_state.position =
        ynwa_core::field::zones::Point3D::from_meters(pos.0, 0.0, pos.1);
    game.state.ball_state.velocity =
        ynwa_core::field::zones::Velocity3D::from_meters_per_second(vel.0, 0.0, vel.1);
}

fn point_target(state: &ynwa_core::game::PlayerState) -> (f32, f32) {
    use uom::si::length::meter;
    let Some(Decision::Run(DecisionTarget::Point(point))) = state.current_decision() else {
        panic!("Expected Run(Point), got: {:?}", state.current_decision());
    };
    (point.x.get::<meter>(), point.z.get::<meter>())
}

fn kick_target(state: &ynwa_core::game::PlayerState) -> (f32, f32) {
    use uom::si::length::meter;
    let Some(Decision::Kick { target, .. }) = state.current_decision() else {
        panic!("Expected Kick, got: {:?}", state.current_decision());
    };
    (target.x.get::<meter>(), target.z.get::<meter>())
}

/// Runs `chase_ball()` for a team A player at `caller` against a ball with the given state.
fn run_chase_ball(
    caller: (f32, f32),
    ball_pos: (f32, f32),
    ball_vel: (f32, f32),
) -> ynwa_core::game::PlayerState {
    run_chase_ball_with_owner(caller, ball_pos, ball_vel, None)
}

/// Runs `chase_ball()` against a ball possessed by the opponent when `owner` is `Some`.
fn run_chase_ball_with_owner(
    caller: (f32, f32),
    ball_pos: (f32, f32),
    ball_vel: (f32, f32),
    owner: Option<usize>,
) -> ynwa_core::game::PlayerState {
    use ynwa_core::team::Team;
    let script = "function make_decision() return chase_ball() end";
    let players = vec![make_player(Team::A, 1, script), make_player(Team::B, 1, "")];
    let mut game = create_test_game_with_all_preambles(players);
    place_player(&mut game, 0, caller.0, caller.1);
    place_player(&mut game, 1, ball_pos.0, ball_pos.1);
    set_ball(&mut game, ball_pos, ball_vel);
    game.state.ball_state.possessed_by = owner;
    run_caller(game)
}

/// Runs the given pass script for a team A player with teammate 2 in the given state.
fn run_pass(
    caller: (f32, f32),
    teammate: (f32, f32),
    teammate_vel: (f32, f32),
    script: &str,
) -> ynwa_core::game::PlayerState {
    use ynwa_core::team::Team;
    let players = vec![
        make_player(Team::A, 1, script),
        make_player(Team::A, 2, ""),
        make_player(Team::B, 1, ""),
    ];
    let mut game = create_test_game_with_all_preambles(players);
    place_player(&mut game, 0, caller.0, caller.1);
    place_player(&mut game, 1, teammate.0, teammate.1);
    set_player_velocity(&mut game, 1, teammate_vel.0, teammate_vel.1);
    run_caller(game)
}

// --- count_teammates_around / count_opponents_around ---

#[test]
fn test_count_players_around() {
    let script = r#"
function make_decision()
    local pos = {x = 10, z = 10}
    assert(count_teammates_around(pos, 5.0) == 2,
        "strict radius includes me and excludes a teammate at exactly 5 m")
    assert(count_teammates_around(pos, 10.0) == 3, "all teammates within a larger radius")
    assert(count_opponents_around(pos, 5.0) == 1, "an opponent at exactly 5 m is excluded")
    assert(count_opponents_around(pos, 10.001) == 2, "both opponents within a larger radius")
    return {action = "stop"}
end
"#;
    use ynwa_core::team::Team;
    let players = vec![
        make_player(Team::A, 1, script),
        make_player(Team::A, 2, ""),
        make_player(Team::A, 3, ""),
        make_player(Team::B, 1, ""),
        make_player(Team::B, 2, ""),
    ];
    let mut game = create_test_game_with_all_preambles(players);
    place_player(&mut game, 0, 10.0, 10.0);
    place_player(&mut game, 1, 13.0, 10.0);
    place_player(&mut game, 2, 15.0, 10.0);
    place_player(&mut game, 3, 10.0, 14.0);
    place_player(&mut game, 4, 10.0, 20.0);
    let state = run_caller(game);
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
}

// --- is_among_closest_to_ball ---

#[test]
fn test_is_among_closest_to_ball() {
    use ynwa_core::team::Team;

    // (count, caller distance to ball, teammate distances to ball, expected)
    let cases: &[(u32, f32, &[f32], bool)] = &[
        (1, 10.0, &[12.0], true),
        (1, 10.0, &[5.0], false),
        (1, 10.0, &[10.0], true),
        (3, 10.0, &[2.0, 4.0], true),
        (3, 10.0, &[2.0, 4.0, 6.0], false),
        (0, 10.0, &[], false),
    ];

    for &(count, caller_distance, teammate_distances, expected) in cases {
        let script = format!(
            r#"
function make_decision()
    assert(is_among_closest_to_ball({count}) == {expected}, "count={count} expected {expected}")
    return {{action = "stop"}}
end
"#
        );
        let mut players = vec![make_player(Team::A, 1, &script)];
        for i in 0..teammate_distances.len() {
            players.push(make_player(Team::A, (i + 2) as u32, ""));
        }
        players.push(make_player(Team::B, 1, ""));

        let mut game = create_test_game_with_all_preambles(players);
        set_ball(&mut game, (0.0, 0.0), (0.0, 0.0));
        place_player(&mut game, 0, caller_distance, 0.0);
        for (i, distance) in teammate_distances.iter().enumerate() {
            place_player(&mut game, i + 1, *distance, 0.0);
        }
        let state = run_caller(game);
        assert!(
            state.last_error.is_none(),
            "count={count}, distances={teammate_distances:?}: {:?}",
            state.last_error
        );
    }
}

// --- teammate_numbers / opponent_numbers ---

fn number_lists_script(expected_teammates: &str, expected_opponents: &str) -> String {
    format!(
        r#"
local expected_teammates = {{{expected_teammates}}}
local expected_opponents = {{{expected_opponents}}}

function make_decision()
    local tms = teammate_numbers()
    assert(#tms == #expected_teammates, "teammate_numbers must exclude me")
    for i = 1, #tms do
        assert(tms[i] == expected_teammates[i], "teammate_numbers[" .. i .. "]")
    end

    local opps = opponent_numbers()
    assert(#opps == #expected_opponents, "opponent_numbers length")
    for i = 1, #opps do
        assert(opps[i] == expected_opponents[i], "opponent_numbers[" .. i .. "]")
    end

    return {{action = "stop"}}
end
"#
    )
}

#[test]
fn test_teammate_and_opponent_numbers() {
    use ynwa_core::team::Team;

    let team_a_players = vec![
        make_player(Team::A, 1, &number_lists_script("2, 3", "1, 2")),
        make_player(Team::A, 2, ""),
        make_player(Team::A, 3, ""),
        make_player(Team::B, 1, ""),
        make_player(Team::B, 2, ""),
    ];
    let state = run_caller(create_test_game_with_all_preambles(team_a_players));
    assert!(state.last_error.is_none(), "{:?}", state.last_error);

    let team_b_players = vec![
        make_player(Team::B, 5, &number_lists_script("6, 7", "3, 4")),
        make_player(Team::B, 6, ""),
        make_player(Team::B, 7, ""),
        make_player(Team::A, 3, ""),
        make_player(Team::A, 4, ""),
    ];
    let state = run_caller(create_test_game_with_all_preambles(team_b_players));
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
}

// --- teammate_position / opponent_position ---

#[test]
fn test_position_lookups_and_unknown_numbers() {
    let script = r#"
function make_decision()
    local tm = teammate_position(2)
    assert(math.abs(tm.x - 30) < 0.01 and math.abs(tm.z - 30) < 0.01, "teammate_position(2)")
    local opp = opponent_position(1)
    assert(math.abs(opp.x - 10) < 0.01 and math.abs(opp.z - 50) < 0.01, "opponent_position(1)")
    assert(not pcall(teammate_position, 99), "unknown teammate number must raise")
    assert(not pcall(opponent_position, 99), "unknown opponent number must raise")
    return {action = "stop"}
end
"#;
    use ynwa_core::team::Team;
    let players = vec![
        make_player(Team::A, 1, script),
        make_player(Team::A, 2, ""),
        make_player(Team::B, 1, ""),
    ];
    let mut game = create_test_game_with_all_preambles(players);
    place_player(&mut game, 1, 30.0, 30.0);
    place_player(&mut game, 2, 10.0, 50.0);
    let state = run_caller(game);
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
}

// --- ball_owner ---
#[test]
fn test_ball_owner_reports_nil_for_free_ball_and_index_when_possessed() {
    use ynwa_core::team::Team;

    let cases = [(None, "nil"), (Some(1), "1")];
    for (owner, expected) in cases {
        let script = format!(
            r#"
function make_decision()
    assert(ball_owner() == {expected}, "ball_owner() must equal {expected}, got " .. tostring(ball_owner()))
    return {{action = "stop"}}
end
"#
        );
        let players = vec![
            make_player(Team::A, 1, &script),
            make_player(Team::B, 1, ""),
        ];
        let mut game = create_test_game_with_all_preambles(players);
        game.state.ball_state.possessed_by = owner;
        let state = run_caller(game);
        assert!(
            state.last_error.is_none(),
            "owner={owner:?}: {:?}",
            state.last_error
        );
    }
}

// --- free player predicates ---

#[test]
fn test_is_teammate_free() {
    let script = r#"
function make_decision()
    assert(not is_teammate_free(2), "an opponent 4.9 m away marks the teammate as covered")
    assert(is_teammate_free(3), "an opponent at exactly 5 m leaves the teammate free")
    return {action = "stop"}
end
"#;
    use ynwa_core::team::Team;
    let players = vec![
        make_player(Team::A, 1, script),
        make_player(Team::A, 2, ""),
        make_player(Team::A, 3, ""),
        make_player(Team::B, 1, ""),
        make_player(Team::B, 2, ""),
    ];
    let mut game = create_test_game_with_all_preambles(players);
    place_player(&mut game, 0, 0.0, 0.0);
    place_player(&mut game, 1, 20.0, 20.0);
    place_player(&mut game, 2, 40.0, 40.0);
    place_player(&mut game, 3, 24.9, 20.0);
    place_player(&mut game, 4, 45.0, 40.0);
    let state = run_caller(game);
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
}

#[test]
fn test_is_opponent_free() {
    let script = r#"
function make_decision()
    assert(not is_opponent_free(1), "a teammate 4.9 m away marks the opponent as covered")
    assert(is_opponent_free(2), "a teammate at exactly 5 m leaves the opponent free")
    return {action = "stop"}
end
"#;
    use ynwa_core::team::Team;
    let players = vec![
        make_player(Team::A, 1, script),
        make_player(Team::A, 2, ""),
        make_player(Team::A, 3, ""),
        make_player(Team::B, 1, ""),
        make_player(Team::B, 2, ""),
    ];
    let mut game = create_test_game_with_all_preambles(players);
    place_player(&mut game, 0, 0.0, 0.0);
    place_player(&mut game, 1, 24.9, 20.0);
    place_player(&mut game, 2, 45.0, 40.0);
    place_player(&mut game, 3, 20.0, 20.0);
    place_player(&mut game, 4, 40.0, 40.0);
    let state = run_caller(game);
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
}

// --- directional predicates ---

#[test]
fn test_directional_predicates() {
    let script = r#"
function make_decision()
    assert(is_teammate_ahead(2), "teammate 2 is ahead")
    assert(is_teammate_behind(3), "teammate 3 is behind")
    assert(is_teammate_left(4), "teammate 4 is left")
    assert(is_teammate_right(5), "teammate 5 is right")
    assert(not is_teammate_ahead(6), "an offset of exactly 0.5 m is not ahead")
    assert(is_opponent_ahead(1), "opponent 1 is ahead")
    assert(is_opponent_behind(2), "opponent 2 is behind")
    assert(is_opponent_left(3), "opponent 3 is left")
    assert(is_opponent_right(4), "opponent 4 is right")

    -- Ball predicates have no tolerance: a 0.1 m offset is enough to decide.
    local my_z = my_position().z
    context.ball.position.z = my_z + 0.1
    assert(is_ball_ahead(), "ball above my Z is ahead")
    assert(not is_ball_behind(), "ball above my Z is not behind")
    context.ball.position.z = my_z - 0.1
    assert(is_ball_behind(), "ball below my Z is behind")
    assert(not is_ball_ahead(), "ball below my Z is not ahead")
    context.ball.position.z = my_z
    assert(not is_ball_ahead() and not is_ball_behind(), "ball level with me is neither")
    return {action = "stop"}
end
"#;
    use ynwa_core::team::Team;
    let players = vec![
        make_player(Team::A, 1, script),
        make_player(Team::A, 2, ""),
        make_player(Team::A, 3, ""),
        make_player(Team::A, 4, ""),
        make_player(Team::A, 5, ""),
        make_player(Team::A, 6, ""),
        make_player(Team::B, 1, ""),
        make_player(Team::B, 2, ""),
        make_player(Team::B, 3, ""),
        make_player(Team::B, 4, ""),
    ];
    let mut game = create_test_game_with_all_preambles(players);
    place_player(&mut game, 0, 10.0, 10.0);
    place_player(&mut game, 1, 10.0, 11.0);
    place_player(&mut game, 2, 10.0, 9.0);
    place_player(&mut game, 3, 9.0, 10.0);
    place_player(&mut game, 4, 11.0, 10.0);
    place_player(&mut game, 5, 10.0, 10.5);
    place_player(&mut game, 6, 10.0, 11.0);
    place_player(&mut game, 7, 10.0, 9.0);
    place_player(&mut game, 8, 9.0, 10.0);
    place_player(&mut game, 9, 11.0, 10.0);
    let state = run_caller(game);
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
}

// --- directional position offsets ---

#[test]
fn test_directional_position_offsets() {
    let cases = [
        ("position_ahead(my_position(), 5.0)", (10.0, 15.0)),
        ("position_behind(my_position(), 5.0)", (10.0, 5.0)),
        ("position_left(my_position(), 5.0)", (5.0, 10.0)),
        ("position_right(my_position(), 5.0)", (15.0, 10.0)),
    ];

    for (query, expected) in cases {
        let state = run_target_query((10.0, 10.0), query);
        assert!(
            state.last_error.is_none(),
            "query {query}: {:?}",
            state.last_error
        );
        let (x, z) = point_target(&state);
        assert!(
            (x - expected.0).abs() < 0.01 && (z - expected.1).abs() < 0.01,
            "query {query}: expected {expected:?}, got ({x}, {z})"
        );
    }
}

#[test]
fn test_directional_positions_compose_with_distance() {
    let script = r#"
function make_decision()
    local base = my_position()
    local target = position_right(position_ahead(base, 4.0), 3.0)
    assert(math.abs(distance(target, base) - 5.0) < 1e-6, "expected a 3-4-5 offset")
    return run_to(target)
end
"#;
    let mut game = create_test_game_with_preambles(script);
    place_player(&mut game, 0, 10.0, 10.0);
    let state = run_caller(game);
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
    let (x, z) = point_target(&state);
    assert!(
        (x - 13.0).abs() < 0.01 && (z - 14.0).abs() < 0.01,
        "expected the composed target (13, 14), got ({x}, {z})"
    );
}

#[test]
fn test_directional_positions_clamp_to_field_edges() {
    // The preamble test harness uses a 100 x 60 m field.
    let cases = [
        (
            "position_ahead(my_position(), 5.0)",
            (10.0, 58.0),
            (10.0, 60.0),
        ),
        (
            "position_behind(my_position(), 5.0)",
            (10.0, 3.0),
            (10.0, 0.0),
        ),
        (
            "position_left(my_position(), 5.0)",
            (3.0, 10.0),
            (0.0, 10.0),
        ),
        (
            "position_right(my_position(), 5.0)",
            (98.0, 10.0),
            (100.0, 10.0),
        ),
    ];

    for (query, caller, expected) in cases {
        let state = run_target_query(caller, query);
        assert!(
            state.last_error.is_none(),
            "query {query}: {:?}",
            state.last_error
        );
        let (x, z) = point_target(&state);
        assert!(
            (x - expected.0).abs() < 0.01 && (z - expected.1).abs() < 0.01,
            "query {query}: expected clamped {expected:?}, got ({x}, {z})"
        );
    }
}

// --- stop ---

#[test]
fn test_stop_returns_stop_with_the_given_reason() {
    let cases = [
        ("stop()", None),
        ("stop(\"holding_shape\")", Some("holding_shape")),
    ];

    for (call, expected_reason) in cases {
        let script = format!("function make_decision() return {call} end");
        let state = run_caller(create_test_game_with_preambles(&script));
        assert!(state.last_error.is_none(), "{call}: {:?}", state.last_error);
        assert!(
            matches!(state.current_decision(), Some(Decision::Stop)),
            "{call}: expected Stop, got {:?}",
            state.current_decision()
        );
        assert_eq!(state.decision_reason.as_deref(), expected_reason, "{call}");
    }
}

// --- chase_ball ---

#[test]
fn test_chase_ball_default_reason() {
    let script = r#"
function make_decision()
    return chase_ball()
end
"#;
    let state = run_caller(create_test_game_with_preambles(script));
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
    assert!(matches!(state.current_decision(), Some(Decision::Run(_))));
    assert_eq!(state.decision_reason.as_deref(), Some("chase_ball"));
}

#[test]
fn test_chase_ball_custom_reason() {
    let script = r#"
function make_decision()
    return chase_ball("recover")
end
"#;
    let state = run_caller(create_test_game_with_preambles(script));
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
    assert!(matches!(state.current_decision(), Some(Decision::Run(_))));
    assert_eq!(
        state.decision_reason.as_deref(),
        Some("recover | chase_ball")
    );
}

#[test]
fn test_chase_ball_stationary_targets_ball_position() {
    let state = run_chase_ball((10.0, 10.0), (30.0, 40.0), (0.0, 0.0));
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
    let (x, z) = point_target(&state);
    assert!(
        (x - 30.0).abs() < 0.01 && (z - 40.0).abs() < 0.01,
        "expected the ball position (30, 40), got ({x}, {z})"
    );
}

#[test]
fn test_chase_ball_leads_possessed_moving_ball_without_friction_cap() {
    // Ball speed 2: the free-ball stopping-time cap 0.5·2/3.5 ≈ 0.29 s would truncate the lead to
    // 0.57 m, but a possessed ball runs at constant speed, so t_est = MAX_LEAD_TIME = 1.5 s.
    let state = run_chase_ball_with_owner((10.0, 40.0), (30.0, 40.0), (2.0, 0.0), Some(1));
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
    let (x, z) = point_target(&state);
    assert!(
        (x - 33.0).abs() < 0.01 && (z - 40.0).abs() < 0.01,
        "expected lead (33, 40), got ({x}, {z})"
    );
}

#[test]
fn test_chase_ball_targets_stationary_ball_carrier() {
    let state = run_chase_ball_with_owner((10.0, 10.0), (30.0, 40.0), (0.0, 0.0), Some(1));
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
    let (x, z) = point_target(&state);
    assert!(
        (x - 30.0).abs() < 0.01 && (z - 40.0).abs() < 0.01,
        "expected the ball position (30, 40), got ({x}, {z})"
    );
}

#[test]
fn test_chase_ball_leads_moving_ball() {
    // 20 m away at 10 m/s: the stopping-time cap 0.5·10/3.5 ≈ 1.43 s bounds the lead → 14.29 m ahead.
    let state = run_chase_ball((10.0, 40.0), (30.0, 40.0), (10.0, 0.0));
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
    let (x, z) = point_target(&state);
    assert!(
        (x - 44.286).abs() < 0.01 && (z - 40.0).abs() < 0.01,
        "expected lead (44.286, 40), got ({x}, {z})"
    );
}

#[test]
fn test_chase_ball_leads_diagonal_velocity() {
    // Ball velocity is oblique to the grid, so both components contribute to the lead.
    let cases = [
        // Ball speed 10, stopping-time cap 0.5·10/3.5 ≈ 1.43 s; player would need 28.28/6.79 ≈ 4.17 s.
        ((10.0, 10.0), (30.0, 30.0), (6.0, 8.0), (38.571, 41.429)),
        // Ball speed 4, stopping-time cap 0.5·4/3.5 ≈ 0.57 s; player would need 5/6.79 ≈ 0.74 s.
        ((10.0, 10.0), (13.0, 14.0), (2.4, 3.2), (14.371, 15.829)),
    ];

    for (caller, ball_pos, ball_vel, expected) in cases {
        let state = run_chase_ball(caller, ball_pos, ball_vel);
        assert!(state.last_error.is_none(), "{:?}", state.last_error);
        let (x, z) = point_target(&state);
        assert!(
            (x - expected.0).abs() < 0.01 && (z - expected.1).abs() < 0.01,
            "expected lead {expected:?} for caller {caller:?}, ball {ball_pos:?} at {ball_vel:?}, got ({x}, {z})"
        );
    }
}

#[test]
fn test_chase_ball_respects_stopping_distance() {
    // A far player would need 39/6.79 ≈ 5.74 s, but the stopping-time cap 0.5·5/3.5 ≈ 0.71 s bounds the lead to the stopping point.
    let state = run_chase_ball((5.0, 10.0), (30.0, 40.0), (5.0, 0.0));
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
    let (x, z) = point_target(&state);
    assert!(
        (x - 33.571).abs() < 0.01 && (z - 40.0).abs() < 0.01,
        "expected lead (33.571, 40), got ({x}, {z})"
    );
}

#[test]
fn test_chase_ball_clamps_to_field() {
    let state = run_chase_ball((60.0, 95.0), (65.0, 100.0), (10.0, 10.0));
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
    let (x, z) = point_target(&state);
    assert!(
        (x - 68.0).abs() < 0.01,
        "expected the field width bound 68, got {x}"
    );
    assert!(
        (z - 104.615_38).abs() < 0.01,
        "expected the field length bound 104.61538, got {z}"
    );
}

// --- pass_to ---

#[test]
fn test_pass_to_stationary_teammate() {
    let state = run_pass(
        (10.0, 10.0),
        (30.0, 10.0),
        (0.0, 0.0),
        "function make_decision() return pass_to(2) end",
    );
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
    let Some(Decision::Kick { target, speed }) = state.current_decision() else {
        panic!("Expected Kick, got: {:?}", state.current_decision());
    };
    use uom::si::length::meter;
    assert!((target.x.get::<meter>() - 30.0).abs() < 0.01);
    assert!((target.z.get::<meter>() - 10.0).abs() < 0.01);
    assert!((speed - 17.0).abs() < 0.01, "pass speed must be 17 m/s");
    assert_eq!(state.decision_reason.as_deref(), Some("pass_to_#2"));
}

#[test]
fn test_pass_to_leads_moving_teammate() {
    // 20 m away: friction-aware average speed ≈ 14.60 m/s → 20 / 14.60 ≈ 1.37 s → 6.85 m ahead.
    let state = run_pass(
        (10.0, 10.0),
        (30.0, 10.0),
        (5.0, 0.0),
        "function make_decision() return pass_to(2) end",
    );
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
    let Some(Decision::Kick { target, .. }) = state.current_decision() else {
        panic!("Expected Kick, got: {:?}", state.current_decision());
    };
    use uom::si::length::meter;
    assert!((target.x.get::<meter>() - 36.848).abs() < 0.01);
    assert!((target.z.get::<meter>() - 10.0).abs() < 0.01);
}

#[test]
fn test_pass_to_leads_diagonal_velocity() {
    // Teammate velocity is oblique to the grid, so both components contribute to the lead.
    let cases = [
        // 28.28 m: friction-aware average speed ≈ 13.27 m/s → 2.13 s, capped by MAX_LEAD_TIME to 1.5 s.
        ((10.0, 10.0), (30.0, 30.0), (6.0, 8.0), (39.0, 42.0)),
        // 5 m: friction-aware average speed ≈ 16.47 m/s → 5 / 16.47 ≈ 0.30 s.
        ((10.0, 10.0), (13.0, 14.0), (3.0, 4.0), (13.911, 15.214)),
    ];

    for (caller, teammate, teammate_vel, expected) in cases {
        let state = run_pass(
            caller,
            teammate,
            teammate_vel,
            "function make_decision() return pass_to(2) end",
        );
        assert!(state.last_error.is_none(), "{:?}", state.last_error);
        let (x, z) = kick_target(&state);
        assert!(
            (x - expected.0).abs() < 0.01 && (z - expected.1).abs() < 0.01,
            "expected lead {expected:?} for caller {caller:?}, teammate {teammate:?} at {teammate_vel:?}, got ({x}, {z})"
        );
    }
}

#[test]
fn test_pass_to_clamps_to_field_with_margin() {
    let state = run_pass(
        (60.0, 100.0),
        (67.0, 104.0),
        (10.0, 10.0),
        "function make_decision() return pass_to(2) end",
    );
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
    let Some(Decision::Kick { target, .. }) = state.current_decision() else {
        panic!("Expected Kick, got: {:?}", state.current_decision());
    };
    use uom::si::length::meter;
    assert!((target.x.get::<meter>() - 67.0).abs() < 0.01);
    assert!((target.z.get::<meter>() - 103.615_38).abs() < 0.01);
}

#[test]
fn test_pass_to_custom_reason() {
    let state = run_pass(
        (10.0, 10.0),
        (30.0, 10.0),
        (0.0, 0.0),
        "function make_decision() return pass_to(2, \"build_up\") end",
    );
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
    assert_eq!(
        state.decision_reason.as_deref(),
        Some("build_up | pass_to_#2")
    );
}

#[test]
fn test_pass_to_unknown_teammate_raises() {
    let script = r#"
function make_decision()
    assert(not pcall(pass_to, 99), "unknown teammate number must raise")
    return {action = "stop"}
end
"#;
    let state = run_caller(create_test_game_with_preambles(script));
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
}

// --- directional lead passes ---

/// `(direction, unit offset)` for the four directional lead-pass actions.
const DIRECTIONAL_PASSES: [(&str, (f32, f32)); 4] = [
    ("ahead", (0.0, 1.0)),
    ("behind", (0.0, -1.0)),
    ("left", (-1.0, 0.0)),
    ("right", (1.0, 0.0)),
];

fn directional_pass_script(direction: &str) -> String {
    format!("function make_decision() return pass_{direction}_to(2) end")
}

fn assert_kick_at(state: &ynwa_core::game::PlayerState, expected: (f32, f32), builtin: &str) {
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
    let Some(Decision::Kick { target, speed }) = state.current_decision() else {
        panic!("Expected Kick, got: {:?}", state.current_decision());
    };
    use uom::si::length::meter;
    let x = target.x.get::<meter>();
    let z = target.z.get::<meter>();
    assert!(
        (x - expected.0).abs() < 0.01 && (z - expected.1).abs() < 0.01,
        "expected target {expected:?}, got ({x}, {z})"
    );
    assert!((speed - 17.0).abs() < 0.01, "pass speed must be 17 m/s");
    assert_eq!(state.decision_reason.as_deref(), Some(builtin));
}

#[test]
fn test_directional_pass_leads_stationary_teammate() {
    // Caller (30, 40), teammate (40, 52): 15.62 m at a friction-aware average speed of
    // 15.20 m/s → t_est ≈ 1.028 s → 6.977 m of lead at AVG_PLAYER_SPEED = 6.79 m/s.
    let teammate = (40.0, 52.0);
    let lead = 6.977;

    for (direction, (dx, dz)) in DIRECTIONAL_PASSES {
        let state = run_pass(
            (30.0, 40.0),
            teammate,
            (0.0, 0.0),
            &directional_pass_script(direction),
        );
        let expected = (teammate.0 + dx * lead, teammate.1 + dz * lead);
        assert_kick_at(&state, expected, &format!("pass_{direction}_to_#2"));
    }
}

#[test]
fn test_directional_pass_ignores_teammate_velocity() {
    let caller = (30.0, 40.0);
    let teammate = (40.0, 52.0);

    for (direction, _) in DIRECTIONAL_PASSES {
        let script = directional_pass_script(direction);
        let stationary = run_pass(caller, teammate, (0.0, 0.0), &script);
        let moving = run_pass(caller, teammate, (5.0, -2.0), &script);
        assert_eq!(
            kick_target(&stationary),
            kick_target(&moving),
            "{direction}: teammate velocity must not change the lead target"
        );
    }
}

#[test]
fn test_directional_pass_caps_lead_time() {
    // 72.3 m apart: the flight estimate exceeds MAX_LEAD_TIME, so the lead caps at
    // AVG_PLAYER_SPEED * 1.5 s = 10.185 m.
    let caller = (10.0, 10.0);
    let teammate = (40.0, 80.0);
    let cases = [
        ("ahead", (40.0, 90.185)),
        ("behind", (40.0, 69.815)),
        ("left", (29.815, 80.0)),
        ("right", (50.185, 80.0)),
    ];

    for (direction, expected) in cases {
        let state = run_pass(
            caller,
            teammate,
            (0.0, 0.0),
            &directional_pass_script(direction),
        );
        assert_kick_at(&state, expected, &format!("pass_{direction}_to_#2"));
    }
}

#[test]
fn test_directional_pass_clamps_to_field_with_margin() {
    let cases = [
        // Caller (10, 90), teammate (10, 103.5): the lead crosses the far goal line.
        ("ahead", (10.0, 90.0), (10.0, 103.5), (10.0, 103.615_38)),
        // Caller (10, 12), teammate (10, 1.5): the lead crosses the own goal line.
        ("behind", (10.0, 12.0), (10.0, 1.5), (10.0, 1.0)),
        // Caller (10, 40), teammate (1, 40): the lead crosses the left touchline.
        ("left", (10.0, 40.0), (1.0, 40.0), (1.0, 40.0)),
        // Caller (57, 40), teammate (67, 40): the lead crosses the right touchline.
        ("right", (57.0, 40.0), (67.0, 40.0), (67.0, 40.0)),
    ];

    for (direction, caller, teammate, expected) in cases {
        let state = run_pass(
            caller,
            teammate,
            (0.0, 0.0),
            &directional_pass_script(direction),
        );
        assert_kick_at(&state, expected, &format!("pass_{direction}_to_#2"));
    }
}

#[test]
fn test_directional_pass_custom_reason() {
    let teammate = (40.0, 52.0);

    for (direction, _) in DIRECTIONAL_PASSES {
        let script =
            format!("function make_decision() return pass_{direction}_to(2, \"build_up\") end");
        let state = run_pass((30.0, 40.0), teammate, (0.0, 0.0), &script);
        assert!(state.last_error.is_none(), "{:?}", state.last_error);
        assert_eq!(
            state.decision_reason.as_deref(),
            Some(format!("build_up | pass_{direction}_to_#2").as_str())
        );
    }
}

#[test]
fn test_directional_pass_unknown_teammate_raises() {
    let script = r#"
function make_decision()
    for _, pass in ipairs({pass_ahead_to, pass_behind_to, pass_left_to, pass_right_to}) do
        assert(not pcall(pass, 99), "unknown teammate number must raise")
    end
    return {action = "stop"}
end
"#;
    let state = run_caller(create_test_game_with_preambles(script));
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
}

#[test]
fn test_internal_pass_helper_is_not_public() {
    let script = r#"
function make_decision()
    assert(pass_to_with_velocity == nil, "the shared pass helper must stay local")
    return {action = "stop"}
end
"#;
    let state = run_caller(create_test_game_with_preambles(script));
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
}

// --- run_to_start_position ---

#[test]
fn test_run_to_start_position() {
    let script = r#"
function make_decision()
    return run_to_start_position()
end
"#;
    let mut game = create_test_game_with_preambles(script);
    request_decisions_for_all(&mut game);
    let dm = ScriptedDecisionMaker::new(&game).unwrap();
    let mut ds = DecisionSystem::new().with_decision_maker(Box::new(dm));
    ds.update(&mut game, 1.0);
    let state = &game.state().player_states[0];
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
    assert!(matches!(state.current_decision(), Some(Decision::Run(_))));
    assert_eq!(
        state.decision_reason.as_deref(),
        Some("run_to_start_position")
    );
}

#[test]
fn test_run_to_start_position_without_region_stops() {
    let script = r#"
function make_decision()
    context.me.regions["start"] = nil
    return run_to_start_position()
end
"#;
    let mut game = create_test_game_with_preambles(script);
    request_decisions_for_all(&mut game);
    let dm = ScriptedDecisionMaker::new(&game).unwrap();
    let mut ds = DecisionSystem::new().with_decision_maker(Box::new(dm));
    ds.update(&mut game, 1.0);
    let state = &game.state().player_states[0];
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
    assert!(matches!(state.current_decision(), Some(Decision::Stop)));
    assert_eq!(state.decision_reason.as_deref(), Some("no_start_position"));
}

#[test]
fn test_run_to_attack_position_custom_reason() {
    let script = r#"
function make_decision()
    context.me.regions["attack"] = {min_x = 10.0, max_x = 20.0, min_z = 10.0, max_z = 20.0}
    return run_to_attack_position("press")
end
"#;
    let state = run_caller(create_test_game_with_preambles(script));
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
    assert!(matches!(state.current_decision(), Some(Decision::Run(_))));
    assert_eq!(
        state.decision_reason.as_deref(),
        Some("press | run_to_attack_position")
    );
}

#[test]
fn test_run_to_attack_position_without_region_keeps_builtin_reason() {
    let script = r#"
function make_decision()
    return run_to_attack_position("press")
end
"#;
    let state = run_caller(create_test_game_with_preambles(script));
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
    assert!(matches!(state.current_decision(), Some(Decision::Stop)));
    assert_eq!(state.decision_reason.as_deref(), Some("no_attack_position"));
}

#[test]
fn test_run_to_attack_position_targets_region_center() {
    let script = r#"
function make_decision()
    context.me.regions["attack"] = {min_x = 10.0, max_x = 20.0, min_z = 30.0, max_z = 50.0}
    return run_to_attack_position()
end
"#;
    let state = run_caller(create_test_game_with_preambles(script));
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
    let (x, z) = point_target(&state);
    assert!(
        (x - 15.0).abs() < 0.01 && (z - 40.0).abs() < 0.01,
        "expected the attack region center (15, 40), got ({x}, {z})"
    );
    assert_eq!(
        state.decision_reason.as_deref(),
        Some("run_to_attack_position")
    );
}

#[test]
fn test_run_to_defence_position_targets_region_center() {
    let script = r#"
function make_decision()
    context.me.regions["defence"] = {min_x = 5.0, max_x = 25.0, min_z = 20.0, max_z = 40.0}
    return run_to_defence_position()
end
"#;
    let state = run_caller(create_test_game_with_preambles(script));
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
    let (x, z) = point_target(&state);
    assert!(
        (x - 15.0).abs() < 0.01 && (z - 30.0).abs() < 0.01,
        "expected the defence region center (15, 30), got ({x}, {z})"
    );
    assert_eq!(
        state.decision_reason.as_deref(),
        Some("run_to_defence_position")
    );
}

// --- default_goalkeeper_with_ball ---

#[test]
fn test_default_goalkeeper_with_ball_passes_to_nearest_eligible_teammate() {
    let script = r#"
function make_decision()
    return default_goalkeeper_with_ball()
end
"#;
    use ynwa_core::team::Team;
    let players = vec![
        make_player(Team::A, 1, script),
        make_player(Team::A, 2, ""),
        make_player(Team::A, 3, ""),
        make_player(Team::A, 4, ""),
    ];
    let mut game = create_test_game_with_all_preambles(players);
    place_player(&mut game, 0, 10.0, 10.0);
    place_player(&mut game, 1, 10.0, 30.0); // 20 m
    place_player(&mut game, 2, 10.0, 26.0); // 16 m, nearest eligible
    place_player(&mut game, 3, 10.0, 20.0); // 10 m, too close
    let state = run_caller(game);
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
    let Some(Decision::Kick { target, .. }) = state.current_decision() else {
        panic!("Expected Kick, got: {:?}", state.current_decision());
    };
    use uom::si::length::meter;
    assert!((target.z.get::<meter>() - 26.0).abs() < 0.01);
    assert_eq!(state.decision_reason.as_deref(), Some("pass_to_#3"));
}

#[test]
fn test_default_goalkeeper_with_ball_falls_back_to_goal() {
    let script = r#"
function make_decision()
    return default_goalkeeper_with_ball()
end
"#;
    use ynwa_core::team::Team;
    let players = vec![make_player(Team::A, 1, script), make_player(Team::A, 2, "")];
    let mut game = create_test_game_with_all_preambles(players);
    place_player(&mut game, 0, 10.0, 10.0);
    place_player(&mut game, 1, 10.0, 20.0); // 10 m, below the 15 m threshold
    let state = run_caller(game);
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
    assert!(matches!(
        state.current_decision(),
        Some(Decision::Kick { .. })
    ));
    assert!(
        state
            .decision_reason
            .as_deref()
            .unwrap_or("")
            .starts_with("kick_to_goal("),
        "expected a goal kick, got {:?}",
        state.decision_reason
    );
}

#[test]
fn test_default_goalkeeper_with_ball_custom_reason() {
    let script = r#"
function make_decision()
    return default_goalkeeper_with_ball("build_up")
end
"#;
    use ynwa_core::team::Team;
    let players = vec![
        make_player(Team::A, 1, script),
        make_player(Team::A, 2, ""),
        make_player(Team::A, 3, ""),
        make_player(Team::A, 4, ""),
    ];
    let mut game = create_test_game_with_all_preambles(players);
    place_player(&mut game, 0, 10.0, 10.0);
    place_player(&mut game, 1, 10.0, 30.0); // 20 m
    place_player(&mut game, 2, 10.0, 26.0); // 16 m, nearest eligible
    place_player(&mut game, 3, 10.0, 20.0); // 10 m, too close
    let state = run_caller(game);
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
    assert!(matches!(
        state.current_decision(),
        Some(Decision::Kick { .. })
    ));
    assert_eq!(
        state.decision_reason.as_deref(),
        Some("build_up | pass_to_#3")
    );
}

#[test]
fn test_default_set_piece_kick_passes_to_nearest_teammate() {
    let script = r#"
function make_decision()
    return default_set_piece_kick()
end
"#;
    use ynwa_core::team::Team;
    let players = vec![
        make_player(Team::A, 1, script),
        make_player(Team::A, 2, ""),
        make_player(Team::A, 3, ""),
    ];
    let mut game = create_test_game_with_all_preambles(players);
    place_player(&mut game, 0, 10.0, 10.0);
    place_player(&mut game, 1, 10.0, 30.0); // 20 m
    place_player(&mut game, 2, 10.0, 16.0); // 6 m, nearest
    let state = run_caller(game);
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
    let Some(Decision::Kick { target, .. }) = state.current_decision() else {
        panic!("Expected Kick, got: {:?}", state.current_decision());
    };
    use uom::si::length::meter;
    assert!((target.z.get::<meter>() - 16.0).abs() < 0.01);
    assert_eq!(state.decision_reason.as_deref(), Some("pass_to_#3"));
}

#[test]
fn test_default_set_piece_kick_custom_reason() {
    let script = r#"
function make_decision()
    return default_set_piece_kick("restart")
end
"#;
    use ynwa_core::team::Team;
    let players = vec![
        make_player(Team::A, 1, script),
        make_player(Team::A, 2, ""),
        make_player(Team::A, 3, ""),
    ];
    let mut game = create_test_game_with_all_preambles(players);
    place_player(&mut game, 0, 10.0, 10.0);
    place_player(&mut game, 1, 10.0, 30.0);
    place_player(&mut game, 2, 10.0, 16.0);
    let state = run_caller(game);
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
    assert!(matches!(
        state.current_decision(),
        Some(Decision::Kick { .. })
    ));
    assert_eq!(
        state.decision_reason.as_deref(),
        Some("restart | pass_to_#3")
    );
}

#[test]
fn test_restart_dispatches_i_have_set_piece_handler() {
    use ynwa_core::team::Team;
    let script = "function i_have_set_piece() return default_set_piece_kick() end";
    let players = vec![
        make_player(Team::A, 1, script),
        make_player(Team::A, 2, ""),
        make_player(Team::B, 1, ""),
    ];
    let mut game = create_test_game_with_all_preambles(players);
    game.state.stage = GameStage::Restart("corner".to_string());
    place_player(&mut game, 0, 10.0, 10.0);
    place_player(&mut game, 1, 10.0, 16.0);
    place_player(&mut game, 2, 10.0, 40.0);
    let state = run_caller(game);
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
    let Some(Decision::Kick { target, .. }) = state.current_decision() else {
        panic!("Expected Kick, got: {:?}", state.current_decision());
    };
    use uom::si::length::meter;
    assert!((target.z.get::<meter>() - 16.0).abs() < 0.01);
}

// --- default_set_piece_kick restart dispatch ---

/// Runs a default action for a team A taker at (30, 40) with teammate 2 at `teammate`.
fn run_default_in_stage(
    stage: GameStage,
    script: &str,
    teammate: (f32, f32),
) -> ynwa_core::game::PlayerState {
    use ynwa_core::team::Team;
    let players = vec![make_player(Team::A, 1, script), make_player(Team::A, 2, "")];
    let mut game = create_test_game_with_all_preambles_and_stage(players, stage);
    place_player(&mut game, 0, 30.0, 40.0);
    place_player(&mut game, 1, teammate.0, teammate.1);
    run_caller(game)
}

#[test]
fn test_default_set_piece_kick_leads_forward_on_kick_off_and_goal_kick() {
    // Teammate 2 is 15.62 m away → 6.977 m of forward lead at AVG_PLAYER_SPEED = 6.79 m/s.
    let cases = [
        ("kick off", "pass_ahead_to_#2"),
        ("goal kick", "pass_ahead_to_#2"),
        ("corner", "pass_to_#2"),
        ("throw in", "pass_to_#2"),
    ];

    for (stage_reason, expected_reason) in cases {
        let stage = GameStage::Restart(stage_reason.to_string());
        let script = "function make_decision() return default_set_piece_kick() end";
        let state = run_default_in_stage(stage, script, (40.0, 52.0));
        let expected = if expected_reason.starts_with("pass_ahead") {
            (40.0, 58.977)
        } else {
            (40.0, 52.0)
        };
        assert_kick_at(&state, expected, expected_reason);
    }
}

#[test]
fn test_default_set_piece_kick_composes_custom_reason() {
    let cases = [
        ("kick off", "restart | pass_ahead_to_#2"),
        ("goal kick", "restart | pass_ahead_to_#2"),
        ("corner", "restart | pass_to_#2"),
        ("throw in", "restart | pass_to_#2"),
    ];

    for (stage_reason, expected_reason) in cases {
        let stage = GameStage::Restart(stage_reason.to_string());
        let script = "function make_decision() return default_set_piece_kick(\"restart\") end";
        let state = run_default_in_stage(stage, script, (40.0, 52.0));
        let expected = if expected_reason.contains("pass_ahead") {
            (40.0, 58.977)
        } else {
            (40.0, 52.0)
        };
        assert_kick_at(&state, expected, expected_reason);
    }
}

// --- default_goalkeeper_with_ball restart dispatch ---

#[test]
fn test_default_goalkeeper_with_ball_leads_forward_on_kick_off_and_goal_kick() {
    // Teammate 2 is 16 m away → 7.17 m of forward lead at AVG_PLAYER_SPEED = 6.79 m/s.
    let cases = [
        (
            GameStage::Restart("goal kick".to_string()),
            "pass_ahead_to_#2",
        ),
        (
            GameStage::Restart("kick off".to_string()),
            "pass_ahead_to_#2",
        ),
        (GameStage::Play, "pass_to_#2"),
        (GameStage::Restart("corner".to_string()), "pass_to_#2"),
    ];

    for (stage, expected_reason) in cases {
        let script = "function make_decision() return default_goalkeeper_with_ball() end";
        let state = run_default_in_stage(stage, script, (30.0, 56.0));
        let expected = if expected_reason.starts_with("pass_ahead") {
            (30.0, 63.17)
        } else {
            (30.0, 56.0)
        };
        assert_kick_at(&state, expected, expected_reason);
    }
}

#[test]
fn test_default_goalkeeper_with_ball_composes_custom_reason() {
    let cases = [
        (
            GameStage::Restart("goal kick".to_string()),
            "build_up | pass_ahead_to_#2",
        ),
        (
            GameStage::Restart("kick off".to_string()),
            "build_up | pass_ahead_to_#2",
        ),
        (GameStage::Play, "build_up | pass_to_#2"),
        (
            GameStage::Restart("corner".to_string()),
            "build_up | pass_to_#2",
        ),
    ];

    for (stage, expected_reason) in cases {
        let script =
            "function make_decision() return default_goalkeeper_with_ball(\"build_up\") end";
        let state = run_default_in_stage(stage, script, (30.0, 56.0));
        let expected = if expected_reason.contains("pass_ahead") {
            (30.0, 63.17)
        } else {
            (30.0, 56.0)
        };
        assert_kick_at(&state, expected, expected_reason);
    }
}

// --- each ---

#[test]
fn test_each_yields_numbers_in_list_order() {
    let script = r#"
function make_decision()
    local seen = {}
    for player in each({10, 11}) do
        assert(type(player) == "number", "each must yield a single squad number")
        table.insert(seen, player)
    end
    assert(#seen == 2, "each must run once per number, got " .. #seen)
    assert(seen[1] == 10 and seen[2] == 11, "each must preserve list order")
    return {action = "stop"}
end
"#;
    use ynwa_core::team::Team;
    let players = vec![
        make_player(Team::A, 1, script),
        make_player(Team::A, 10, ""),
        make_player(Team::A, 11, ""),
    ];
    let state = run_caller(create_test_game_with_all_preambles(players));
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
}

#[test]
fn test_each_empty_source_yields_no_iterations() {
    let script = r#"
function make_decision()
    local iterations = 0
    for _ in each({}) do
        iterations = iterations + 1
    end
    assert(iterations == 0, "each({}) must not run the loop body")
    return {action = "stop"}
end
"#;
    use ynwa_core::team::Team;
    let players = vec![make_player(Team::A, 1, script)];
    let state = run_caller(create_test_game_with_all_preambles(players));
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
}

// --- order_by_distance_asc ---

#[test]
fn test_order_by_distance_asc_sorts_with_stable_tie_break() {
    let script = r#"
function make_decision()
    local seen = {}
    for player in order_by_distance_asc({6, 8, 7, 11}) do
        table.insert(seen, player)
    end
    assert(#seen == 4, "order_by_distance_asc must yield every number")
    -- 7 is nearest; 6 and 8 are tied and keep their input order; 11 is furthest.
    assert(seen[1] == 7, "nearest number first, got " .. tostring(seen[1]))
    assert(seen[2] == 6 and seen[3] == 8, "tied numbers keep input order")
    assert(seen[4] == 11, "furthest number last, got " .. tostring(seen[4]))
    return {action = "stop"}
end
"#;
    use ynwa_core::team::Team;
    let players = vec![
        make_player(Team::A, 1, script),
        make_player(Team::A, 6, ""),
        make_player(Team::A, 8, ""),
        make_player(Team::A, 7, ""),
        make_player(Team::A, 11, ""),
    ];
    let mut game = create_test_game_with_all_preambles(players);
    place_player(&mut game, 0, 10.0, 10.0);
    place_player(&mut game, 1, 15.0, 10.0);
    place_player(&mut game, 2, 10.0, 15.0);
    place_player(&mut game, 3, 12.0, 10.0);
    place_player(&mut game, 4, 20.0, 10.0);
    let state = run_caller(game);
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
}

#[test]
fn test_order_by_distance_asc_empty_source_yields_no_iterations() {
    let script = r#"
function make_decision()
    local iterations = 0
    for _ in order_by_distance_asc({}) do
        iterations = iterations + 1
    end
    assert(iterations == 0, "order_by_distance_asc({}) must not run the loop body")
    return {action = "stop"}
end
"#;
    use ynwa_core::team::Team;
    let players = vec![make_player(Team::A, 1, script)];
    let state = run_caller(create_test_game_with_all_preambles(players));
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
}

#[test]
fn test_iterators_compose_with_full_team_number_lists() {
    let script = r#"
function make_decision()
    local tms = teammate_numbers()
    local seen_teammates = {}
    for player in order_by_distance_asc(teammate_numbers()) do
        table.insert(seen_teammates, player)
    end
    assert(#seen_teammates == #tms, "every teammate number must be yielded")
    for i = 1, #seen_teammates do
        local known = false
        for j = 1, #tms do
            if tms[j] == seen_teammates[i] then known = true end
        end
        assert(known, "unexpected teammate number " .. tostring(seen_teammates[i]))
    end
    for i = 2, #seen_teammates do
        local prev = distance(my_position(), teammate_position(seen_teammates[i - 1]))
        local cur = distance(my_position(), teammate_position(seen_teammates[i]))
        assert(prev <= cur, "teammates must be ordered by ascending distance")
    end

    local opps = opponent_numbers()
    local seen_opponents = {}
    for player in each(opponent_numbers()) do
        table.insert(seen_opponents, player)
    end
    assert(#seen_opponents == #opps, "every opponent number must be yielded")
    for i = 1, #opps do
        assert(seen_opponents[i] == opps[i], "each must preserve opponent_numbers order")
    end
    return {action = "stop"}
end
"#;
    use ynwa_core::team::Team;
    let players = vec![
        make_player(Team::A, 1, script),
        make_player(Team::A, 2, ""),
        make_player(Team::A, 3, ""),
        make_player(Team::A, 4, ""),
        make_player(Team::B, 1, ""),
        make_player(Team::B, 2, ""),
    ];
    let mut game = create_test_game_with_all_preambles(players);
    place_player(&mut game, 0, 10.0, 10.0);
    place_player(&mut game, 1, 11.0, 10.0);
    place_player(&mut game, 2, 10.0, 13.0);
    place_player(&mut game, 3, 10.0, 20.0);
    place_player(&mut game, 4, 30.0, 30.0);
    place_player(&mut game, 5, 40.0, 40.0);
    let state = run_caller(game);
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
}

// --- internal and removed helpers are not visible in the player scope ---

#[test]
fn test_internal_and_removed_helpers_are_nil_in_player_scope() {
    let script = r#"
function make_decision()
    assert(parse_col == nil, "parse_col must be internal")
    assert(parse_notation == nil, "parse_notation must be internal")
    assert(region_bounds == nil, "region_bounds must be internal")
    assert(is_in_region_obj == nil, "is_in_region_obj must not exist")
    assert(run_to_region_obj == nil, "run_to_region_obj must be internal")
    assert(compose_reason == nil, "compose_reason must be internal")
    assert(get_teammate_by_number == nil, "get_teammate_by_number must be internal")
    assert(am_i_ball_owner == nil, "am_i_ball_owner must be internal")
    assert(clamp_to_field == nil, "clamp_to_field must be internal")
    assert(teammate_velocity == nil, "teammate_velocity must be internal")
    assert(opponent_velocity == nil, "opponent_velocity must be internal")
    assert(kick_to_position == nil, "kick_to_position must be internal")
    assert(ball_owner_number == nil, "ball_owner_number must be removed")
    assert(pass_to_teammate == nil, "pass_to_teammate must be removed")
    assert(pass_to_players_by_numbers == nil, "pass_to_players_by_numbers must be removed")
    assert(kick_to_cell == nil, "kick_to_cell must be removed")
    assert(is_in_region == nil, "is_in_region must be removed")
    assert(ball_is_in_region == nil, "ball_is_in_region must be removed")
    assert(is_in_opponent_penalty_area == nil, "is_in_opponent_penalty_area must be removed")
    assert(is_in_left_half == nil, "is_in_left_half must be removed")
    assert(is_in_right_half == nil, "is_in_right_half must be removed")
    assert(run_to_position == nil, "run_to_position must be removed")
    assert(run_to_region == nil, "run_to_region must be removed")
    assert(run_to_opponent_penalty_area == nil, "run_to_opponent_penalty_area must be removed")
    assert(kick_to_region == nil, "kick_to_region must be removed")
    return {action = "stop"}
end
"#;
    let mut game = create_test_game_with_preambles(script);
    request_decisions_for_all(&mut game);
    let dm = ScriptedDecisionMaker::new(&game).unwrap();
    let mut ds = DecisionSystem::new().with_decision_maker(Box::new(dm));
    ds.update(&mut game, 1.0);
    assert!(
        game.state().player_states[0].last_error.is_none(),
        "{:?}",
        game.state().player_states[0].last_error
    );
}

// --- set-piece predicates ---

/// Runs `script` as player 0's `make_decision` under `stage` and returns its state.
fn run_script_state(script: &str, stage: GameStage) -> ynwa_core::game::PlayerState {
    run_caller(create_test_game_with_preambles_and_stage(script, stage))
}

/// Runs a script asserting every set-piece predicate against `expected` under `stage`.
fn run_set_piece_predicates(stage: GameStage, expected: [bool; 4]) -> Option<String> {
    let script = format!(
        r#"
function make_decision()
    assert(is_corner() == {}, "is_corner()")
    assert(is_throw_in() == {}, "is_throw_in()")
    assert(is_goal_kick() == {}, "is_goal_kick()")
    assert(is_kick_off() == {}, "is_kick_off()")
    if is_restart_stage() then
        return {{action = "kick", target = {{x = 10.0, z = 10.0}}, speed = 17.0}}
    end
    return {{action = "run", target_type = "point", target = {{x = 10.0, y = 0.0, z = 10.0}}}}
end
"#,
        expected[0], expected[1], expected[2], expected[3]
    );
    run_script_state(&script, stage).last_error
}

#[test]
fn test_set_piece_predicates_reflect_stage_reason() {
    let cases = [
        (GameStage::Play, [false, false, false, false]),
        (
            GameStage::Setup("corner".to_string()),
            [true, false, false, false],
        ),
        (
            GameStage::Restart("corner".to_string()),
            [true, false, false, false],
        ),
        (
            GameStage::Setup("throw in".to_string()),
            [false, true, false, false],
        ),
        (
            GameStage::Restart("throw in".to_string()),
            [false, true, false, false],
        ),
        (
            GameStage::Setup("goal kick".to_string()),
            [false, false, true, false],
        ),
        (
            GameStage::Setup("kick off".to_string()),
            [false, false, false, true],
        ),
        (
            GameStage::Restart("free kick".to_string()),
            [false, false, false, false],
        ),
    ];

    for (stage, expected) in cases {
        let error = run_set_piece_predicates(stage.clone(), expected);
        assert!(error.is_none(), "{stage:?}: {error:?}");
    }
}

// --- unified run_to and kick_to ---

fn football_field_size() -> (f32, f32) {
    use uom::si::length::meter;
    let field = ynwa_football::field_builder::create_football_field();
    (field.width().get::<meter>(), field.length().get::<meter>())
}

/// Runs `script` for a Team A player on the football field and returns its state.
fn run_football_script(script: &str) -> ynwa_core::game::PlayerState {
    let state = run_caller(create_test_game_football_field_with_preambles(script));
    assert!(state.last_error.is_none(), "{:?}", state.last_error);
    state
}

/// Metric center of an area's bounds and the matching `run_to_area`/`kick_to_area` reason.
fn zone_center_and_reason(bounds: AreaBounds, reason_prefix: &str) -> ((f32, f32), String) {
    let center_x = (bounds.0 as f64 + bounds.1 as f64) / 2.0;
    let center_z = (bounds.2 as f64 + bounds.3 as f64) / 2.0;
    (
        (center_x as f32, center_z as f32),
        format!("{reason_prefix}({center_x:.1},{center_z:.1})"),
    )
}

/// Metric center of grid region `from_col, from_row`..`to_col, to_row` on the football field.
fn grid_region_center(from_col: u32, from_row: u32, to_col: u32, to_row: u32) -> (f32, f32) {
    use uom::si::length::meter;
    let field = ynwa_football::field_builder::create_football_field();
    let cell_w = field.width().get::<meter>() as f64 / field.grid_columns() as f64;
    let cell_h = field.length().get::<meter>() as f64 / field.grid_rows() as f64;
    (
        (((from_col - 1) + to_col) as f64 * cell_w / 2.0) as f32,
        (((from_row - 1) + to_row) as f64 * cell_h / 2.0) as f32,
    )
}

fn assert_run_point(
    state: &ynwa_core::game::PlayerState,
    expected: (f32, f32),
    expected_reason: &str,
) {
    let (x, z) = point_target(state);
    assert!(
        (x - expected.0).abs() < 0.01 && (z - expected.1).abs() < 0.01,
        "expected target {expected:?}, got ({x}, {z})"
    );
    assert_eq!(state.decision_reason.as_deref(), Some(expected_reason));
}

#[test]
fn test_run_to_position_clamps_to_field_and_composes_reason() {
    let (width, length) = football_field_size();
    let cases = [
        (
            "{x = 12.5, z = 34.5}",
            (12.5, 34.5),
            "run_to_position(12.5,34.5)".to_string(),
        ),
        (
            "{x = -5.0, z = 200.0}",
            (0.0, length),
            format!("run_to_position(0.0,{length:.1})"),
        ),
        (
            "{x = 100.0, z = -3.0}",
            (width, 0.0),
            format!("run_to_position({width:.1},0.0)"),
        ),
        (
            "{x = 1.0, z = 2.0}, \"cover\"",
            (1.0, 2.0),
            "cover | run_to_position(1.0,2.0)".to_string(),
        ),
    ];

    for (query, expected, expected_reason) in cases {
        let script = format!("function make_decision() return run_to({query}) end");
        let state = run_football_script(&script);
        assert_run_point(&state, expected, &expected_reason);
    }
}

#[test]
fn test_run_to_grid_region_targets_the_region() {
    use ynwa_core::region::GridCell;

    let field = ynwa_football::field_builder::create_football_field();
    let expected = field
        .grid_dimensions()
        .create_region(
            GridCell::new(12, 36).unwrap(),
            GridCell::new(15, 39).unwrap(),
        )
        .unwrap();

    // (extra argument, expected reason)
    let cases = [
        ("", "run_to_region:L36-O39"),
        (", \"corner\"", "corner | run_to_region:L36-O39"),
    ];

    for (extra, expected_reason) in cases {
        let script = format!(
            r#"
function make_decision()
    return run_to(region("L36", "O39"){extra})
end
"#
        );
        let state = run_football_script(&script);

        let Some(Decision::Run(DecisionTarget::Region(region))) = state.current_decision() else {
            panic!("Expected Run(Region), got: {:?}", state.current_decision());
        };
        assert_eq!(region, &expected, "run_to(region(...){extra})");
        assert_eq!(
            state.decision_reason.as_deref(),
            Some(expected_reason),
            "run_to(region(...){extra})"
        );
    }
}

#[test]
fn test_run_to_named_zone_targets_zone_center() {
    use ynwa_core::team::Team;

    let field = ynwa_football::field_builder::create_football_field();
    // (area expression, extra argument, bounds)
    let cases: &[(&str, &str, AreaBounds)] = &[
        ("own_half()", "", (0.0, 68.0, 0.0, 52.307_69)),
        (
            "opponent_penalty_area()",
            "",
            team_oriented_zone_bounds(&field, "penalty_area", Team::B, Team::A),
        ),
        ("own_half()", ", \"cover\"", (0.0, 68.0, 0.0, 52.307_69)),
    ];

    for &(area, extra, bounds) in cases {
        let script = format!("function make_decision() return run_to({area}{extra}) end");
        let state = run_football_script(&script);
        let (expected, builtin) = zone_center_and_reason(bounds, "run_to_area");
        let expected_reason = if extra.is_empty() {
            builtin
        } else {
            format!("cover | {builtin}")
        };
        assert_run_point(&state, expected, &expected_reason);
    }
}

#[test]
fn test_kick_to_position_clamps_to_field_and_composes_reason() {
    let (width, length) = football_field_size();
    let cases = [
        (
            "{x = 12.5, z = 34.5}",
            (12.5, 34.5),
            "kick_to_position(12.5,34.5)".to_string(),
        ),
        (
            "{x = -5.0, z = 200.0}",
            (0.0, length),
            format!("kick_to_position(0.0,{length:.1})"),
        ),
        (
            "{x = 100.0, z = -3.0}",
            (width, 0.0),
            format!("kick_to_position({width:.1},0.0)"),
        ),
        (
            "{x = 1.0, z = 2.0}, \"corner\"",
            (1.0, 2.0),
            "corner | kick_to_position(1.0,2.0)".to_string(),
        ),
    ];

    for (query, expected, expected_reason) in cases {
        let script = format!("function make_decision() return kick_to({query}) end");
        let state = run_football_script(&script);
        assert_kick_at(&state, expected, &expected_reason);
    }
}

#[test]
fn test_kick_to_grid_region_targets_metric_center_at_pass_speed() {
    // (from, from_col, from_row, to, to_col, to_row, extra argument)
    let cases = [
        ("A1", 1, 1, "B2", 2, 2, ""),
        ("M22", 13, 22, "M22", 13, 22, ""),
        ("L36", 12, 36, "O39", 15, 39, ""),
        ("L36", 12, 36, "O39", 15, 39, ", \"corner\""),
    ];

    for (from, from_col, from_row, to, to_col, to_row, extra) in cases {
        let script = format!(
            r#"
function make_decision()
    return kick_to(region("{from}", "{to}"){extra})
end
"#
        );
        let state = run_football_script(&script);
        let expected = grid_region_center(from_col, from_row, to_col, to_row);
        let builtin = format!("kick_to_region:{from}-{to}");
        let expected_reason = if extra.is_empty() {
            builtin
        } else {
            format!("corner | {builtin}")
        };
        assert_kick_at(&state, expected, &expected_reason);
    }
}

#[test]
fn test_kick_to_named_zone_targets_zone_center_at_pass_speed() {
    use ynwa_core::team::Team;

    let field = ynwa_football::field_builder::create_football_field();
    let own = team_oriented_zone_bounds(&field, "penalty_area", Team::A, Team::A);
    let opponent = team_oriented_zone_bounds(&field, "penalty_area", Team::B, Team::A);
    // (area expression, extra argument, bounds)
    let cases: &[(&str, &str, AreaBounds)] = &[
        ("opponent_penalty_area()", "", opponent),
        ("own_penalty_area()", "", own),
        ("own_half()", "", (0.0, 68.0, 0.0, 52.307_69)),
        ("opponent_penalty_area()", ", \"build_up\"", opponent),
    ];

    for &(area, extra, bounds) in cases {
        let script = format!("function make_decision() return kick_to({area}{extra}) end");
        let state = run_football_script(&script);
        let (expected, builtin) = zone_center_and_reason(bounds, "kick_to_area");
        let expected_reason = if extra.is_empty() {
            builtin
        } else {
            format!("build_up | {builtin}")
        };
        assert_kick_at(&state, expected, &expected_reason);
    }
}

#[test]
fn test_kick_to_invalid_region_notation_causes_error() {
    let script = r#"
function make_decision()
    return kick_to(region("1A", "Z44"))
end
"#;
    let mut game = create_test_game_with_preambles(script);
    place_player(&mut game, 0, 10.0, 10.0);
    let state = run_caller(game);
    assert!(state.last_error.is_some());
}

#[test]
fn test_get_opponent_goal_returns_valid_zone() {
    // For Team A the opponent goal is goal_b (at Z = field_length..field_length+GOAL_DEPTH).
    // After coordinate transformation both teams see their opponent goal with min_z >= field_length
    // and a width matching the FIFA spec (~7.32 m).
    let script = r#"
        function make_decision()
            local goal = get_opponent_goal()
            if not goal then
                error("get_opponent_goal() returned nil")
            end

            local width = goal.max_x - goal.min_x
            local expected_width = 7.32
            if math.abs(width - expected_width) > 0.1 then
                error("goal width=" .. tostring(width) .. " expected ~" .. tostring(expected_width))
            end

            -- Opponent goal starts at or beyond the far goal line
            if goal.min_z < GAME_DATA.field.length then
                error("opponent goal min_z=" .. tostring(goal.min_z) ..
                      " must be >= field_length=" .. tostring(GAME_DATA.field.length))
            end

            -- Goal must be centred on the X axis
            local field_half_x = GAME_DATA.field.width / 2
            local goal_center_x = (goal.min_x + goal.max_x) / 2
            if math.abs(goal_center_x - field_half_x) > 0.1 then
                error("goal not centred: center_x=" .. tostring(goal_center_x) ..
                      " field_half_x=" .. tostring(field_half_x))
            end

            return {action = "stop"}
        end
    "#;

    let mut game = create_test_game_football_field_with_preambles(script);
    request_decisions_for_all(&mut game);

    let decision_maker =
        ScriptedDecisionMaker::new(&game).expect("Failed to create ScriptedDecisionMaker");
    let mut decision_system = DecisionSystem::new().with_decision_maker(Box::new(decision_maker));
    decision_system.update(&mut game, 1.0);

    let player_state = &game.state().player_states[0];
    assert!(
        player_state.last_error.is_none(),
        "get_opponent_goal() test failed: {:?}",
        player_state.last_error
    );
}
