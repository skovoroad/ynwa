use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use ynwa_core::region::GridDimensions;
use ynwa_fs_compiler::codegen::HandlerKind;
use ynwa_repository::{analysis_config, TaskTemplateStorage};
use ynwa_tasks::{
    compile_partial_team, validate_template, PlayerTasks, Task, TaskTemplate, TeamTasks,
};

fn builtin_templates() -> Vec<TaskTemplate> {
    let templates_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("templates");
    let templates = TaskTemplateStorage::new(templates_dir)
        .list_templates()
        .expect("built-in templates must load");
    assert!(
        !templates.is_empty(),
        "templates/ directory must not be empty"
    );
    templates
}

#[test]
fn builtin_templates_validate_without_diagnostics() {
    let config = analysis_config(GridDimensions::new(26, 40));
    let templates = builtin_templates();

    for template in &templates {
        let warnings = validate_template(template, &config).unwrap_or_else(|errors| {
            panic!("template {} failed validation: {errors:?}", template.id)
        });
        assert!(
            warnings.is_empty(),
            "template {} produced warnings: {warnings:?}",
            template.id
        );
    }
}

#[test]
fn builtin_templates_compile_to_lua() {
    let config = analysis_config(GridDimensions::new(26, 40));
    let templates = builtin_templates();
    let template_map: HashMap<String, TaskTemplate> = templates
        .iter()
        .map(|template| (template.id.clone(), template.clone()))
        .collect();

    for template in &templates {
        let template_id = template.id.clone();
        let team = TeamTasks {
            players: vec![PlayerTasks::new(1, |_| Task::Templated {
                template_id: template_id.clone(),
                params: BTreeMap::new(),
            })],
        };
        let (compiled, _) =
            compile_partial_team(&team, &template_map, &config).unwrap_or_else(|errors| {
                panic!("template {} failed to compile: {errors:?}", template.id)
            });
        assert_eq!(compiled.player_scripts.len(), 1, "template {}", template.id);
        let script = &compiled.player_scripts[0].script;
        assert!(
            !script.trim().is_empty(),
            "template {} produced empty Lua",
            template.id
        );
        for kind in HandlerKind::ALL {
            assert!(
                script.contains(&format!("function {}()", kind.as_str())),
                "template {} missing handler {}",
                template.id,
                kind.as_str()
            );
        }
    }
}
