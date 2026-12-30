use std::fs;
use std::path::Path;

use tempfile::tempdir;
use ynwa_tasks::{TaskGroup, TaskTemplate};

use crate::{FsStorageError, TaskTemplateStorage};

fn template(id: &str, name: &str, group: TaskGroup) -> TaskTemplate {
    TaskTemplate {
        id: id.to_string(),
        name: name.to_string(),
        group,
        description: "Если ты среди {let press_count = 3} ближайших.".to_string(),
        code: "if is_among_closest_to_ball(count = press_count) then\n    decision: chase_ball\nend if\ndecision: run_to attack_position".to_string(),
    }
}

fn write_raw(base: &Path, file_name: &str, content: &str) {
    fs::create_dir_all(base).expect("base directory");
    fs::write(base.join(file_name), content).expect("raw template file");
}

#[test]
fn saves_loads_and_overwrites_templates() {
    let temp = tempdir().expect("tempdir");
    let base = temp.path().join("templates");
    let storage = TaskTemplateStorage::new(&base);

    let play = template("press_or_attack", "Press or attack", TaskGroup::Play);
    storage.save_template(&play).expect("save play template");
    assert!(base.join("press_or_attack.toml").is_file());
    assert_eq!(
        storage.load_template("press_or_attack").expect("load play"),
        play
    );

    let set_piece = template(
        "set_piece_default_kick",
        "Default set piece",
        TaskGroup::SetPiece,
    );
    storage
        .save_template(&set_piece)
        .expect("save set-piece template");
    let raw = fs::read_to_string(base.join("set_piece_default_kick.toml")).expect("read raw");
    assert!(raw.contains("group = \"setpiece\""), "raw TOML: {raw}");
    assert_eq!(
        storage
            .load_template("set_piece_default_kick")
            .expect("load set piece"),
        set_piece
    );

    let updated = TaskTemplate {
        name: "Updated set piece".to_string(),
        code: "decision: stop".to_string(),
        ..set_piece.clone()
    };
    storage.save_template(&updated).expect("overwrite template");
    assert_eq!(
        storage
            .load_template("set_piece_default_kick")
            .expect("load updated"),
        updated
    );
}

#[test]
fn save_template_creates_missing_base_directory() {
    let temp = tempdir().expect("tempdir");
    let base = temp.path().join("nested").join("templates");
    let storage = TaskTemplateStorage::new(&base);
    let play = template("press_or_attack", "Press or attack", TaskGroup::Play);

    storage.save_template(&play).expect("save template");
    assert!(base.is_dir());
    assert_eq!(
        storage
            .load_template("press_or_attack")
            .expect("load template"),
        play
    );
}

#[test]
fn list_templates_sorts_and_ignores_non_template_entries() {
    let temp = tempdir().expect("tempdir");
    let base = temp.path().join("templates");
    let storage = TaskTemplateStorage::new(&base);

    fs::create_dir_all(&base).expect("base directory");
    assert_eq!(storage.list_templates().expect("empty list"), Vec::new());

    let beta = template("beta", "Beta", TaskGroup::Play);
    let alpha = template("alpha", "Alpha", TaskGroup::SetPiece);
    let gamma = template("gamma", "Gamma", TaskGroup::Play);
    storage.save_template(&beta).expect("save beta");
    storage.save_template(&alpha).expect("save alpha");
    storage.save_template(&gamma).expect("save gamma");
    fs::write(base.join("notes.txt"), "ignored").expect("non-toml file");
    fs::create_dir_all(base.join("subdir.toml")).expect("toml directory");

    assert_eq!(
        storage.list_templates().expect("list templates"),
        vec![alpha, beta, gamma]
    );
}

#[test]
fn list_templates_fails_on_missing_base_and_invalid_stray_file() {
    let temp = tempdir().expect("tempdir");
    let missing_base = temp.path().join("missing");
    let storage = TaskTemplateStorage::new(&missing_base);
    let error = storage
        .list_templates()
        .expect_err("missing base directory must fail");
    assert!(error.contains("Cannot read"), "unexpected error: {error}");

    let base = temp.path().join("templates");
    write_raw(
        &base,
        "BadId.toml",
        "name = \"Bad\"\ngroup = \"play\"\ndescription = \"\"\ncode = \"\"\n",
    );
    let storage = TaskTemplateStorage::new(&base);
    let error = storage
        .list_templates()
        .expect_err("invalid template id must fail");
    assert!(
        error.contains("invalid template_id"),
        "unexpected error: {error}"
    );
}

#[test]
fn rejects_invalid_template_ids_without_touching_files() {
    let temp = tempdir().expect("tempdir");
    let base = temp.path().join("templates");
    let storage = TaskTemplateStorage::new(&base);

    for id in ["", "BadId", "a b", "../escape"] {
        let candidate = TaskTemplate {
            id: id.to_string(),
            ..template("valid_id", "Valid", TaskGroup::Play)
        };
        let error = storage
            .save_template(&candidate)
            .expect_err("invalid id must be rejected on save");
        assert!(matches!(error, FsStorageError::InvalidInput(_)));
    }
    assert!(!base.exists(), "invalid save must not create files");

    fs::write(
        temp.path().join("escape.toml"),
        "name = \"Outside\"\ngroup = \"play\"\ndescription = \"\"\ncode = \"\"\n",
    )
    .expect("outside template");
    let error = storage
        .load_template("../escape")
        .expect_err("invalid id must be rejected on load");
    assert!(
        error.contains("invalid template_id"),
        "unexpected error: {error}"
    );
}

#[test]
fn rejects_blank_template_name() {
    let temp = tempdir().expect("tempdir");
    let base = temp.path().join("templates");
    let storage = TaskTemplateStorage::new(&base);

    for name in ["", "   ", "\t\n"] {
        let candidate = template("press_or_attack", name, TaskGroup::Play);
        let error = storage
            .save_template(&candidate)
            .expect_err("blank name must be rejected");
        assert!(matches!(error, FsStorageError::InvalidInput(_)));
    }
    assert!(!base.exists(), "rejected save must not write files");
}

#[test]
fn save_reports_storage_error_when_base_is_a_file() {
    let temp = tempdir().expect("tempdir");
    let base = temp.path().join("templates");
    fs::write(&base, "not a directory").expect("regular file at base");
    let storage = TaskTemplateStorage::new(&base);
    let play = template("press_or_attack", "Press or attack", TaskGroup::Play);

    let error = storage
        .save_template(&play)
        .expect_err("regular file base must fail to write");
    assert!(matches!(error, FsStorageError::Storage(_)), "{error:?}");
}

#[test]
fn load_reports_missing_files_malformed_toml_unknown_fields_and_invalid_group() {
    let temp = tempdir().expect("tempdir");
    let base = temp.path().join("templates");
    let storage = TaskTemplateStorage::new(&base);

    let error = storage
        .load_template("missing")
        .expect_err("missing file must fail");
    assert!(error.contains("Cannot read"), "unexpected error: {error}");

    write_raw(&base, "malformed.toml", "name = \"unterminated\n");
    write_raw(
        &base,
        "unknown_field.toml",
        "name = \"Template\"\ngroup = \"play\"\ndescription = \"\"\ncode = \"\"\nextra = 1\n",
    );
    write_raw(
        &base,
        "bad_group.toml",
        "name = \"Template\"\ngroup = \"defence\"\ndescription = \"\"\ncode = \"\"\n",
    );

    for id in ["malformed", "unknown_field", "bad_group"] {
        let error = storage
            .load_template(id)
            .expect_err("invalid template file must fail");
        assert!(
            error.contains("Cannot parse"),
            "{id}: unexpected error: {error}"
        );
    }
}
