// Test helpers for script testing
// This module is used by integration tests

use std::collections::HashMap;
use ynwa_core::field::Field;
use ynwa_core::game::{
    BallDef, Game, GameBuilder, GameConfig, GameStage, PlayerDef, RefereeDef,
    TACTICAL_POSITION_BASIC,
};
use ynwa_core::region::GridCell;
use ynwa_core::team::Team;

pub fn tactical_positions(basic: GridCell) -> HashMap<String, GridCell> {
    HashMap::from([(TACTICAL_POSITION_BASIC.to_string(), basic)])
}

/// Deterministic RNG for tests: temperature 0 (no variation), fixed seed.
pub fn deterministic_rng() -> Box<dyn ynwa_core::rng::RngManager> {
    Box::new(ynwa_core::rng::DefaultRngManager::new(
        ynwa_core::rng::RngConfig::new(0.0, Some(42)),
    ))
}

/// Sets `DecisionState::Requested` for all players, bypassing PlayerReactionSystem timing logic.
pub fn request_decisions_for_all(game: &mut ynwa_core::game::Game) {
    for state in game.state.player_states.iter_mut() {
        state.decision = ynwa_core::game::DecisionState::Requested;
    }
}

/// Load a test script from ynwa-script-tests/fixtures/
pub fn load_test_script(name: &str) -> String {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set");
    let script_path = std::path::Path::new(&manifest_dir).join(format!("fixtures/{}", name));
    std::fs::read_to_string(&script_path)
        .unwrap_or_else(|e| panic!("Failed to load test script {}: {}", name, e))
}

/// Create a test game with preambles loaded
pub fn create_test_game_with_preambles(script: &str) -> Game {
    create_test_game_with_preambles_and_stage(script, GameStage::Play)
}

/// Create a test game with preambles loaded and specific stage
pub fn create_test_game_with_preambles_and_stage(script: &str, stage: GameStage) -> Game {
    let field = Field::from_meters(100.0, 60.0, 26, 44);
    let start_cell = GridCell::new(10, 10).unwrap();

    // Load preambles from files (CARGO_MANIFEST_DIR points to ynwa-script-tests)
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set");
    let workspace_root = std::path::Path::new(&manifest_dir)
        .parent()
        .expect("Failed to get workspace root");
    let core_path = workspace_root.join("ynwa-scripts/preambles/core.lua");
    let stdlib_path = workspace_root.join("ynwa-scripts/preambles/stdlib.lua");

    let core_preamble = std::fs::read_to_string(&core_path)
        .unwrap_or_else(|e| panic!("Failed to load core preamble from {:?}: {}", core_path, e));
    let stdlib_preamble = std::fs::read_to_string(&stdlib_path).unwrap_or_else(|e| {
        panic!(
            "Failed to load stdlib preamble from {:?}: {}",
            stdlib_path, e
        )
    });

    let config = GameConfig {
        field,
        players: vec![PlayerDef::new(
            Team::A,
            1,
            "Test Player".to_string(),
            script.to_string(),
            tactical_positions(start_cell),
        )],
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: ynwa_core::game::ScriptingConfig {
            core_preamble,
            stdlib_preamble,
            team_a_preamble: String::new(),
            team_b_preamble: String::new(),
        },
    };

    GameBuilder::new(config, deterministic_rng())
        .with_stage(stage)
        .build()
}

/// Create a test game with core, stdlib, and team A preambles loaded, at a specific stage
pub fn create_test_game_with_full_preambles_and_stage(script: &str, stage: GameStage) -> Game {
    let field = Field::from_meters(100.0, 60.0, 26, 44);
    let start_cell = GridCell::new(10, 10).unwrap();

    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set");
    let workspace_root = std::path::Path::new(&manifest_dir)
        .parent()
        .expect("Failed to get workspace root");
    let core_path = workspace_root.join("ynwa-scripts/preambles/core.lua");
    let stdlib_path = workspace_root.join("ynwa-scripts/preambles/stdlib.lua");
    let team_a_path = workspace_root.join("ynwa-script-tests/fixtures/team_a.lua");

    let core_preamble = std::fs::read_to_string(&core_path)
        .unwrap_or_else(|e| panic!("Failed to load core preamble: {}", e));
    let stdlib_preamble = std::fs::read_to_string(&stdlib_path)
        .unwrap_or_else(|e| panic!("Failed to load stdlib preamble: {}", e));
    let team_a_preamble = std::fs::read_to_string(&team_a_path)
        .unwrap_or_else(|e| panic!("Failed to load team_a preamble: {}", e));

    let config = GameConfig {
        field,
        players: vec![PlayerDef::new(
            Team::A,
            1,
            "Test Player".to_string(),
            script.to_string(),
            tactical_positions(start_cell),
        )],
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: ynwa_core::game::ScriptingConfig {
            core_preamble,
            stdlib_preamble,
            team_a_preamble,
            team_b_preamble: String::new(),
        },
    };

    GameBuilder::new(config, deterministic_rng())
        .with_stage(stage)
        .build()
}

/// Create a Setup-stage test game for set-piece dispatch: a single player of `team` with
/// "basic", "attack", and "defence" tactical positions, and core + stdlib + both team preambles
/// loaded.
pub fn create_test_game_for_set_piece_dispatch(team: Team, script: &str) -> Game {
    let field = Field::from_meters(100.0, 60.0, 26, 44);
    let basic_cell = GridCell::new(10, 10).unwrap();
    let attack_cell = GridCell::new(20, 30).unwrap();
    let defence_cell = GridCell::new(2, 10).unwrap();

    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set");
    let workspace_root = std::path::Path::new(&manifest_dir)
        .parent()
        .expect("Failed to get workspace root");

    let load = |rel: &str| -> String {
        std::fs::read_to_string(workspace_root.join(rel))
            .unwrap_or_else(|e| panic!("Failed to load {}: {}", rel, e))
    };

    let positions = HashMap::from([
        (TACTICAL_POSITION_BASIC.to_string(), basic_cell),
        ("attack".to_string(), attack_cell),
        ("defence".to_string(), defence_cell),
    ]);

    let config = GameConfig {
        field,
        players: vec![PlayerDef::new(
            team,
            1,
            "Test Player".to_string(),
            script.to_string(),
            positions,
        )],
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: ynwa_core::game::ScriptingConfig {
            core_preamble: load("ynwa-scripts/preambles/core.lua"),
            stdlib_preamble: load("ynwa-scripts/preambles/stdlib.lua"),
            team_a_preamble: load("ynwa-script-tests/fixtures/team_a.lua"),
            team_b_preamble: load("ynwa-script-tests/fixtures/team_b.lua"),
        },
    };

    GameBuilder::new(config, deterministic_rng())
        .with_stage(GameStage::Setup("throw in".to_string()))
        .build()
}

/// Create a test game using a full football field (with all zones including goals)
/// and core + stdlib preambles. Required for tests that access GAME_DATA.zones.goal_*.
pub fn create_test_game_football_field_with_preambles(script: &str) -> Game {
    let field = ynwa_football::field_builder::create_football_field();
    let start_cell = GridCell::new(10, 10).unwrap();

    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set");
    let workspace_root = std::path::Path::new(&manifest_dir)
        .parent()
        .expect("Failed to get workspace root");
    let core_path = workspace_root.join("ynwa-scripts/preambles/core.lua");
    let stdlib_path = workspace_root.join("ynwa-scripts/preambles/stdlib.lua");

    let core_preamble = std::fs::read_to_string(&core_path)
        .unwrap_or_else(|e| panic!("Failed to load core preamble: {}", e));
    let stdlib_preamble = std::fs::read_to_string(&stdlib_path)
        .unwrap_or_else(|e| panic!("Failed to load stdlib preamble: {}", e));

    let config = GameConfig {
        field,
        players: vec![PlayerDef::new(
            Team::A,
            1,
            "Test Player".to_string(),
            script.to_string(),
            tactical_positions(start_cell),
        )],
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: ynwa_core::game::ScriptingConfig {
            core_preamble,
            stdlib_preamble,
            team_a_preamble: String::new(),
            team_b_preamble: String::new(),
        },
    };

    GameBuilder::new(config, deterministic_rng())
        .with_stage(GameStage::Play)
        .build()
}

/// Create a test game with core, stdlib, and both team preambles loaded,
/// using a football field with goals. Players are provided by the caller.
pub fn create_test_game_with_all_preambles(players: Vec<PlayerDef>) -> Game {
    create_test_game_with_all_preambles_and_stage(players, GameStage::Play)
}

/// Create a test game with core, stdlib, and both team preambles loaded,
/// using a football field with goals and a specific stage.
pub fn create_test_game_with_all_preambles_and_stage(
    players: Vec<PlayerDef>,
    stage: GameStage,
) -> Game {
    let field = ynwa_football::field_builder::create_football_field();

    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set");
    let workspace_root = std::path::Path::new(&manifest_dir)
        .parent()
        .expect("Failed to get workspace root");

    let load = |rel: &str| -> String {
        std::fs::read_to_string(workspace_root.join(rel))
            .unwrap_or_else(|e| panic!("Failed to load {}: {}", rel, e))
    };

    let config = GameConfig {
        field,
        players,
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: ynwa_core::game::ScriptingConfig {
            core_preamble: load("ynwa-scripts/preambles/core.lua"),
            stdlib_preamble: load("ynwa-scripts/preambles/stdlib.lua"),
            team_a_preamble: load("ynwa-script-tests/fixtures/team_a.lua"),
            team_b_preamble: load("ynwa-script-tests/fixtures/team_b.lua"),
        },
    };

    GameBuilder::new(config, deterministic_rng())
        .with_stage(stage)
        .build()
}
