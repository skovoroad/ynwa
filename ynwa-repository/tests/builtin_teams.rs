use std::collections::HashMap;
use std::path::Path;

use ynwa_core::region::GridDimensions;
use ynwa_core::repository::TeamRepository;
use ynwa_repository::{
    analysis_config, FsCompiledTeamRepository, FsTeamStorage, TaskTemplateStorage,
};
use ynwa_tasks::{compile_team, TaskTemplate, TeamTasks};

#[test]
fn builtin_teams_compile_with_zero_errors_and_warnings() {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let teams_path = workspace.join("teams");
    let templates_path = workspace.join("templates");
    let config = analysis_config(GridDimensions::new(26, 40));
    let storage = FsTeamStorage::new(&teams_path);
    let templates = TaskTemplateStorage::new(&templates_path);
    let template_list = templates
        .list_templates()
        .expect("workspace templates must load");
    let template_map: HashMap<String, TaskTemplate> = template_list
        .iter()
        .map(|template| (template.id.clone(), template.clone()))
        .collect();

    let repository = FsCompiledTeamRepository::new(
        storage.clone(),
        TaskTemplateStorage::new(&templates_path),
        analysis_config(GridDimensions::new(26, 40)),
    );

    for team_id in ["arsenal", "bournemouth", "coventry", "derby"] {
        let record = repository
            .load_team(team_id)
            .unwrap_or_else(|error| panic!("{team_id}: {error}"));
        assert_eq!(record.players.len(), 11, "{team_id}");

        let data = storage.load_team(team_id).unwrap();
        let team_tasks = TeamTasks {
            players: data
                .players
                .into_iter()
                .map(|player| player.tasks)
                .collect(),
        };
        let (compiled, warnings) = compile_team(&team_tasks, &template_map, &config)
            .unwrap_or_else(|errors| panic!("{team_id}: {errors:?}"));
        assert!(
            warnings.is_empty(),
            "{team_id} must compile with zero warnings: {warnings:?}"
        );
        assert_eq!(compiled.player_scripts.len(), 11, "{team_id}");
    }
}

#[test]
fn template_user_docs_team_compiles_with_zero_errors_and_warnings() {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let docs_parent = workspace.join("context/user-docs");
    let templates_path = workspace.join("templates");
    let config = analysis_config(GridDimensions::new(26, 40));
    let storage = FsTeamStorage::new(&docs_parent);
    let templates = TaskTemplateStorage::new(&templates_path);
    let template_map: HashMap<String, TaskTemplate> = templates
        .list_templates()
        .expect("workspace templates must load")
        .into_iter()
        .map(|template| (template.id.clone(), template))
        .collect();

    let repository = FsCompiledTeamRepository::new(
        storage.clone(),
        TaskTemplateStorage::new(&templates_path),
        analysis_config(GridDimensions::new(26, 40)),
    );
    let record = repository
        .load_team("template")
        .unwrap_or_else(|error| panic!("template: {error}"));
    assert_eq!(record.players.len(), 11);

    let data = storage.load_team("template").unwrap();
    let team_tasks = TeamTasks {
        players: data
            .players
            .into_iter()
            .map(|player| player.tasks)
            .collect(),
    };
    let (compiled, warnings) = compile_team(&team_tasks, &template_map, &config)
        .unwrap_or_else(|errors| panic!("template: {errors:?}"));
    assert!(
        warnings.is_empty(),
        "template team must compile with zero warnings: {warnings:?}"
    );
    assert_eq!(compiled.player_scripts.len(), 11);
}
