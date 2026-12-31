use std::collections::{BTreeMap, HashMap};
use std::fs;

use ynwa_core::repository::{PlayerSkills, PlayerStatic, PlayerTactical, TeamRepository};
use ynwa_fs_compiler::codegen::HandlerKind;
use ynwa_fs_compiler::registry::StdlibRegistry;
use ynwa_fs_compiler::sema::{AnalysisConfig, GridDimensions};
use ynwa_tasks::{compile_partial_team, PlayerTasks, Task, TaskGroup, TaskTemplate, TeamTasks};

use crate::fs_compiled_team_repository::FsCompiledTeamRepository;
use crate::fs_team_storage::{FsPlayerData, FsTeamData, FsTeamStorage};
use crate::task_template_storage::TaskTemplateStorage;

fn config() -> AnalysisConfig {
    AnalysisConfig {
        registry: StdlibRegistry::builtin(),
        grid: GridDimensions {
            columns: 26,
            rows: 40,
        },
    }
}

fn player(number: u32, handler: &str) -> FsPlayerData {
    FsPlayerData {
        static_data: PlayerStatic {
            name: format!("Player {number}"),
            skills: PlayerSkills {
                reaction_rate: 50,
                speed_rate: 50,
                tackle_rate: 50,
                shot_power: 50,
                shot_accuracy: 50,
            },
        },
        tactical: PlayerTactical {
            number,
            play_positions: Default::default(),
            set_piece_positions: Default::default(),
        },
        tasks: PlayerTasks::new(number, |_| Task::InlineCode {
            code: handler.to_string(),
        }),
    }
}

fn templated_player(
    number: u32,
    template_id: &str,
    params: BTreeMap<String, String>,
) -> FsPlayerData {
    FsPlayerData {
        static_data: PlayerStatic {
            name: format!("Player {number}"),
            skills: PlayerSkills {
                reaction_rate: 50,
                speed_rate: 50,
                tackle_rate: 50,
                shot_power: 50,
                shot_accuracy: 50,
            },
        },
        tactical: PlayerTactical {
            number,
            play_positions: Default::default(),
            set_piece_positions: Default::default(),
        },
        tasks: PlayerTasks::new(number, |_| Task::Templated {
            template_id: template_id.to_string(),
            params: params.clone(),
        }),
    }
}

fn valid_team() -> FsTeamData {
    FsTeamData {
        display_name: "Valid Team".to_string(),
        skill_budget: Some(500),
        players: (1..=11)
            .map(|number| player(number, "decision: stop because \"main\""))
            .collect(),
    }
}

fn template(id: &str, description: &str, code: &str) -> TaskTemplate {
    TaskTemplate {
        id: id.to_string(),
        name: "Template".to_string(),
        group: TaskGroup::Play,
        description: description.to_string(),
        code: code.to_string(),
    }
}

#[test]
fn compiles_a_valid_synthetic_team() {
    let tmp = tempfile::tempdir().unwrap();
    let storage = FsTeamStorage::new(tmp.path().join("teams"));
    storage.save_team("Valid Team", &valid_team()).unwrap();
    let templates = TaskTemplateStorage::new(tmp.path().join("missing_templates"));

    let repository = FsCompiledTeamRepository::new(storage, templates, config());
    let record = repository.load_team("Valid Team").unwrap();

    assert_eq!(record.display_name, "Valid Team");
    assert_eq!(record.players.len(), 11);

    for player in &record.players {
        for kind in HandlerKind::ALL {
            assert!(
                player
                    .script
                    .contains(&format!("function {}()", kind.as_str())),
                "missing handler {}() in player script",
                kind.as_str()
            );
        }
    }
}

#[test]
fn all_inline_team_ignores_absent_and_corrupted_unrelated_templates() {
    let cases = ["absent", "corrupted_unrelated"];
    for case in cases {
        let tmp = tempfile::tempdir().unwrap();
        let storage = FsTeamStorage::new(tmp.path().join("teams"));
        storage.save_team("Valid Team", &valid_team()).unwrap();
        let templates_dir = tmp.path().join("templates");
        match case {
            "absent" => {}
            "corrupted_unrelated" => {
                fs::create_dir_all(&templates_dir).unwrap();
                fs::write(templates_dir.join("unrelated.toml"), "not valid toml ][").unwrap();
            }
            _ => unreachable!(),
        }

        let repository = FsCompiledTeamRepository::new(
            storage,
            TaskTemplateStorage::new(&templates_dir),
            config(),
        );
        let record = repository
            .load_team("Valid Team")
            .unwrap_or_else(|error| panic!("{case}: {error}"));
        assert_eq!(record.players.len(), 11, "{case}");
    }
}

#[test]
fn templated_team_resolves_referenced_templates_and_applies_param_overrides() {
    let tmp = tempfile::tempdir().unwrap();
    let templates_dir = tmp.path().join("templates");
    let templates = TaskTemplateStorage::new(&templates_dir);
    templates
        .save_template(&template(
            "press_or_attack",
            "Press if among {let press_count = 3} closest.",
            "if is_among_closest_to_ball(count = press_count) then\n    decision: chase_ball\nend if\ndecision: run_to attack_position",
        ))
        .unwrap();

    let storage = FsTeamStorage::new(tmp.path().join("teams"));
    let mut data = valid_team();
    data.players[0] = templated_player(
        1,
        "press_or_attack",
        [("press_count".to_string(), "5".to_string())].into(),
    );
    storage.save_team("Templated Team", &data).unwrap();

    let repository = FsCompiledTeamRepository::new(storage, templates, config());
    let record = repository.load_team("Templated Team").unwrap();

    assert_eq!(record.players.len(), 11);
    assert!(record.players[0].script.contains("function i_have_ball()"));
}

#[test]
fn reports_unknown_template_diagnostics_with_player_and_handler() {
    let tmp = tempfile::tempdir().unwrap();
    let storage = FsTeamStorage::new(tmp.path().join("teams"));
    let mut data = valid_team();
    data.players[2] = templated_player(3, "missing_template", BTreeMap::new());
    storage.save_team("Broken Team", &data).unwrap();

    let repository = FsCompiledTeamRepository::new(
        storage,
        TaskTemplateStorage::new(tmp.path().join("templates")),
        config(),
    );
    let error = repository
        .load_team("Broken Team")
        .err()
        .expect("must fail");

    assert!(
        error.contains("player 3 / i_have_ball"),
        "error should name the failing handler: {error}"
    );
    assert!(
        error.contains("missing_template"),
        "error should name the unknown template: {error}"
    );
}

#[test]
fn reports_corrupted_referenced_template_as_error() {
    let tmp = tempfile::tempdir().unwrap();
    let templates_dir = tmp.path().join("templates");
    fs::create_dir_all(&templates_dir).unwrap();
    fs::write(templates_dir.join("broken.toml"), "not valid toml ][").unwrap();

    let storage = FsTeamStorage::new(tmp.path().join("teams"));
    let mut data = valid_team();
    data.players[0] = templated_player(1, "broken", BTreeMap::new());
    storage.save_team("Broken Team", &data).unwrap();

    let repository =
        FsCompiledTeamRepository::new(storage, TaskTemplateStorage::new(&templates_dir), config());
    let error = repository
        .load_team("Broken Team")
        .err()
        .expect("must fail");

    assert!(
        error.contains("broken.toml"),
        "error should name the corrupted template: {error}"
    );
}

#[test]
fn reports_invalid_referenced_template_id_as_unknown_template() {
    let tmp = tempfile::tempdir().unwrap();
    let storage = FsTeamStorage::new(tmp.path().join("teams"));
    let mut data = valid_team();
    data.players[1] = templated_player(2, "../escape", BTreeMap::new());
    storage.save_team("Broken Team", &data).unwrap();

    let repository = FsCompiledTeamRepository::new(
        storage,
        TaskTemplateStorage::new(tmp.path().join("templates")),
        config(),
    );
    let error = repository
        .load_team("Broken Team")
        .err()
        .expect("must fail");

    assert!(
        error.contains("player 2 / i_have_ball") && error.contains("../escape"),
        "error should report unknown template for player 2: {error}"
    );
}

#[test]
fn reports_formatted_diagnostics_for_uncompilable_inline_drafts() {
    let tmp = tempfile::tempdir().unwrap();
    let storage = FsTeamStorage::new(tmp.path().join("teams"));

    let mut team = valid_team();
    team.players[2] = player(3, "decision: bogus_action");
    storage.save_team("Broken Team", &team).unwrap();

    let repository = FsCompiledTeamRepository::new(
        storage,
        TaskTemplateStorage::new(tmp.path().join("templates")),
        config(),
    );
    let error = repository
        .load_team("Broken Team")
        .err()
        .expect("must fail");

    assert!(
        error.contains("player 3 / i_have_ball"),
        "error should name the failing handler: {error}"
    );
    assert!(
        error.contains("unknown action `bogus_action`"),
        "error should carry the diagnostic message: {error}"
    );
}

#[test]
fn compensates_template_diagnostic_spans_for_prefix_lines() {
    let tmp = tempfile::tempdir().unwrap();
    let templates_dir = tmp.path().join("templates");
    TaskTemplateStorage::new(&templates_dir)
        .save_template(&template(
            "broken_code",
            "If {let targets = teammates[6, 7]} then stop.",
            "if ball_owner in targets then\n    decision: bogus_action\nend if",
        ))
        .unwrap();

    let storage = FsTeamStorage::new(tmp.path().join("teams"));
    let mut data = valid_team();
    data.players[0] = templated_player(1, "broken_code", BTreeMap::new());
    storage.save_team("Broken Team", &data).unwrap();

    let repository =
        FsCompiledTeamRepository::new(storage, TaskTemplateStorage::new(&templates_dir), config());
    let error = repository
        .load_team("Broken Team")
        .err()
        .expect("must fail");

    assert!(
        error.contains("player 1 / i_have_ball"),
        "error should name the failing handler: {error}"
    );
    assert!(
        error.contains(": 2:") && error.contains("unknown_action"),
        "diagnostic line must be compensated to template code line 2: {error}"
    );
}

fn partial_team(numbers: &[u32], handler: &str) -> FsTeamData {
    FsTeamData {
        display_name: "Partial Team".to_string(),
        skill_budget: Some(500),
        players: numbers
            .iter()
            .map(|&number| player(number, handler))
            .collect(),
    }
}

#[test]
fn partial_repository_compiles_partial_rosters() {
    let tmp = tempfile::tempdir().unwrap();
    let storage = FsTeamStorage::new_partial(tmp.path().join("teams"));
    storage
        .save_team(
            "Partial Team",
            &partial_team(&[1, 3], "decision: stop because \"observed\""),
        )
        .unwrap();

    let repository = FsCompiledTeamRepository::new(
        storage,
        TaskTemplateStorage::new(tmp.path().join("templates")),
        config(),
    );
    let record = repository.load_team("Partial Team").unwrap();

    assert_eq!(record.players.len(), 2);
    let numbers: Vec<u32> = record
        .players
        .iter()
        .map(|player| player.tactical.number)
        .collect();
    assert_eq!(numbers, [1, 3]);
    for player in &record.players {
        for kind in HandlerKind::ALL {
            assert!(
                player
                    .script
                    .contains(&format!("function {}()", kind.as_str())),
                "missing handler {}() in player script",
                kind.as_str()
            );
        }
    }
}

#[test]
fn partial_compilation_matches_ynwa_tasks_partial_team_output() {
    let tmp = tempfile::tempdir().unwrap();
    let storage = FsTeamStorage::new_partial(tmp.path().join("teams"));
    let data = partial_team(&[2, 7], "decision: stop because \"observed\"");
    storage.save_team("Partial Team", &data).unwrap();

    let repository = FsCompiledTeamRepository::new(
        storage.clone(),
        TaskTemplateStorage::new(tmp.path().join("templates")),
        config(),
    );
    let record = repository.load_team("Partial Team").unwrap();

    let loaded = storage.load_team("Partial Team").unwrap();
    let team_tasks = TeamTasks {
        players: loaded
            .players
            .into_iter()
            .map(|player| player.tasks)
            .collect(),
    };
    let (compiled, _) = compile_partial_team(&team_tasks, &HashMap::new(), &config()).unwrap();

    assert_eq!(record.players[0].script, compiled.player_scripts[0].script);
    assert_eq!(record.players[1].script, compiled.player_scripts[1].script);
}

#[test]
fn strict_repository_rejects_partial_team() {
    let tmp = tempfile::tempdir().unwrap();
    let partial = FsTeamStorage::new_partial(tmp.path().join("teams"));
    partial
        .save_team("Partial Team", &partial_team(&[1], "decision: stop"))
        .unwrap();

    let repository = FsCompiledTeamRepository::new(
        FsTeamStorage::new(tmp.path().join("teams")),
        TaskTemplateStorage::new(tmp.path().join("templates")),
        config(),
    );
    assert!(repository.load_team("Partial Team").is_err());
}

#[test]
fn partial_repository_reports_compile_errors() {
    let tmp = tempfile::tempdir().unwrap();
    let storage = FsTeamStorage::new_partial(tmp.path().join("teams"));
    storage
        .save_team(
            "Broken Partial",
            &partial_team(&[2], "decision: bogus_action"),
        )
        .unwrap();

    let repository = FsCompiledTeamRepository::new(
        storage,
        TaskTemplateStorage::new(tmp.path().join("templates")),
        config(),
    );
    let error = repository
        .load_team("Broken Partial")
        .err()
        .expect("must fail");
    assert!(
        error.contains("player 2 / i_have_ball"),
        "error should name the failing handler: {error}"
    );
    assert!(
        error.contains("unknown action `bogus_action`"),
        "error should carry the diagnostic message: {error}"
    );
}
