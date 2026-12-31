use std::fs;

use crate::{FsTaskTemplateService, ServiceError, TaskGroup, TaskTemplate, TaskTemplateService};

fn futures_list(service: &FsTaskTemplateService) -> Result<Vec<TaskTemplate>, ServiceError> {
    futures::executor::block_on(service.list_templates())
}

fn write_template(dir: &std::path::Path, id: &str, group: &str, name: &str, code: &str) {
    fs::create_dir_all(dir).unwrap();
    fs::write(
        dir.join(format!("{id}.toml")),
        format!(
            "name = {name:?}\ngroup = \"{group}\"\ndescription = \"Description {id}\"\ncode = {code:?}\n"
        ),
    )
    .unwrap();
}

#[test]
fn list_templates_returns_sorted_service_owned_templates() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("templates");
    write_template(&dir, "zeta", "setpiece", "Zeta", "decision: stop");
    write_template(
        &dir,
        "alpha",
        "play",
        "Alpha",
        "decision: run_to attack_position",
    );

    let service = FsTaskTemplateService::new(&dir);
    let templates = futures_list(&service).unwrap();

    assert_eq!(
        templates,
        vec![
            TaskTemplate {
                id: "alpha".to_string(),
                name: "Alpha".to_string(),
                group: TaskGroup::Play,
                description: "Description alpha".to_string(),
                code: "decision: run_to attack_position".to_string(),
            },
            TaskTemplate {
                id: "zeta".to_string(),
                name: "Zeta".to_string(),
                group: TaskGroup::SetPiece,
                description: "Description zeta".to_string(),
                code: "decision: stop".to_string(),
            },
        ]
    );
}

#[test]
fn list_templates_maps_missing_corrupted_and_invalid_directories_to_storage_errors() {
    let tmp = tempfile::tempdir().unwrap();

    let missing = tmp.path().join("missing");
    let result = futures_list(&FsTaskTemplateService::new(&missing));
    assert!(
        matches!(result, Err(ServiceError::Storage(_))),
        "missing directory: expected Storage, got {result:?}"
    );

    let corrupted = tmp.path().join("corrupted");
    fs::create_dir_all(&corrupted).unwrap();
    fs::write(corrupted.join("broken.toml"), "not valid toml ][").unwrap();
    let result = futures_list(&FsTaskTemplateService::new(&corrupted));
    assert!(
        matches!(result, Err(ServiceError::Storage(_))),
        "corrupted template: expected Storage, got {result:?}"
    );

    let invalid = tmp.path().join("invalid");
    write_template(&invalid, "BadId", "play", "Bad", "decision: stop");
    let result = futures_list(&FsTaskTemplateService::new(&invalid));
    assert!(
        matches!(result, Err(ServiceError::Storage(_))),
        "invalid template id: expected Storage, got {result:?}"
    );
}
