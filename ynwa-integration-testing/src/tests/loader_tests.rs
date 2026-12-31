use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

use super::*;
use crate::dto::JournalMatchDto;
use ynwa_core::field::Field;
use ynwa_core::game::{
    BallDef, GameBuilder, PlayerDef, RefereeDef, ScriptingConfig, TACTICAL_POSITION_BASIC,
};
use ynwa_core::region::GridCell;
use ynwa_core::{Point3D, Score, Velocity3D};

/// Minimal `Game` with the given `{team, number}` players, used to test resolution and state spec
/// conversion without touching the filesystem.
fn test_game(players: &[(Team, u32)]) -> Game {
    let field = Field::from_meters(68.0, 104.615_38, 26, 40);
    let defs = players
        .iter()
        .map(|&(team, number)| {
            PlayerDef::new(
                team,
                number,
                format!("Player {team:?}{number}"),
                String::new(),
                HashMap::from([(
                    TACTICAL_POSITION_BASIC.to_string(),
                    GridCell::new(1, 1).unwrap(),
                )]),
            )
        })
        .collect();

    let config = GameConfig {
        field,
        players: defs,
        ball: BallDef::default(),
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: ScriptingConfig::empty(),
    };
    GameBuilder::new(
        config,
        Box::new(DefaultRngManager::new(RngConfig::new(0.0, Some(0)))),
    )
    .with_stage(GameStage::Play)
    .build()
}

fn parse_initial_state(source: &str) -> InitialStateDto {
    InitialStateDto::parse(source).expect("initial state must parse")
}

#[test]
fn resolves_player_by_team_and_number() {
    let game = test_game(&[(Team::A, 3), (Team::B, 7)]);

    assert_eq!(resolve_player_index(game.config(), Team::A, 3).unwrap(), 0);
    assert_eq!(resolve_player_index(game.config(), Team::B, 7).unwrap(), 1);
}

#[test]
fn unknown_player_reference_is_rejected() {
    let game = test_game(&[(Team::A, 1)]);

    let error = resolve_player_index(game.config(), Team::A, 99).unwrap_err();
    assert!(error.message().contains("99"), "unexpected error: {error}");

    let error = resolve_player_index(game.config(), Team::B, 1).unwrap_err();
    assert!(error.message().contains("B"), "unexpected error: {error}");
}

#[test]
fn duplicate_player_reference_is_rejected() {
    let game = test_game(&[(Team::A, 1), (Team::A, 1)]);

    let error = resolve_player_index(game.config(), Team::A, 1).unwrap_err();
    assert!(
        error.message().contains("more than once"),
        "unexpected error: {error}"
    );
}

#[test]
fn builds_state_spec_with_resolved_ball_owner_and_players() {
    let game = test_game(&[(Team::A, 1), (Team::B, 2)]);
    let initial = parse_initial_state(
        r#"
stage = "Play"

[ball]
position = { x = 34.0, y = 0.0, z = 10.0 }
velocity = { x = 1.5, y = 0.0, z = -2.5 }
possessed_by = { team = "B", number = 2 }
last_possessing_team = "A"

[[players]]
team = "A"
number = 1
position = { x = 35.0, y = 0.0, z = 11.0 }
"#,
    );

    let spec = build_state_spec(&initial, &game).unwrap();

    assert_eq!(spec.stage, Some(GameStage::Play));
    let ball = spec.ball.expect("ball spec");
    assert_eq!(ball.position, Some(Point3D::from_meters(34.0, 0.0, 10.0)));
    assert_eq!(
        ball.velocity,
        Some(Velocity3D::from_meters_per_second(1.5, 0.0, -2.5))
    );
    assert_eq!(ball.possessed_by, Some(1));
    assert_eq!(ball.last_possessing_team, Some(Team::A));
    assert_eq!(
        spec.players,
        vec![PartialPlayerSpec {
            index: 0,
            position: Point3D::from_meters(35.0, 0.0, 11.0),
        }]
    );
    assert!(spec.setup.is_none());
    assert!(spec.score.is_none());
}

#[test]
fn free_and_absent_ball_map_to_no_possession() {
    let game = test_game(&[(Team::A, 1), (Team::B, 2)]);

    let free = parse_initial_state(
        "stage = \"Play\"\n[ball]\npossessed_by = \"none\"\nlast_possessing_team = \"none\"\n",
    );
    let ball = build_state_spec(&free, &game).unwrap().ball.unwrap();
    assert_eq!(ball.possessed_by, None);
    assert_eq!(ball.last_possessing_team, None);

    let absent = parse_initial_state("stage = \"Play\"\n");
    assert!(build_state_spec(&absent, &game).unwrap().ball.is_none());
}

#[test]
fn ball_without_owner_fields_maps_to_no_possession() {
    let game = test_game(&[(Team::A, 1), (Team::B, 2)]);

    let initial =
        parse_initial_state("stage = \"Play\"\n[ball]\nposition = { x = 1.0, y = 0.0, z = 2.0 }\n");
    let ball = build_state_spec(&initial, &game).unwrap().ball.unwrap();

    assert_eq!(ball.possessed_by, None);
    assert_eq!(ball.last_possessing_team, None);
}

#[test]
fn setup_stage_maps_reason_and_restart() {
    let game = test_game(&[(Team::A, 1)]);
    let initial = parse_initial_state(
        r#"
stage = "Setup"
setup_reason = "throw in"

[setup]
restart_position = { x = 5.0, y = 0.0, z = 6.0 }
restart_team = "A"
"#,
    );

    let spec = build_state_spec(&initial, &game).unwrap();

    assert_eq!(spec.stage, Some(GameStage::Setup("throw in".to_string())));
    assert_eq!(
        spec.setup,
        Some(PartialSetupSpec {
            restart_position: Some(Point3D::from_meters(5.0, 0.0, 6.0)),
            restart_team: Some(Team::A),
        })
    );
}

#[test]
fn omitted_stage_defaults_to_kick_off() {
    let game = test_game(&[(Team::A, 1)]);

    let spec = build_state_spec(&parse_initial_state(""), &game).unwrap();

    assert_eq!(spec.stage, Some(GameStage::Setup("kick off".to_string())));
}

#[test]
fn omitted_stage_honours_setup_reason() {
    let game = test_game(&[(Team::A, 1)]);
    let initial = parse_initial_state("setup_reason = \"throw in\"\n");

    let spec = build_state_spec(&initial, &game).unwrap();

    assert_eq!(spec.stage, Some(GameStage::Setup("throw in".to_string())));
}

#[test]
fn restart_team_none_maps_to_absent() {
    let game = test_game(&[(Team::A, 1)]);
    let initial = parse_initial_state("stage = \"Setup\"\n[setup]\nrestart_team = \"none\"\n");

    let setup = build_state_spec(&initial, &game).unwrap().setup.unwrap();

    assert_eq!(setup.restart_team, None);
}

#[test]
fn restart_position_none_maps_to_center() {
    let game = test_game(&[(Team::A, 1)]);
    let initial = parse_initial_state("stage = \"Setup\"\n[setup]\nrestart_position = \"none\"\n");

    let setup = build_state_spec(&initial, &game).unwrap().setup.unwrap();

    assert_eq!(setup.restart_position, None);
}

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

#[test]
fn loads_scenario_directory_into_world() {
    let loaded = load_scenario(&fixture("valid")).expect("valid scenario must load");

    assert_eq!(loaded.name, "valid");
    let state = loaded.world.game().state();
    assert_eq!(state.stage, GameStage::Play);
    assert_eq!(
        state.ball_state.position,
        Point3D::from_meters(34.0, 0.0, 10.0)
    );
    assert_eq!(
        state.ball_state.velocity,
        Velocity3D::from_meters_per_second(1.5, 0.0, -2.5)
    );
    assert_eq!(state.ball_state.possessed_by, Some(1));
    assert_eq!(state.ball_state.last_possessing_team, Some(Team::B));
    assert_eq!(
        state.player_states[0].position,
        Point3D::from_meters(35.0, 0.0, 11.0)
    );

    assert_eq!(loaded.run.timestep, 0.1);
    assert_eq!(loaded.expect.journal_match, JournalMatchDto::Subsequence);
    assert_eq!(
        loaded.final_state.unwrap().score,
        Some(Score { a: 0, b: 0 })
    );
}

/// Temporary directory removed on drop, so error-path tests can build partial scenario trees.
struct TempDir(PathBuf);

impl TempDir {
    fn new(label: &str) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let unique = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "ynwa_integration_{label}_{}_{unique}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("create temp dir");
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn copy_dir_all(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("create destination dir");
    for entry in std::fs::read_dir(from).expect("read source dir") {
        let entry = entry.expect("dir entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("file type").is_dir() {
            copy_dir_all(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).expect("copy file");
        }
    }
}

fn load_error(dir: &Path) -> ScenarioError {
    load_scenario(dir).err().expect("load must fail")
}

#[test]
fn missing_initial_state_is_error() {
    let error = load_error(&fixture("does_not_exist"));

    assert!(
        error.message().contains("initial_state.toml"),
        "unexpected error: {error}"
    );
}

#[test]
fn missing_scenario_file_is_error() {
    let dir = TempDir::new("missing_scenario");
    std::fs::write(dir.path().join("initial_state.toml"), "stage = \"Play\"\n").unwrap();

    let error = load_error(dir.path());

    assert!(
        error.message().contains("scenario.toml"),
        "unexpected error: {error}"
    );
}

#[test]
fn invalid_initial_state_is_error() {
    let dir = TempDir::new("invalid_initial");
    std::fs::write(dir.path().join("initial_state.toml"), "stage = 12\n").unwrap();

    assert!(load_scenario(dir.path()).is_err());
}

const TASKS_SECTIONS: [&str; 7] = [
    "i_have_ball",
    "ball_is_free",
    "team_has_ball",
    "opponent_has_ball",
    "team_has_set_piece",
    "opponent_has_set_piece",
    "i_have_set_piece",
];

fn write_tasks_toml(path: &Path, overrides: &[(&str, &str)]) {
    let content = TASKS_SECTIONS
        .iter()
        .map(|section| {
            let entry = overrides
                .iter()
                .find(|(name, _)| name == section)
                .map(|(_, entry)| *entry)
                .unwrap_or("kind = \"code\"\ncode = \"decision: stop\"");
            format!("[{section}]\n{entry}")
        })
        .collect::<Vec<_>>()
        .join("\n\n");
    std::fs::write(path, content + "\n").unwrap();
}

#[test]
fn football_script_compile_error_fails_the_load() {
    let dir = TempDir::new("broken_handler");
    copy_dir_all(&fixture("valid"), dir.path());
    write_tasks_toml(
        &dir.path().join("teams/team_a/players/01/tasks.toml"),
        &[(
            "i_have_ball",
            "kind = \"code\"\ncode = \"decision: bogus_action\"",
        )],
    );

    let error = load_error(dir.path());
    assert!(
        error.message().contains("unknown action"),
        "unexpected error: {error}"
    );
}

#[test]
fn missing_tasks_toml_fails_the_load() {
    let dir = TempDir::new("missing_tasks");
    copy_dir_all(&fixture("valid"), dir.path());
    std::fs::remove_file(dir.path().join("teams/team_a/players/01/tasks.toml")).unwrap();

    let error = load_error(dir.path());
    assert!(
        error.message().contains("tasks.toml"),
        "unexpected error: {error}"
    );
}

#[test]
fn missing_handler_section_fails_the_load() {
    for missing in TASKS_SECTIONS {
        let dir = TempDir::new("missing_section");
        copy_dir_all(&fixture("valid"), dir.path());
        let content = TASKS_SECTIONS
            .iter()
            .filter(|section| **section != missing)
            .map(|section| format!("[{section}]\nkind = \"code\"\ncode = \"decision: stop\""))
            .collect::<Vec<_>>()
            .join("\n\n");
        std::fs::write(
            dir.path().join("teams/team_a/players/01/tasks.toml"),
            content + "\n",
        )
        .unwrap();

        let error = load_error(dir.path());
        assert!(
            error.message().contains("tasks.toml") && error.message().contains(missing),
            "missing {missing}: unexpected error: {error}"
        );
    }
}

#[test]
fn custom_templates_path_is_used_for_templated_tasks() {
    let templates = TempDir::new("templates");
    std::fs::write(
        templates.path().join("stop_with_reason.toml"),
        "name = \"Stop with reason\"\ngroup = \"play\"\ndescription = \"Остановись.\"\ncode = \"decision: stop because \\\"templated\\\"\"\n",
    )
    .unwrap();

    let dir = TempDir::new("templated_scenario");
    copy_dir_all(&fixture("valid"), dir.path());
    write_tasks_toml(
        &dir.path().join("teams/team_a/players/01/tasks.toml"),
        &[(
            "i_have_ball",
            "kind = \"template\"\ntemplate = \"stop_with_reason\"",
        )],
    );

    let loader = ScenarioLoader::new().with_templates_path(templates.path());
    let loaded = loader.load(dir.path()).expect("templated task must load");
    assert_eq!(loaded.world.game().config().players.len(), 2);

    let absent = TempDir::new("absent_templates");
    let error = ScenarioLoader::new()
        .with_templates_path(absent.path())
        .load(dir.path())
        .err()
        .expect("missing template must fail");
    assert!(
        error.message().contains("stop_with_reason"),
        "unexpected error: {error}"
    );
}

#[test]
fn invalid_scenario_file_is_error() {
    let dir = TempDir::new("invalid_scenario");
    std::fs::write(dir.path().join("initial_state.toml"), "stage = \"Play\"\n").unwrap();
    std::fs::write(dir.path().join("scenario.toml"), "this is not toml").unwrap();

    assert!(load_scenario(dir.path()).is_err());
}

#[test]
fn missing_final_state_is_allowed() {
    let dir = TempDir::new("missing_final_state");
    copy_dir_all(&fixture("valid"), dir.path());
    std::fs::remove_file(dir.path().join("final_state.toml")).unwrap();

    let loaded = load_scenario(dir.path()).expect("scenario without final state must load");

    assert!(loaded.final_state.is_none());
}

#[test]
fn unreadable_final_state_is_error() {
    let dir = TempDir::new("unreadable_final_state");
    copy_dir_all(&fixture("valid"), dir.path());
    let final_state = dir.path().join("final_state.toml");
    std::fs::remove_file(&final_state).unwrap();
    std::fs::create_dir(&final_state).unwrap();

    let error = load_error(dir.path());

    assert!(
        error.message().contains("final_state.toml"),
        "unexpected error: {error}"
    );
}

#[test]
fn custom_preambles_path_is_used() {
    let preambles = TempDir::new("empty_preambles");
    let loader = ScenarioLoader::new().with_preambles_path(preambles.path());

    let error = loader
        .load(&fixture("valid"))
        .err()
        .expect("load must fail");

    assert!(
        error.message().contains("core.lua"),
        "unexpected error: {error}"
    );
}

#[test]
fn scenario_name_of_root_is_empty() {
    assert_eq!(scenario_name(Path::new("/")), "");
}
