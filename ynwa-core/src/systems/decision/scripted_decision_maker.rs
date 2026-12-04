//! Adapter between ynwa-core domain types and ynwa-decisions JSON API.
//!
//! JSON contract (ynwa-core ↔ ynwa-decisions):
//! - `build_config()`: player scripts → JSON config
//! - `build_context()`: Game state → JSON context; Team B sees flipped coordinates
//! - `parse_json_decision()`: JSON → domain Decision; does NOT flip (flipping at system boundaries)
//!
//! Lua script return format:
//! - `{action="stop"}`
//! - `{action="run", target_type="point", target={x, z}}`
//! - `{action="run", target_type="cell", target="A5"}`
//! - `{action="run", target_type="region", target={from="A1", to="C3"}}`
//! - `{action="kick", target={x, z}}`
//! - optional `reason` field (string, logged on error/debug)

use crate::field::zones::{Point3D, Velocity3D};
use crate::game::{Decision, Game, GameStage};
use crate::physics_util::{
    AVG_SPEED_METERS_PER_SECOND, BALL_FRICTION_DECELERATION, MAX_KICK_SPEED,
    MAX_SPEED_METERS_PER_SECOND,
};
use crate::team::Team;
use serde_json::json;
use uom::si::length::meter;
use uom::si::velocity::meter_per_second;
use ynwa_decisions::DecisionEngine;

use super::decision_parser;
use super::{DecisionError, DecisionMaker};

/// DecisionMaker that executes user-defined Lua scripts via ynwa-decisions engine.
///
/// This implementation builds context from game state, executes player scripts,
/// and parses the resulting JSON decisions using the decision_parser module.
pub struct ScriptedDecisionMaker {
    engine: DecisionEngine,
}

impl ScriptedDecisionMaker {
    pub fn new(game: &Game) -> Result<Self, DecisionError> {
        let config = Self::build_config(game);
        let scripting = &game.config().scripting;

        // Create DecisionEngine with preambles from game config
        let engine = DecisionEngine::new(
            &config,
            &scripting.core_preamble,
            &scripting.stdlib_preamble,
        )
        .map_err(|e| {
            DecisionError::RuntimeError(format!("Failed to create DecisionEngine: {}", e))
        })?;

        Ok(Self { engine })
    }

    fn build_config(game: &Game) -> serde_json::Value {
        let config = game.config();
        let scripting = &config.scripting;

        let field_width = config.field.width().get::<meter>();
        let field_length = config.field.length().get::<meter>();

        // static_data duplicated for each player to maintain orientation
        json!({
            "team_preambles": {
                "team_a": scripting.team_a_preamble,
                "team_b": scripting.team_b_preamble
            },
            "players": config.players.iter().map(|p| {
                let team_key = match p.team {
                    Team::A => "team_a",
                    Team::B => "team_b",
                };
                json!({
                    "script": p.script,
                    "team": team_key,
                    "static_data": {
                        "zones": Self::zones_to_json_for_team(&config.field, p.team, field_width, field_length),
                        "field": {
                            "width": field_width,
                            "length": field_length,
                            "columns": config.field.grid_columns(),
                            "rows": config.field.grid_rows()
                        },
                        "physics": {
                            "max_kick_speed": MAX_KICK_SPEED,
                            "max_player_speed": MAX_SPEED_METERS_PER_SECOND,
                            "avg_player_speed": AVG_SPEED_METERS_PER_SECOND,
                            "ball_friction": BALL_FRICTION_DECELERATION
                        }
                    }
                })
            }).collect::<Vec<_>>()
        })
    }

    fn zones_to_json_for_team(
        field: &crate::field::Field,
        viewer_team: Team,
        field_width: f32,
        field_length: f32,
    ) -> serde_json::Value {
        use crate::field::zones::ZoneGeometry;
        use serde_json::json;

        let mut zones_map = serde_json::Map::new();

        for ((name, team), zone) in field.zones() {
            let team_suffix = match team {
                Some(Team::A) => "_a",
                Some(Team::B) => "_b",
                None => "",
            };
            let key = format!("{}{}", name, team_suffix);

            let geometry_json = match &zone.geometry {
                ZoneGeometry::Rectangle(rect) => {
                    // Transform coordinates for Team B
                    let (min_x, max_x, min_z, max_z) = if viewer_team == Team::B {
                        let flipped_min_x = field_width - rect.max.x.get::<meter>();
                        let flipped_max_x = field_width - rect.min.x.get::<meter>();
                        let flipped_min_z = field_length - rect.max.z.get::<meter>();
                        let flipped_max_z = field_length - rect.min.z.get::<meter>();
                        (flipped_min_x, flipped_max_x, flipped_min_z, flipped_max_z)
                    } else {
                        (
                            rect.min.x.get::<meter>(),
                            rect.max.x.get::<meter>(),
                            rect.min.z.get::<meter>(),
                            rect.max.z.get::<meter>(),
                        )
                    };

                    json!({
                        "type": "rectangle",
                        "min_x": min_x,
                        "max_x": max_x,
                        "min_z": min_z,
                        "max_z": max_z
                    })
                }
                ZoneGeometry::Circle(circle) => {
                    let (center_x, center_z) = if viewer_team == Team::B {
                        (
                            field_width - circle.center.x.get::<meter>(),
                            field_length - circle.center.z.get::<meter>(),
                        )
                    } else {
                        (
                            circle.center.x.get::<meter>(),
                            circle.center.z.get::<meter>(),
                        )
                    };

                    json!({
                        "type": "circle",
                        "center_x": center_x,
                        "center_z": center_z,
                        "radius": circle.radius.get::<meter>()
                    })
                }
                ZoneGeometry::Arc(arc) => {
                    use uom::si::angle::degree;
                    let (center_x, center_z) = if viewer_team == Team::B {
                        (
                            field_width - arc.center.x.get::<meter>(),
                            field_length - arc.center.z.get::<meter>(),
                        )
                    } else {
                        (arc.center.x.get::<meter>(), arc.center.z.get::<meter>())
                    };

                    // For Team B, rotate arc angles by 180° so the arc opens in
                    // the same direction in the viewer's mirrored frame.
                    let (start_angle, end_angle) = if viewer_team == Team::B {
                        let start_deg = arc.start_angle.get::<degree>();
                        let end_deg = arc.end_angle.get::<degree>();
                        let span = end_deg - start_deg;
                        let mut rotated_start = start_deg + 180.0;
                        while rotated_start >= 180.0 {
                            rotated_start -= 360.0;
                        }
                        (rotated_start, rotated_start + span)
                    } else {
                        (
                            arc.start_angle.get::<degree>(),
                            arc.end_angle.get::<degree>(),
                        )
                    };

                    json!({
                        "type": "arc",
                        "center_x": center_x,
                        "center_z": center_z,
                        "radius": arc.radius.get::<meter>(),
                        "start_angle": start_angle,
                        "end_angle": end_angle
                    })
                }
                ZoneGeometry::Point(point) => {
                    let (x, z) = if viewer_team == Team::B {
                        (
                            field_width - point.position.x.get::<meter>(),
                            field_length - point.position.z.get::<meter>(),
                        )
                    } else {
                        (
                            point.position.x.get::<meter>(),
                            point.position.z.get::<meter>(),
                        )
                    };

                    json!({
                        "type": "point",
                        "x": x,
                        "z": z,
                        "tolerance": 0.5
                    })
                }
            };

            zones_map.insert(key, geometry_json);
        }

        serde_json::Value::Object(zones_map)
    }

    fn build_context(game: &Game, player_index: usize) -> Result<serde_json::Value, DecisionError> {
        let config = game.config();
        let state = game.state();

        if player_index >= config.players.len() {
            return Err(DecisionError::RuntimeError(format!(
                "Invalid player_index: {}",
                player_index
            )));
        }

        let player_def = &config.players[player_index];
        let player_state = &state.player_states[player_index];
        let player_team = player_def.team;

        let field_width = config.field.width().get::<meter>();
        let field_length = config.field.length().get::<meter>();
        let grid_dims = config.field.grid_dimensions();

        // Build regions map for the current player with exact boundaries
        let regions_json: serde_json::Map<String, serde_json::Value> = player_def
            .regions
            .iter()
            .map(|(name, region)| {
                // Get exact region boundaries from grid cells
                let (min_col, max_col) = (region.top_left.col, region.bottom_right.col);
                let (min_row, max_row) = (region.top_left.row, region.bottom_right.row);

                // Convert grid coordinates to meters
                // col → X (field width), row → Z (field length); square cells
                let cell_size = field_width / grid_dims.columns as f32;

                let min_x = (min_col - 1) as f32 * cell_size;
                let max_x = max_col as f32 * cell_size;
                let min_z = (min_row - 1) as f32 * cell_size;
                let max_z = max_row as f32 * cell_size;

                // Apply coordinate transformation if viewer is Team B
                let (final_min_x, final_max_x, final_min_z, final_max_z) = if player_team == Team::B
                {
                    let flipped_min_x = field_width - max_x;
                    let flipped_max_x = field_width - min_x;
                    let flipped_min_z = field_length - max_z;
                    let flipped_max_z = field_length - min_z;
                    (flipped_min_x, flipped_max_x, flipped_min_z, flipped_max_z)
                } else {
                    (min_x, max_x, min_z, max_z)
                };

                // display_notation: always in Team A (display) orientation, with team B's
                // own notation appended in parentheses when they differ, e.g. "R42 (M3)"
                let display_notation = if player_team == Team::B {
                    let team_notation = region
                        .flip_orientation(grid_dims)
                        .map(|r| r.to_grid_notation())
                        .unwrap_or_default();
                    format!("{} ({})", region.to_grid_notation(), team_notation)
                } else {
                    region.to_grid_notation()
                };

                let region_json = json!({
                    "min_x": final_min_x,
                    "max_x": final_max_x,
                    "min_z": final_min_z,
                    "max_z": final_max_z,
                    "display_notation": display_notation
                });

                (name.clone(), region_json)
            })
            .collect();

        let context = json!({
            "me": {
                "team": format!("{:?}", player_team),
                "number": player_def.number,
                "index": player_index,
                "position": Self::position_to_json(&player_state.position, player_team, field_width, field_length),
                "velocity": Self::velocity_to_json(&player_state.velocity, player_team),
                "regions": regions_json
            },
            "teammates": Self::build_team_positions(
                &config.players,
                &state.player_states,
                player_team,
                player_team,
                field_width,
                field_length
            ),
            "opponents": Self::build_team_positions(
                &config.players,
                &state.player_states,
                player_team.opposite(),
                player_team,
                field_width,
                field_length
            ),
            "ball": {
                "position": Self::position_to_json(&state.ball_state.position, player_team, field_width, field_length),
                "velocity": Self::velocity_to_json(&state.ball_state.velocity, player_team),
                "owner_index": state.ball_state.possessed_by,
                "owner_team": match crate::ball_control::ball_control_team(game) {
                    Some(team) => format!("{:?}", team),
                    None => "None".to_string(),
                }
            },
            "game": {
                "elapsed_time": state.elapsed_time,
                "stage": match &state.stage {
                    GameStage::Play => "play",
                    GameStage::Setup(_) => "setup",
                    GameStage::Restart(_) => "restart",
                },
                "stage_reason": match &state.stage {
                    GameStage::Play => serde_json::Value::Null,
                    GameStage::Setup(reason) | GameStage::Restart(reason) => {
                        serde_json::Value::String(reason.clone())
                    }
                },
                "restart_team": state.restart_team.map(|team| format!("{:?}", team)),
            }
        });

        Ok(context)
    }

    fn position_to_json(
        pos: &Point3D,
        viewer_team: Team,
        field_width: f32,
        field_length: f32,
    ) -> serde_json::Value {
        use crate::orientation::flip_point_orientation;

        let transformed_pos = if viewer_team == Team::B {
            // Use same parameter order as elsewhere in codebase
            flip_point_orientation(pos, field_width, field_length)
        } else {
            *pos
        };

        json!({
            "x": transformed_pos.x.get::<meter>(),
            "y": transformed_pos.y.get::<meter>(),
            "z": transformed_pos.z.get::<meter>()
        })
    }

    fn velocity_to_json(velocity: &Velocity3D, viewer_team: Team) -> serde_json::Value {
        let x = velocity.x.get::<meter_per_second>();
        let z = velocity.z.get::<meter_per_second>();
        let (x, z) = if viewer_team == Team::B {
            (-x, -z)
        } else {
            (x, z)
        };

        json!({ "x": x, "z": z })
    }

    fn build_team_positions(
        players: &[crate::game::PlayerDef],
        states: &[crate::game::PlayerState],
        team: Team,
        viewer_team: Team,
        field_width: f32,
        field_length: f32,
    ) -> serde_json::Value {
        json!(
            players
                .iter()
                .zip(states.iter())
                .enumerate()
                .filter(|(_, (def, _))| def.team == team)
                .map(|(idx, (def, state))| {
                    json!({
                        "index": idx,
                        "number": def.number,
                        "position": Self::position_to_json(&state.position, viewer_team, field_width, field_length),
                        "velocity": Self::velocity_to_json(&state.velocity, viewer_team)
                    })
                })
                .collect::<Vec<_>>()
        )
    }
}

impl DecisionMaker for ScriptedDecisionMaker {
    fn make_decision(
        &mut self,
        game: &Game,
        player_index: usize,
    ) -> Result<(Decision, Option<String>), DecisionError> {
        let context = Self::build_context(game, player_index)?;

        let decision_json = self
            .engine
            .make_decision(player_index, &context)
            .map_err(|e| DecisionError::RuntimeError(format!("Engine error: {}", e)))?;

        decision_parser::parse_decision(&decision_json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::Field;
    use crate::game::{
        BallDef, GameBuilder, GameConfig, PlayerDef, RefereeDef, REGION_START_POSITION,
    };
    use crate::region::GridCell;
    use crate::test_utils::deterministic_rng;
    use std::collections::HashMap;

    fn create_test_game_with_script(script: &str) -> Game {
        create_test_game_with_script_and_stage(script, crate::game::GameStage::Play)
    }

    fn create_test_game_with_script_and_stage(script: &str, stage: crate::game::GameStage) -> Game {
        let field = Field::from_meters(100.0, 60.0, 26, 44);
        let grid_dims = field.grid_dimensions();

        let start_region = grid_dims
            .create_region(
                GridCell::new(10, 10).unwrap(),
                GridCell::new(11, 11).unwrap(),
            )
            .unwrap();

        let config = GameConfig {
            field,
            players: vec![PlayerDef::new(
                Team::A,
                1,
                "Test Player".to_string(),
                script.to_string(),
                HashMap::from([(REGION_START_POSITION.to_string(), start_region)]),
            )],
            ball: BallDef::default(),
            referees: vec![RefereeDef::default()],
            team_a_id: "team_a".to_string(),
            team_b_id: "team_b".to_string(),
            team_a_display_name: "Team A".to_string(),
            team_b_display_name: "Team B".to_string(),
            scripting: crate::game::ScriptingConfig::empty(),
        };

        GameBuilder::new(config, deterministic_rng())
            .with_stage(stage)
            .build()
    }

    #[test]
    fn test_context_schema_exposes_full_field_set() {
        let field = Field::from_meters(100.0, 60.0, 26, 44);
        let grid_dims = field.grid_dimensions();
        let start_region = grid_dims
            .create_region(
                GridCell::new(10, 10).unwrap(),
                GridCell::new(11, 11).unwrap(),
            )
            .unwrap();

        let player = |team: Team, number: u32| {
            PlayerDef::new(
                team,
                number,
                format!("Player {number}"),
                "function make_decision() return {action='stop'} end".to_string(),
                HashMap::from([(REGION_START_POSITION.to_string(), start_region.clone())]),
            )
        };

        let config = GameConfig {
            field,
            players: vec![player(Team::A, 1), player(Team::A, 2), player(Team::B, 1)],
            ball: BallDef::default(),
            referees: vec![RefereeDef::default()],
            team_a_id: "team_a".to_string(),
            team_b_id: "team_b".to_string(),
            team_a_display_name: "Team A".to_string(),
            team_b_display_name: "Team B".to_string(),
            scripting: crate::game::ScriptingConfig::empty(),
        };
        let game = GameBuilder::new(config, deterministic_rng())
            .with_stage(crate::game::GameStage::Play)
            .build();

        let context = ScriptedDecisionMaker::build_context(&game, 0).unwrap();

        let keys = |value: &serde_json::Value| -> Vec<String> {
            let mut keys: Vec<String> = value.as_object().unwrap().keys().cloned().collect();
            keys.sort();
            keys
        };
        let numbers = |value: &serde_json::Value| -> Vec<u64> {
            value
                .as_array()
                .unwrap()
                .iter()
                .map(|entry| entry["number"].as_u64().unwrap())
                .collect()
        };

        assert_eq!(
            keys(&context),
            vec!["ball", "game", "me", "opponents", "teammates"]
        );

        let me = &context["me"];
        assert_eq!(
            keys(me),
            vec!["index", "number", "position", "regions", "team", "velocity"]
        );
        assert_eq!(keys(&me["position"]), vec!["x", "y", "z"]);
        assert_eq!(keys(&me["velocity"]), vec!["x", "z"]);

        for array in ["teammates", "opponents"] {
            let entries = context[array].as_array().unwrap();
            assert!(!entries.is_empty(), "{array} must not be empty");
            for entry in entries {
                assert_eq!(keys(entry), vec!["index", "number", "position", "velocity"]);
                assert_eq!(keys(&entry["position"]), vec!["x", "y", "z"]);
                assert_eq!(keys(&entry["velocity"]), vec!["x", "z"]);
            }
        }
        assert_eq!(numbers(&context["teammates"]), vec![1, 2]);
        assert_eq!(numbers(&context["opponents"]), vec![1]);

        let ball = &context["ball"];
        assert_eq!(
            keys(ball),
            vec!["owner_index", "owner_team", "position", "velocity"]
        );
        assert_eq!(keys(&ball["position"]), vec!["x", "y", "z"]);
        assert_eq!(keys(&ball["velocity"]), vec!["x", "z"]);

        assert_eq!(
            keys(&context["game"]),
            vec!["elapsed_time", "restart_team", "stage", "stage_reason"]
        );
    }

    #[test]
    fn test_scripted_decision_maker_executes_in_setup() {
        let game = create_test_game_with_script_and_stage(
            r#"
            function make_decision()
                return {action = "stop"}
            end
            "#,
            crate::game::GameStage::Setup("throw in".to_string()),
        );

        let mut maker = ScriptedDecisionMaker::new(&game).unwrap();
        let decision = maker.make_decision(&game, 0);

        assert!(
            decision.is_ok(),
            "Setup must execute scripts: {:?}",
            decision.err()
        );
        let (decision_value, _) = decision.unwrap();
        assert!(matches!(decision_value, Decision::Stop));
    }

    #[test]
    fn test_context_game_stage_and_restart_team() {
        // Play: stage "play", restart_team null
        let game = create_test_game_with_script_and_stage(
            "function make_decision() return {action='stop'} end",
            crate::game::GameStage::Play,
        );
        let context = ScriptedDecisionMaker::build_context(&game, 0).unwrap();
        let game_obj = context.get("game").unwrap();
        assert_eq!(game_obj.get("stage").and_then(|v| v.as_str()), Some("play"));
        assert!(game_obj.get("restart_team").unwrap().is_null());

        // Setup: stage "setup", restart_team "A"
        let mut game = create_test_game_with_script_and_stage(
            "function make_decision() return {action='stop'} end",
            crate::game::GameStage::Setup("throw in".to_string()),
        );
        game.state.restart_team = Some(Team::A);
        let context = ScriptedDecisionMaker::build_context(&game, 0).unwrap();
        let game_obj = context.get("game").unwrap();
        assert_eq!(
            game_obj.get("stage").and_then(|v| v.as_str()),
            Some("setup")
        );
        assert_eq!(
            game_obj.get("restart_team").and_then(|v| v.as_str()),
            Some("A")
        );

        // Setup: restart_team "B"
        game.state.restart_team = Some(Team::B);
        let context = ScriptedDecisionMaker::build_context(&game, 0).unwrap();
        let game_obj = context.get("game").unwrap();
        assert_eq!(
            game_obj.get("restart_team").and_then(|v| v.as_str()),
            Some("B")
        );
    }

    #[test]
    fn test_context_game_stage_restart() {
        let game = create_test_game_with_script_and_stage(
            "function make_decision() return {action='stop'} end",
            crate::game::GameStage::Restart("corner".to_string()),
        );
        let context = ScriptedDecisionMaker::build_context(&game, 0).unwrap();
        let game_obj = context.get("game").unwrap();
        assert_eq!(
            game_obj.get("stage").and_then(|v| v.as_str()),
            Some("restart")
        );
    }

    #[test]
    fn test_context_game_stage_reason() {
        let cases = [
            (crate::game::GameStage::Play, None),
            (
                crate::game::GameStage::Setup("corner".to_string()),
                Some("corner"),
            ),
            (
                crate::game::GameStage::Restart("corner".to_string()),
                Some("corner"),
            ),
        ];

        for (stage, expected) in cases {
            let game = create_test_game_with_script_and_stage(
                "function make_decision() return {action='stop'} end",
                stage.clone(),
            );
            let context = ScriptedDecisionMaker::build_context(&game, 0).unwrap();
            let reason = context.get("game").unwrap().get("stage_reason").unwrap();
            match expected {
                Some(reason_text) => {
                    assert_eq!(reason.as_str(), Some(reason_text), ": {:?}", stage)
                }
                None => assert!(reason.is_null(), ": {:?}", stage),
            }
        }
    }

    #[test]
    fn test_json_decision_maker_stop() {
        let game = create_test_game_with_script(
            r#"
            function make_decision()
                return {action = "stop"}
            end
            "#,
        );

        let mut maker = ScriptedDecisionMaker::new(&game).unwrap();
        let decision = maker.make_decision(&game, 0);

        assert!(decision.is_ok());
        let (decision_value, _) = decision.unwrap();
        assert!(matches!(decision_value, Decision::Stop));
    }

    #[test]
    fn test_json_decision_maker_kick() {
        let game = create_test_game_with_script(
            r#"
            function make_decision()
                return {
                    action = "kick",
                    target = {x = 50.0, z = 30.0},
                    speed = 17.0
                }
            end
            "#,
        );

        let mut maker = ScriptedDecisionMaker::new(&game).unwrap();
        let decision = maker.make_decision(&game, 0);

        assert!(decision.is_ok());
        let (decision_value, _) = decision.unwrap();
        match decision_value {
            Decision::Kick { target, speed } => {
                use uom::si::length::meter;
                assert!((target.x.get::<meter>() - 50.0).abs() < 0.01);
                assert!((target.z.get::<meter>() - 30.0).abs() < 0.01);
                assert!((speed - 17.0).abs() < 0.01);
            }
            _ => panic!("Expected Kick decision"),
        }
    }

    #[test]
    fn test_json_decision_maker_receives_context() {
        let game = create_test_game_with_script(
            r#"
            function make_decision()
                local my_number = context.me.number
                if my_number == 1 then
                    return {action = "stop"}
                else
                    return {
                        action = "run",
                        target_type = "cell",
                        target = "B2"
                    }
                end
            end
            "#,
        );

        let mut maker = ScriptedDecisionMaker::new(&game).unwrap();
        let decision = maker.make_decision(&game, 0);

        assert!(decision.is_ok());
        let (decision_value, _) = decision.unwrap();
        assert!(matches!(decision_value, Decision::Stop));
    }

    #[test]
    fn test_region_boundaries_team_a() {
        // Test that Team A receives correct region boundaries.
        // Contract: col → X (field width=60m), row → Z (field length=100m).
        let field = Field::from_meters(60.0, 100.0, 26, 44);
        let grid_dims = field.grid_dimensions();

        // Region: columns 10-12 → X axis, rows 20-22 → Z axis
        let start_region = grid_dims
            .create_region(
                GridCell::new(10, 20).unwrap(),
                GridCell::new(12, 22).unwrap(),
            )
            .unwrap();

        let script = r#"
            function make_decision()
                return {action = "stop"}
            end
        "#;

        let config = GameConfig {
            field,
            players: vec![PlayerDef::new(
                Team::A,
                1,
                "Test Player A".to_string(),
                script.to_string(),
                HashMap::from([(REGION_START_POSITION.to_string(), start_region)]),
            )],
            ball: BallDef::default(),
            referees: vec![RefereeDef::default()],
            team_a_id: "team_a".to_string(),
            team_b_id: "team_b".to_string(),
            team_a_display_name: "Team A".to_string(),
            team_b_display_name: "Team B".to_string(),
            scripting: crate::game::ScriptingConfig::empty(),
        };

        let game = GameBuilder::new(config, deterministic_rng()).build();

        // Build context and check region boundaries
        let context = ScriptedDecisionMaker::build_context(&game, 0).unwrap();
        let regions = context["me"]["regions"].as_object().unwrap();
        let start_pos = regions.get("start").unwrap();

        // Expected boundaries for Team A (no transformation):
        // cell_size = 60 / 26 = 2.307...
        // columns 10-12 → X from (10-1)*cell_size to 12*cell_size
        // rows 20-22    → Z from (20-1)*cell_size to 22*cell_size
        let cell_size = 60.0 / 26.0_f64;

        let expected_min_x = 9.0 * cell_size;
        let expected_max_x = 12.0 * cell_size;
        let expected_min_z = 19.0 * cell_size;
        let expected_max_z = 22.0 * cell_size;

        assert!(
            (start_pos["min_x"].as_f64().unwrap() - expected_min_x).abs() < 0.01,
            "Team A min_x: expected {}, got {}",
            expected_min_x,
            start_pos["min_x"]
        );
        assert!(
            (start_pos["max_x"].as_f64().unwrap() - expected_max_x).abs() < 0.01,
            "Team A max_x: expected {}, got {}",
            expected_max_x,
            start_pos["max_x"]
        );
        assert!(
            (start_pos["min_z"].as_f64().unwrap() - expected_min_z).abs() < 0.01,
            "Team A min_z: expected {}, got {}",
            expected_min_z,
            start_pos["min_z"]
        );
        assert!(
            (start_pos["max_z"].as_f64().unwrap() - expected_max_z).abs() < 0.01,
            "Team A max_z: expected {}, got {}",
            expected_max_z,
            start_pos["max_z"]
        );
    }

    #[test]
    fn test_region_boundaries_team_b() {
        // Test that Team B receives correctly flipped region boundaries.
        // Contract: col → X (field width=60m), row → Z (field length=100m).
        let field = Field::from_meters(60.0, 100.0, 26, 44);
        let grid_dims = field.grid_dimensions();

        // Region: columns 10-12 → X axis, rows 20-22 → Z axis
        let start_region = grid_dims
            .create_region(
                GridCell::new(10, 20).unwrap(),
                GridCell::new(12, 22).unwrap(),
            )
            .unwrap();

        let script = r#"
            function make_decision()
                return {action = "stop"}
            end
        "#;

        let config = GameConfig {
            field,
            players: vec![PlayerDef::new(
                Team::B,
                1,
                "Test Player B".to_string(),
                script.to_string(),
                HashMap::from([(REGION_START_POSITION.to_string(), start_region)]),
            )],
            ball: BallDef::default(),
            referees: vec![RefereeDef::default()],
            team_a_id: "team_a".to_string(),
            team_b_id: "team_b".to_string(),
            team_a_display_name: "Team A".to_string(),
            team_b_display_name: "Team B".to_string(),
            scripting: crate::game::ScriptingConfig::empty(),
        };

        let game = GameBuilder::new(config, deterministic_rng()).build();

        // Build context and check region boundaries
        let context = ScriptedDecisionMaker::build_context(&game, 0).unwrap();
        let regions = context["me"]["regions"].as_object().unwrap();
        let start_pos = regions.get("start").unwrap();

        // Pre-flip (Team A frame):
        // cell_size = 60 / 26
        // columns 10-12 → X: (9..12) * cell_size
        // rows 20-22    → Z: (19..22) * cell_size
        //
        // After flip (Team B): x' = field_width - x,  z' = field_length - z  (min/max swap)
        let cell_size = 60.0 / 26.0_f64;

        let orig_min_x = 9.0 * cell_size;
        let orig_max_x = 12.0 * cell_size;
        let orig_min_z = 19.0 * cell_size;
        let orig_max_z = 22.0 * cell_size;

        let expected_min_x = 60.0 - orig_max_x;
        let expected_max_x = 60.0 - orig_min_x;
        let expected_min_z = 100.0 - orig_max_z;
        let expected_max_z = 100.0 - orig_min_z;

        assert!(
            (start_pos["min_x"].as_f64().unwrap() - expected_min_x).abs() < 0.01,
            "Team B min_x: expected {}, got {}",
            expected_min_x,
            start_pos["min_x"]
        );
        assert!(
            (start_pos["max_x"].as_f64().unwrap() - expected_max_x).abs() < 0.01,
            "Team B max_x: expected {}, got {}",
            expected_max_x,
            start_pos["max_x"]
        );
        assert!(
            (start_pos["min_z"].as_f64().unwrap() - expected_min_z).abs() < 0.01,
            "Team B min_z: expected {}, got {}",
            expected_min_z,
            start_pos["min_z"]
        );
        assert!(
            (start_pos["max_z"].as_f64().unwrap() - expected_max_z).abs() < 0.01,
            "Team B max_z: expected {}, got {}",
            expected_max_z,
            start_pos["max_z"]
        );
    }

    /// build_context() region JSON must agree with Region::center() on which axis is X.
    /// Specifically, (min_x+max_x)/2 from the JSON must equal Region::center().x,
    /// and same for Z. This catches any divergence between the two computations.
    #[test]
    fn test_build_context_region_agrees_with_region_center() {
        use crate::field::Field;
        use uom::si::length::meter;

        let field = Field::from_meters(60.0, 101.538_46, 26, 44);
        let grid_dims = field.grid_dimensions();

        // Use an off-centre region so X/Z confusion is clearly detectable
        let start_region = grid_dims
            .create_region(
                GridCell::from_notation("B3").unwrap(),
                GridCell::from_notation("D5").unwrap(),
            )
            .unwrap();

        // Ground truth from Region::center()
        let center = start_region.center(grid_dims, field.width().get::<meter>());
        let expected_cx = center.x.get::<meter>();
        let expected_cz = center.z.get::<meter>();

        let script = r#"function make_decision() return {action="stop"} end"#;
        let config = GameConfig {
            field,
            players: vec![PlayerDef::new(
                Team::A,
                1,
                "tester".to_string(),
                script.to_string(),
                HashMap::from([(REGION_START_POSITION.to_string(), start_region)]),
            )],
            ball: BallDef::default(),
            referees: vec![RefereeDef::default()],
            team_a_id: "team_a".to_string(),
            team_b_id: "team_b".to_string(),
            team_a_display_name: "Team A".to_string(),
            team_b_display_name: "Team B".to_string(),
            scripting: crate::game::ScriptingConfig::empty(),
        };
        let game = GameBuilder::new(config, deterministic_rng()).build();

        let ctx = ScriptedDecisionMaker::build_context(&game, 0).unwrap();
        let sp = &ctx["me"]["regions"]["start"];

        let json_cx =
            ((sp["min_x"].as_f64().unwrap() + sp["max_x"].as_f64().unwrap()) / 2.0) as f32;
        let json_cz =
            ((sp["min_z"].as_f64().unwrap() + sp["max_z"].as_f64().unwrap()) / 2.0) as f32;

        assert!(
            (json_cx - expected_cx).abs() < 0.01,
            "build_context center_x={json_cx:.4} must equal Region::center().x={expected_cx:.4}"
        );
        assert!(
            (json_cz - expected_cz).abs() < 0.01,
            "build_context center_z={json_cz:.4} must equal Region::center().z={expected_cz:.4}"
        );
    }

    /// For Team B, the center of the flipped region from build_context must equal
    /// flip_point_orientation applied to Region::center().
    #[test]
    fn test_build_context_region_team_b_agrees_with_flipped_center() {
        use crate::field::Field;
        use crate::orientation::flip_point_orientation;
        use uom::si::length::meter;

        let field = Field::from_meters(60.0, 101.538_46, 26, 44);
        let grid_dims = field.grid_dimensions();
        let fw = field.width().get::<meter>();
        let fl = field.length().get::<meter>();

        let start_region = grid_dims
            .create_region(
                GridCell::from_notation("B3").unwrap(),
                GridCell::from_notation("D5").unwrap(),
            )
            .unwrap();

        // Ground truth: flip Region::center() the same way build_context does
        let center_a = start_region.center(grid_dims, fw);
        let center_b = flip_point_orientation(&center_a, fw, fl);
        let expected_cx = center_b.x.get::<meter>();
        let expected_cz = center_b.z.get::<meter>();

        let script = r#"function make_decision() return {action="stop"} end"#;
        let config = GameConfig {
            field,
            players: vec![PlayerDef::new(
                Team::B,
                1,
                "tester".to_string(),
                script.to_string(),
                HashMap::from([(REGION_START_POSITION.to_string(), start_region)]),
            )],
            ball: BallDef::default(),
            referees: vec![RefereeDef::default()],
            team_a_id: "team_a".to_string(),
            team_b_id: "team_b".to_string(),
            team_a_display_name: "Team A".to_string(),
            team_b_display_name: "Team B".to_string(),
            scripting: crate::game::ScriptingConfig::empty(),
        };
        let game = GameBuilder::new(config, deterministic_rng()).build();

        let ctx = ScriptedDecisionMaker::build_context(&game, 0).unwrap();
        let sp = &ctx["me"]["regions"]["start"];

        let json_cx =
            ((sp["min_x"].as_f64().unwrap() + sp["max_x"].as_f64().unwrap()) / 2.0) as f32;
        let json_cz =
            ((sp["min_z"].as_f64().unwrap() + sp["max_z"].as_f64().unwrap()) / 2.0) as f32;

        assert!(
            (json_cx - expected_cx).abs() < 0.01,
            "Team B build_context center_x={json_cx:.4} must equal flip(Region::center()).x={expected_cx:.4}"
        );
        assert!(
            (json_cz - expected_cz).abs() < 0.01,
            "Team B build_context center_z={json_cz:.4} must equal flip(Region::center()).z={expected_cz:.4}"
        );
    }

    #[test]
    fn test_zones_available_in_lua() {
        use crate::field::zones::{Rectangle, ZoneGeometry};
        use crate::field::{FieldBuilder, Zone};

        let field = FieldBuilder::from_meters(100.0, 60.0, 26, 44)
            .with_zone(Zone::new(
                "test_zone",
                Some(Team::A),
                ZoneGeometry::Rectangle(Rectangle::from_meters(0.0, 0.0, 20.0, 30.0)),
            ))
            .build();

        let grid_dims = field.grid_dimensions();
        let start_region = grid_dims
            .create_region(GridCell::new(1, 1).unwrap(), GridCell::new(2, 2).unwrap())
            .unwrap();

        let test_logic = r#"
            local zone = GAME_DATA.zones.test_zone_a
            if zone and zone.type == "rectangle" then
                return {
                    action = "stop",
                    has_zone = true,
                    zone_type = zone.type,
                    zone_min_x = zone.min_x,
                    zone_max_x = zone.max_x,
                    zone_min_z = zone.min_z,
                    zone_max_z = zone.max_z
                }
            end
            return {action = "stop", has_zone = false}
        "#;

        let script = format!("function make_decision() {} end", test_logic);

        let config = GameConfig {
            field,
            players: vec![PlayerDef::new(
                Team::A,
                1,
                "Test Player".to_string(),
                script,
                HashMap::from([(REGION_START_POSITION.to_string(), start_region)]),
            )],
            ball: BallDef::default(),
            referees: vec![RefereeDef::default()],
            team_a_id: "team_a".to_string(),
            team_b_id: "team_b".to_string(),
            team_a_display_name: "Team A".to_string(),
            team_b_display_name: "Team B".to_string(),
            scripting: crate::game::ScriptingConfig::empty(),
        };

        let game = GameBuilder::new(config, deterministic_rng())
            .with_stage(crate::game::GameStage::Play)
            .build();
        let mut maker = ScriptedDecisionMaker::new(&game).unwrap();
        let decision = maker.make_decision(&game, 0);

        assert!(decision.is_ok());

        // Verify zone data is accessible from Lua via GAME_DATA
        let config_json = ScriptedDecisionMaker::build_config(&game);
        let engine = ynwa_decisions::DecisionEngine::new(
            &config_json,
            &game.config().scripting.core_preamble,
            &game.config().scripting.stdlib_preamble,
        )
        .unwrap();

        let context = ScriptedDecisionMaker::build_context(&game, 0).unwrap();
        let decision_json = engine.make_decision(0, &context).unwrap();

        assert_eq!(
            decision_json.get("has_zone").and_then(|v| v.as_bool()),
            Some(true)
        );
        assert_eq!(
            decision_json.get("zone_type").and_then(|v| v.as_str()),
            Some("rectangle")
        );
        assert_eq!(
            decision_json.get("zone_min_x").and_then(|v| v.as_f64()),
            Some(0.0)
        );
        assert_eq!(
            decision_json.get("zone_max_x").and_then(|v| v.as_f64()),
            Some(20.0)
        );
        assert_eq!(
            decision_json.get("zone_min_z").and_then(|v| v.as_f64()),
            Some(0.0)
        );
        assert_eq!(
            decision_json.get("zone_max_z").and_then(|v| v.as_f64()),
            Some(30.0)
        );
    }

    #[test]
    fn test_zones_to_json_arc_team_b_rotates_and_normalizes() {
        use crate::field::zones::{Arc, Point3D, ZoneGeometry};
        use crate::field::{FieldBuilder, Zone};
        use uom::si::angle::degree;
        use uom::si::f32::{Angle, Length};
        use uom::si::length::meter;

        let field = FieldBuilder::from_meters(100.0, 60.0, 26, 44)
            .with_zone(Zone::new(
                "penalty_arc",
                Some(Team::A),
                ZoneGeometry::Arc(Arc::new(
                    Point3D::on_ground(50.0, 11.0),
                    Length::new::<meter>(9.15),
                    Angle::new::<degree>(34.0),
                    Angle::new::<degree>(146.0),
                )),
            ))
            .build();

        let json_a = ScriptedDecisionMaker::zones_to_json_for_team(&field, Team::A, 100.0, 60.0);
        let json_b = ScriptedDecisionMaker::zones_to_json_for_team(&field, Team::B, 100.0, 60.0);

        let arc_a = &json_a["penalty_arc_a"];
        assert_eq!(arc_a["start_angle"].as_f64().unwrap(), 34.0);
        assert_eq!(arc_a["end_angle"].as_f64().unwrap(), 146.0);

        let arc_b = &json_b["penalty_arc_a"];
        assert_eq!(arc_b["start_angle"].as_f64().unwrap(), -146.0);
        assert_eq!(arc_b["end_angle"].as_f64().unwrap(), -34.0);
    }

    #[test]
    fn test_zones_to_json_arc_wrap_and_team_a_passthrough() {
        use crate::field::zones::{Arc, Point3D, ZoneGeometry};
        use crate::field::{FieldBuilder, Zone};
        use uom::si::angle::degree;
        use uom::si::f32::{Angle, Length};
        use uom::si::length::meter;

        let field = FieldBuilder::from_meters(100.0, 60.0, 26, 44)
            .with_zone(Zone::new(
                "wrap_arc",
                Some(Team::A),
                ZoneGeometry::Arc(Arc::new(
                    Point3D::on_ground(50.0, 30.0),
                    Length::new::<meter>(9.15),
                    Angle::new::<degree>(90.0),
                    Angle::new::<degree>(180.0),
                )),
            ))
            .build();

        let json_a = ScriptedDecisionMaker::zones_to_json_for_team(&field, Team::A, 100.0, 60.0);
        let json_b = ScriptedDecisionMaker::zones_to_json_for_team(&field, Team::B, 100.0, 60.0);

        assert_eq!(json_a["wrap_arc_a"]["start_angle"].as_f64().unwrap(), 90.0);
        assert_eq!(json_a["wrap_arc_a"]["end_angle"].as_f64().unwrap(), 180.0);

        assert_eq!(json_b["wrap_arc_a"]["start_angle"].as_f64().unwrap(), -90.0);
        assert_eq!(json_b["wrap_arc_a"]["end_angle"].as_f64().unwrap(), 0.0);
    }

    #[test]
    fn test_zones_to_json_arc_team_b_opens_toward_field_center() {
        use crate::field::zones::{Arc, ZoneGeometry};
        use crate::field::{FieldBuilder, Zone};
        use std::f32::consts::PI;

        // Regulation football dimensions; mirrors ynwa-football's field geometry.
        let width = 68.0_f32;
        let length = 104.615_38_f32;
        let penalty_area_length = 18.307_69_f32;
        let penalty_spot_distance = 11.0_f32;
        let penalty_arc_radius = 9.15_f32;

        let dz = penalty_area_length - penalty_spot_distance;
        let dx = (penalty_arc_radius * penalty_arc_radius - dz * dz).sqrt();
        let penalty_start_rad = (-dz).atan2(-dx);
        let penalty_end_rad = (-dz).atan2(dx);

        let field = FieldBuilder::from_meters(width, length, 26, 40)
            .with_zone(Zone::new(
                "penalty_arc",
                Some(Team::B),
                ZoneGeometry::Arc(Arc::from_radians(
                    width / 2.0,
                    length - penalty_spot_distance,
                    penalty_arc_radius,
                    penalty_start_rad,
                    penalty_end_rad,
                )),
            ))
            .with_zone(Zone::new(
                "corner_arc_bottom",
                Some(Team::A),
                ZoneGeometry::Arc(Arc::from_radians(0.0, 0.0, 1.0, 0.0, PI / 2.0)),
            ))
            .build();

        let json = ScriptedDecisionMaker::zones_to_json_for_team(&field, Team::B, width, length);

        // Team B's own penalty arc opens toward the field center (midpoint ≈ +90°).
        let penalty = &json["penalty_arc_b"];
        let start = penalty["start_angle"].as_f64().unwrap();
        let end = penalty["end_angle"].as_f64().unwrap();
        assert!((start - f64::from(penalty_start_rad.to_degrees()) - 180.0).abs() < 0.01);
        assert!((end - f64::from(penalty_end_rad.to_degrees()) - 180.0).abs() < 0.01);
        assert!(
            start < 90.0 && 90.0 < end,
            "penalty_arc_b must straddle 90°, got {start}..{end}"
        );

        // A Team A corner arc viewed by Team B opens into the field (third quadrant).
        let corner = &json["corner_arc_bottom_a"];
        let start = corner["start_angle"].as_f64().unwrap();
        let end = corner["end_angle"].as_f64().unwrap();
        assert!(
            (start + 180.0).abs() < 0.01,
            "expected start -180, got {start}"
        );
        assert!((end + 90.0).abs() < 0.01, "expected end -90, got {end}");
    }

    #[test]
    fn test_ball_owner_team_in_context() {
        use crate::team::Team;

        let field = Field::from_meters(100.0, 60.0, 26, 44);
        let grid_dims = field.grid_dimensions();

        let start_region = grid_dims
            .create_region(
                GridCell::new(13, 22).unwrap(),
                GridCell::new(13, 22).unwrap(),
            )
            .unwrap();

        // Script that returns ball owner_team
        let script = r#"
            function make_decision()
                return {
                    action = "stop",
                    owner_team = context.ball.owner_team
                }
            end
        "#
        .to_string();

        let player = |team: Team, number: u32| {
            PlayerDef::new(
                team,
                number,
                format!("Player {team:?} {number}"),
                script.clone(),
                HashMap::from([(REGION_START_POSITION.to_string(), start_region.clone())]),
            )
        };

        let config = GameConfig {
            field,
            players: vec![player(Team::A, 1), player(Team::A, 2), player(Team::B, 1)],
            ball: BallDef::default(),
            referees: vec![RefereeDef::default()],
            team_a_id: "team_a".to_string(),
            team_b_id: "team_b".to_string(),
            team_a_display_name: "Team A".to_string(),
            team_b_display_name: "Team B".to_string(),
            scripting: crate::game::ScriptingConfig::empty(),
        };

        let mut game = GameBuilder::new(config, deterministic_rng())
            .with_stage(crate::game::GameStage::Play)
            .build();

        let assert_owner_team = |game: &Game, expected: &str| {
            let context = ScriptedDecisionMaker::build_context(game, 0).unwrap();
            let owner_team_value = context
                .get("ball")
                .and_then(|b| b.get("owner_team"))
                .and_then(|v| v.as_str());
            assert_eq!(owner_team_value, Some(expected));
        };

        game.state.player_states[0].position = Point3D::from_meters(30.0, 0.0, 30.0);
        game.state.player_states[1].position = Point3D::from_meters(30.0, 0.0, 40.0);
        game.state.player_states[2].position = Point3D::from_meters(10.0, 0.0, 10.0);
        game.state.ball_state.position = Point3D::from_meters(30.0, 0.0, 30.0);

        // Possessed ball reports the owner's team.
        game.state.ball_state.velocity = Velocity3D::zero();
        game.state.ball_state.possessed_by = Some(0);
        game.state.ball_state.last_possessing_team = Some(Team::A);
        assert_owner_team(&game, "A");

        game.state.ball_state.possessed_by = Some(2);
        game.state.ball_state.last_possessing_team = Some(Team::B);
        assert_owner_team(&game, "B");

        // Moving free ball with a teammate ahead inside the forward sector.
        game.state.ball_state.possessed_by = None;
        game.state.ball_state.last_possessing_team = Some(Team::A);
        game.state.ball_state.velocity = Velocity3D::from_meters_per_second(0.0, 0.0, 10.0);
        assert_owner_team(&game, "A");

        // Stopped free ball keeps no controlling team even with a teammate ahead.
        game.state.ball_state.velocity = Velocity3D::zero();
        assert_owner_team(&game, "None");

        // Moving free ball with an empty forward sector.
        game.state.ball_state.velocity = Velocity3D::from_meters_per_second(0.0, 0.0, 10.0);
        game.state.player_states[1].position = Point3D::from_meters(30.0, 0.0, 20.0);
        assert_owner_team(&game, "None");
    }

    #[test]
    fn test_game_data_field_dimensions_in_static_data() {
        // Deliberately unusual dimensions to avoid accidental match with any defaults
        let field = Field::from_meters(47.0, 83.0, 47, 83);
        let grid_dims = field.grid_dimensions();
        let start_region = grid_dims
            .create_region(GridCell::new(1, 1).unwrap(), GridCell::new(2, 2).unwrap())
            .unwrap();

        let config = GameConfig {
            field,
            players: vec![PlayerDef::new(
                Team::A,
                1,
                "Test Player".to_string(),
                "function make_decision() return {action='stop'} end".to_string(),
                HashMap::from([(REGION_START_POSITION.to_string(), start_region)]),
            )],
            ball: BallDef::default(),
            referees: vec![RefereeDef::default()],
            team_a_id: "team_a".to_string(),
            team_b_id: "team_b".to_string(),
            team_a_display_name: "Team A".to_string(),
            team_b_display_name: "Team B".to_string(),
            scripting: crate::game::ScriptingConfig::empty(),
        };

        let game = GameBuilder::new(config, deterministic_rng())
            .with_stage(crate::game::GameStage::Play)
            .build();
        let config_json = ScriptedDecisionMaker::build_config(&game);

        let field_data = config_json
            .get("players")
            .and_then(|p| p.get(0))
            .and_then(|p| p.get("static_data"))
            .and_then(|sd| sd.get("field"))
            .expect("players[0].static_data.field must exist");

        assert!(
            (field_data["width"].as_f64().unwrap() - 47.0).abs() < 0.01,
            "GAME_DATA.field.width should be field width (X axis)"
        );
        assert!(
            (field_data["length"].as_f64().unwrap() - 83.0).abs() < 0.01,
            "GAME_DATA.field.length should be field length (Z axis)"
        );
    }

    #[test]
    fn test_game_data_field_accessible_from_lua() {
        let game = create_test_game_with_script(
            r#"
            function make_decision()
                return {
                    action = "stop",
                    field_width = GAME_DATA.field.width,
                    field_length = GAME_DATA.field.length
                }
            end
            "#,
        );

        let config_json = ScriptedDecisionMaker::build_config(&game);
        let engine = ynwa_decisions::DecisionEngine::new(
            &config_json,
            &game.config().scripting.core_preamble,
            &game.config().scripting.stdlib_preamble,
        )
        .unwrap();

        let context = ScriptedDecisionMaker::build_context(&game, 0).unwrap();
        let result = engine.make_decision(0, &context).unwrap();

        // Field was created with from_meters(100.0, 60.0, 26, 44) in create_test_game_with_script
        assert!(
            (result["field_width"].as_f64().unwrap() - 100.0).abs() < 0.01,
            "Lua GAME_DATA.field.width should match field width"
        );
        assert!(
            (result["field_length"].as_f64().unwrap() - 60.0).abs() < 0.01,
            "Lua GAME_DATA.field.length should match field length"
        );
    }

    fn create_velocity_test_game() -> Game {
        let field = Field::from_meters(100.0, 60.0, 26, 44);
        let grid_dims = field.grid_dimensions();
        let start_region = grid_dims
            .create_region(GridCell::new(1, 1).unwrap(), GridCell::new(2, 2).unwrap())
            .unwrap();
        let script = "function make_decision() return {action='stop'} end";
        let make = |team, number, name: &str| {
            PlayerDef::new(
                team,
                number,
                name.to_string(),
                script.to_string(),
                HashMap::from([(REGION_START_POSITION.to_string(), start_region.clone())]),
            )
        };

        let config = GameConfig {
            field,
            players: vec![
                make(Team::A, 1, "A1"),
                make(Team::A, 2, "A2"),
                make(Team::B, 1, "B1"),
                make(Team::B, 2, "B2"),
            ],
            ball: BallDef::default(),
            referees: vec![RefereeDef::default()],
            team_a_id: "team_a".to_string(),
            team_b_id: "team_b".to_string(),
            team_a_display_name: "Team A".to_string(),
            team_b_display_name: "Team B".to_string(),
            scripting: crate::game::ScriptingConfig::empty(),
        };

        let mut game = GameBuilder::new(config, deterministic_rng())
            .with_stage(crate::game::GameStage::Play)
            .build();

        let velocities = [(1.0, 2.0), (3.0, 4.0), (5.0, 6.0), (7.0, 8.0)];
        for (state, (x, z)) in game.state.player_states.iter_mut().zip(velocities) {
            state.velocity = Velocity3D::from_meters_per_second(x, 0.0, z);
        }
        game.state.ball_state.velocity = Velocity3D::from_meters_per_second(9.0, 0.0, -10.0);

        game
    }

    fn assert_velocity(value: &serde_json::Value, expected_x: f32, expected_z: f32) {
        let x = value["x"].as_f64().unwrap() as f32;
        let z = value["z"].as_f64().unwrap() as f32;
        assert!(
            (x - expected_x).abs() < 0.01 && (z - expected_z).abs() < 0.01,
            "expected velocity ({expected_x}, {expected_z}), got ({x}, {z})"
        );
    }

    fn player_entry(entries: &serde_json::Value, number: u32) -> &serde_json::Value {
        entries
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry["number"].as_u64() == Some(number as u64))
            .unwrap_or_else(|| panic!("player {number} missing from context"))
    }

    #[test]
    fn test_context_velocity_in_team_orientation() {
        let game = create_velocity_test_game();

        // Team A context: velocities in display orientation.
        let ctx_a = ScriptedDecisionMaker::build_context(&game, 0).unwrap();
        assert_velocity(&ctx_a["me"]["velocity"], 1.0, 2.0);
        assert_velocity(&player_entry(&ctx_a["teammates"], 2)["velocity"], 3.0, 4.0);
        assert_velocity(&player_entry(&ctx_a["opponents"], 1)["velocity"], 5.0, 6.0);
        assert_velocity(&player_entry(&ctx_a["opponents"], 2)["velocity"], 7.0, 8.0);
        assert_velocity(&ctx_a["ball"]["velocity"], 9.0, -10.0);

        // Team B context: both velocity components are negated.
        let ctx_b = ScriptedDecisionMaker::build_context(&game, 2).unwrap();
        assert_velocity(&ctx_b["me"]["velocity"], -5.0, -6.0);
        assert_velocity(
            &player_entry(&ctx_b["teammates"], 2)["velocity"],
            -7.0,
            -8.0,
        );
        assert_velocity(
            &player_entry(&ctx_b["opponents"], 1)["velocity"],
            -1.0,
            -2.0,
        );
        assert_velocity(
            &player_entry(&ctx_b["opponents"], 2)["velocity"],
            -3.0,
            -4.0,
        );
        assert_velocity(&ctx_b["ball"]["velocity"], -9.0, 10.0);
    }

    #[test]
    fn test_game_data_physics_matches_engine_constants() {
        let game = create_velocity_test_game();
        let config_json = ScriptedDecisionMaker::build_config(&game);
        let static_data = &config_json["players"][0]["static_data"];
        let physics = &static_data["physics"];

        assert_eq!(
            physics["max_kick_speed"].as_f64(),
            Some(MAX_KICK_SPEED as f64)
        );
        assert_eq!(
            physics["max_player_speed"].as_f64(),
            Some(MAX_SPEED_METERS_PER_SECOND as f64)
        );
        assert_eq!(
            physics["avg_player_speed"].as_f64(),
            Some(AVG_SPEED_METERS_PER_SECOND as f64)
        );
        assert_eq!(
            physics["ball_friction"].as_f64(),
            Some(BALL_FRICTION_DECELERATION as f64)
        );
    }

    #[test]
    fn test_game_data_exposes_no_player_stats() {
        let game = create_velocity_test_game();
        let config_json = ScriptedDecisionMaker::build_config(&game);
        let static_data = config_json["players"][0]["static_data"]
            .as_object()
            .unwrap();

        for stat in [
            "speed_rate",
            "shot_power",
            "shot_accuracy",
            "tackle_rate",
            "reaction_rate",
        ] {
            assert!(
                !static_data.contains_key(stat),
                "{stat} must not be exposed"
            );
        }

        let physics = static_data["physics"].as_object().unwrap();
        let mut keys: Vec<&String> = physics.keys().collect();
        keys.sort();
        assert_eq!(
            keys,
            [
                "avg_player_speed",
                "ball_friction",
                "max_kick_speed",
                "max_player_speed"
            ]
        );
    }
}
