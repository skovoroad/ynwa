// Integration test: a full 11x7 FootballScript team assembled by ynwa-fs-compiler
// runs end-to-end in the real Lua VM (core.lua + stdlib.lua) via make_decision().

use std::collections::HashMap;

use ynwa_core::game::{
    BallDef, Game, GameBuilder, GameConfig, GameStage, PlayerDef, RefereeDef, ScriptingConfig,
    REGION_START_POSITION,
};
use ynwa_core::region::GridCell;
use ynwa_core::systems::decision::{DecisionMaker, ScriptedDecisionMaker};
use ynwa_core::team::Team;
use ynwa_fs_compiler::registry::StdlibRegistry;
use ynwa_fs_compiler::sema::{AnalysisConfig, GridDimensions};
use ynwa_fs_compiler::team::{assemble_team, PlayerSource, TeamSource};
use ynwa_script_tests::deterministic_rng;

fn config() -> AnalysisConfig {
    AnalysisConfig {
        registry: StdlibRegistry::builtin(),
        grid: GridDimensions {
            columns: 26,
            rows: 40,
        },
    }
}

fn load_workspace(rel: &str) -> String {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set");
    let workspace_root = std::path::Path::new(&manifest_dir)
        .parent()
        .expect("workspace root");
    std::fs::read_to_string(workspace_root.join(rel))
        .unwrap_or_else(|e| panic!("Failed to load {rel}: {e}"))
}

/// One handler body per `HandlerKind::ALL` entry (in `HandlerKind::ALL` order).
fn handler_bodies() -> [&'static str; 7] {
    [
        "decision: stop because label",
        "decision: stop because \"ball_is_free\"",
        "decision: stop because \"team_has_ball\"",
        "decision: stop because \"opponent_has_ball\"",
        "decision: stop because \"team_has_set_piece\"",
        "decision: stop because \"opponent_has_set_piece\"",
        "decision: stop because \"i_have_set_piece\"",
    ]
}

fn assemble_compiled_team() -> (String, Vec<String>) {
    let bodies = handler_bodies();
    let players: Vec<PlayerSource> = (1..=11)
        .map(|number| PlayerSource::new(number, |kind| bodies[kind.index()].to_string()))
        .collect();
    let source = TeamSource {
        preamble: "let label = \"compiled\"\n".to_string(),
        players,
    };

    let (compiled, warnings) = assemble_team(&source, &config()).expect("team must assemble");
    assert!(warnings.is_empty(), "unexpected warnings: {warnings:?}");
    (
        compiled.preamble_lua,
        compiled
            .player_scripts
            .into_iter()
            .map(|player| player.script)
            .collect(),
    )
}

fn build_game(preamble_lua: &str, player_scripts: &[String]) -> Game {
    let field = ynwa_football::field_builder::create_football_field();
    let grid_dims = field.grid_dimensions();
    let start_region = grid_dims
        .create_region(
            GridCell::new(10, 10).unwrap(),
            GridCell::new(11, 11).unwrap(),
        )
        .unwrap();

    let mut players: Vec<PlayerDef> = player_scripts
        .iter()
        .enumerate()
        .map(|(idx, script)| {
            PlayerDef::new(
                Team::A,
                (idx + 1) as u32,
                format!("Player {}", idx + 1),
                script.clone(),
                HashMap::from([(REGION_START_POSITION.to_string(), start_region.clone())]),
            )
        })
        .collect();

    players.push(PlayerDef::new(
        Team::B,
        1,
        "Opponent".to_string(),
        "function make_decision() return {action = 'stop'} end".to_string(),
        HashMap::from([(REGION_START_POSITION.to_string(), start_region)]),
    ));

    let config = GameConfig {
        field,
        players,
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: ScriptingConfig {
            core_preamble: load_workspace("ynwa-scripts/preambles/core.lua"),
            stdlib_preamble: load_workspace("ynwa-scripts/preambles/stdlib.lua"),
            team_a_preamble: preamble_lua.to_string(),
            team_b_preamble: String::new(),
        },
    };

    GameBuilder::new(config, deterministic_rng())
        .with_stage(GameStage::Play)
        .build()
}

#[test]
fn assembled_team_executes_all_handlers_in_the_lua_vm() {
    let (preamble_lua, player_scripts) = assemble_compiled_team();
    let mut game = build_game(&preamble_lua, &player_scripts);
    let mut maker = ScriptedDecisionMaker::new(&game).expect("decision maker");

    let decide = |game: &Game, maker: &mut ScriptedDecisionMaker| {
        maker
            .make_decision(game, 0)
            .expect("compiled handler must execute without a Lua error")
    };

    game.state.ball_state.possessed_by = Some(0);
    game.state.ball_state.last_possessing_team = Some(Team::A);
    let (_, reason) = decide(&game, &mut maker);
    assert_eq!(reason.as_deref(), Some("compiled"));

    game.state.ball_state.possessed_by = Some(1);
    let (_, reason) = decide(&game, &mut maker);
    assert_eq!(reason.as_deref(), Some("team_has_ball"));

    game.state.ball_state.possessed_by = Some(11);
    let (_, reason) = decide(&game, &mut maker);
    assert_eq!(reason.as_deref(), Some("opponent_has_ball"));

    game.state.ball_state.possessed_by = None;
    game.state.ball_state.last_possessing_team = None;
    let (_, reason) = decide(&game, &mut maker);
    assert_eq!(reason.as_deref(), Some("ball_is_free"));

    game.state.stage = GameStage::Setup("throw in".to_string());
    game.state.restart_team = Some(Team::A);
    let (_, reason) = decide(&game, &mut maker);
    assert_eq!(reason.as_deref(), Some("team_has_set_piece"));

    game.state.restart_team = Some(Team::B);
    let (_, reason) = decide(&game, &mut maker);
    assert_eq!(reason.as_deref(), Some("opponent_has_set_piece"));

    game.state.stage = GameStage::Restart("corner".to_string());
    let (_, reason) = decide(&game, &mut maker);
    assert_eq!(reason.as_deref(), Some("i_have_set_piece"));
}
