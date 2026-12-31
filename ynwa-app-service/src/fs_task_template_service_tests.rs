use std::fs;
use std::future::Future;
use std::path::Path;

use crate::{
    CheckTemplateRequest, CheckTemplateResult, CodeDiagnostic, DiagnosticSeverity,
    FsTaskTemplateService, SaveTemplateRequest, ServiceError, TaskGroup, TaskTemplate,
    TaskTemplateService,
};

fn block_on<F: Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .build()
        .expect("tokio runtime")
        .block_on(future)
}

fn futures_list(service: &FsTaskTemplateService) -> Result<Vec<TaskTemplate>, ServiceError> {
    block_on(service.list_templates())
}

fn write_template(dir: &Path, id: &str, group: &str, name: &str, code: &str) {
    fs::create_dir_all(dir).unwrap();
    fs::write(
        dir.join(format!("{id}.toml")),
        format!(
            "name = {name:?}\ngroup = \"{group}\"\ndescription = \"Description {id}\"\ncode = {code:?}\n"
        ),
    )
    .unwrap();
}

fn check_template(
    service: &FsTaskTemplateService,
    description: &str,
    code: &str,
) -> Result<CheckTemplateResult, ServiceError> {
    block_on(service.check_template(CheckTemplateRequest {
        description: description.to_string(),
        code: code.to_string(),
    }))
}

fn save_template(
    service: &FsTaskTemplateService,
    request: SaveTemplateRequest,
) -> Result<TaskTemplate, ServiceError> {
    block_on(service.save_template(request))
}

fn save_request(
    id: Option<&str>,
    name: &str,
    group: TaskGroup,
    description: &str,
    code: &str,
) -> SaveTemplateRequest {
    SaveTemplateRequest {
        id: id.map(str::to_string),
        name: name.to_string(),
        group,
        description: description.to_string(),
        code: code.to_string(),
    }
}

fn create_request(name: &str) -> SaveTemplateRequest {
    save_request(None, name, TaskGroup::Play, "", "decision: stop")
}

fn snapshot_dir(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut entries = Vec::new();
    if !dir.exists() {
        return entries;
    }
    for entry in fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.is_file() {
            entries.push((
                entry.file_name().to_string_lossy().into_owned(),
                fs::read(&path).unwrap(),
            ));
        }
    }
    entries.sort();
    entries
}

fn is_uuid_v4(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 36 {
        return false;
    }
    for (index, byte) in bytes.iter().enumerate() {
        match index {
            8 | 13 | 18 | 23 => {
                if *byte != b'-' {
                    return false;
                }
            }
            _ => {
                if !byte.is_ascii_hexdigit() || byte.is_ascii_uppercase() {
                    return false;
                }
            }
        }
    }
    bytes[14] == b'4' && matches!(bytes[19], b'8' | b'9' | b'a' | b'b')
}

fn assert_diagnostic(
    diagnostic: &CodeDiagnostic,
    severity: DiagnosticSeverity,
    line: u32,
    col: u32,
    message_fragment: &str,
) {
    assert_eq!(diagnostic.severity, severity, "diagnostic: {diagnostic:?}");
    assert_eq!(diagnostic.line, line, "diagnostic: {diagnostic:?}");
    assert_eq!(diagnostic.col, col, "diagnostic: {diagnostic:?}");
    assert!(
        diagnostic.message.contains(message_fragment),
        "expected message fragment {message_fragment:?} in {:?}",
        diagnostic.message
    );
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

#[test]
fn check_template_accepts_valid_and_empty_code() {
    let service = FsTaskTemplateService::new("unused");

    for (description, code) in [
        ("", "decision: stop"),
        ("", ""),
        ("Run toward the ball.", "decision: run_to attack_position"),
    ] {
        let result = check_template(&service, description, code).unwrap();
        assert_eq!(
            result,
            CheckTemplateResult {
                errors: vec![],
                warnings: vec![],
            },
            "description {description:?}, code {code:?}"
        );
    }
}

#[test]
fn check_template_reports_prefix_and_code_warnings_with_compensated_spans() {
    let service = FsTaskTemplateService::new("unused");

    let prefix = check_template(&service, "{let unused_param = 3}", "decision: stop").unwrap();
    assert!(prefix.errors.is_empty(), "errors: {:?}", prefix.errors);
    assert_eq!(prefix.warnings.len(), 1, "warnings: {:?}", prefix.warnings);
    assert_diagnostic(
        &prefix.warnings[0],
        DiagnosticSeverity::Warning,
        0,
        0,
        "unused",
    );

    let code = check_template(&service, "", "let unused = 5\ndecision: stop").unwrap();
    assert!(code.errors.is_empty(), "errors: {:?}", code.errors);
    assert_eq!(code.warnings.len(), 1, "warnings: {:?}", code.warnings);
    assert_eq!(code.warnings[0].severity, DiagnosticSeverity::Warning);
    assert_eq!(code.warnings[0].line, 1);

    let prefixed = check_template(
        &service,
        "{let press_count = 3}",
        "let unused = 5\nif is_among_closest_to_ball(count = press_count) then\n    decision: chase_ball\nend if\ndecision: run_to attack_position",
    )
    .unwrap();
    assert!(prefixed.errors.is_empty(), "errors: {:?}", prefixed.errors);
    assert_eq!(
        prefixed.warnings.len(),
        1,
        "warnings: {:?}",
        prefixed.warnings
    );
    assert_eq!(prefixed.warnings[0].line, 1);
}

#[test]
fn check_template_reports_code_errors_at_code_relative_lines() {
    let service = FsTaskTemplateService::new("unused");

    let result = check_template(
        &service,
        "{let press_count = 3} and {let other = 4}\nMore description.",
        "let a = nope1\nlet b = nope2\ndecision: stop",
    )
    .unwrap();

    assert!(
        result.warnings.is_empty(),
        "warnings: {:?}",
        result.warnings
    );
    assert_eq!(result.errors.len(), 2, "errors: {:?}", result.errors);
    assert_diagnostic(
        &result.errors[0],
        DiagnosticSeverity::Error,
        1,
        9,
        "unknown",
    );
    assert_diagnostic(
        &result.errors[1],
        DiagnosticSeverity::Error,
        2,
        9,
        "unknown",
    );

    let syntax =
        check_template(&service, "{let x = 1}", "let y = 1\ndecision: stop\nend if").unwrap();
    assert!(
        syntax.warnings.is_empty(),
        "warnings: {:?}",
        syntax.warnings
    );
    assert_eq!(syntax.errors.len(), 1, "errors: {:?}", syntax.errors);
    assert_eq!(syntax.errors[0].line, 3);
}

#[test]
fn check_template_reports_prefix_errors_with_zeroed_span() {
    let service = FsTaskTemplateService::new("unused");

    let cases = [
        ("{let x = @}", "unexpected character"),
        ("{let x = 1} and {let x = 2}", "already declared"),
        ("{let distance = 5}", "conflicts"),
    ];

    for (description, message_fragment) in cases {
        let result = check_template(&service, description, "decision: stop").unwrap();
        assert!(
            result.warnings.is_empty(),
            "description {description:?}: warnings {:?}",
            result.warnings
        );
        assert_eq!(
            result.errors.len(),
            1,
            "description {description:?}: errors {:?}",
            result.errors
        );
        assert_eq!(result.errors[0].severity, DiagnosticSeverity::Error);
        assert_eq!(result.errors[0].line, 0, "{description:?}");
        assert_eq!(result.errors[0].col, 0, "{description:?}");
        assert!(
            result.errors[0].message.contains(message_fragment),
            "description {description:?}: {}",
            result.errors[0].message
        );
    }
}

#[test]
fn save_template_creates_template_with_trimmed_fields_and_uuid_v4() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("templates");
    let service = FsTaskTemplateService::new(&dir);

    let saved = save_template(
        &service,
        save_request(
            None,
            "  New Template  ",
            TaskGroup::SetPiece,
            "  Take the set piece.  ",
            "decision: stop",
        ),
    )
    .unwrap();

    assert!(
        is_uuid_v4(&saved.id),
        "id must be lowercase UUID v4: {}",
        saved.id
    );
    assert_eq!(saved.name, "New Template");
    assert_eq!(saved.group, TaskGroup::SetPiece);
    assert_eq!(saved.description, "Take the set piece.");
    assert_eq!(saved.code, "decision: stop");
    assert!(dir.join(format!("{}.toml", saved.id)).is_file());

    assert_eq!(futures_list(&service).unwrap(), vec![saved]);
}

#[test]
fn save_template_creates_distinct_ids_into_existing_directory() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("templates");
    write_template(&dir, "existing", "play", "Existing", "decision: stop");
    let service = FsTaskTemplateService::new(&dir);

    let first = save_template(&service, create_request("First")).unwrap();
    let second = save_template(&service, create_request("Second")).unwrap();

    assert!(is_uuid_v4(&first.id));
    assert!(is_uuid_v4(&second.id));
    assert_ne!(first.id, second.id);
    assert_ne!(first.id, "existing");
    assert_ne!(second.id, "existing");
    let mut ids: Vec<String> = futures_list(&service)
        .unwrap()
        .into_iter()
        .map(|template| template.id)
        .collect();
    let mut expected = vec![first.id.clone(), second.id.clone(), "existing".to_string()];
    expected.sort();
    ids.sort();
    assert_eq!(ids, expected);
}

#[test]
fn save_template_creates_template_with_compiler_warnings() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("templates");
    let service = FsTaskTemplateService::new(&dir);

    let saved = save_template(
        &service,
        save_request(
            None,
            "Warning",
            TaskGroup::Play,
            "  {let unused_param = 3}  ",
            "let unused = 5\ndecision: stop",
        ),
    )
    .unwrap();

    assert_eq!(saved.name, "Warning");
    assert_eq!(saved.description, "{let unused_param = 3}");
    assert_eq!(futures_list(&service).unwrap(), vec![saved]);
}

#[test]
fn save_template_updates_existing_template_preserving_id_and_group() {
    let cases = [
        ("Alpha", TaskGroup::SetPiece, "decision: chase_ball"),
        ("ALPHA", TaskGroup::Play, "decision: stop"),
        ("Renamed", TaskGroup::SetPiece, "decision: stop"),
    ];

    for (new_name, new_group, new_code) in cases {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("templates");
        write_template(&dir, "alpha", "play", "Alpha", "decision: stop");
        let service = FsTaskTemplateService::new(&dir);

        let saved = save_template(
            &service,
            save_request(
                Some("alpha"),
                new_name,
                new_group,
                "  Updated description  ",
                new_code,
            ),
        )
        .unwrap();

        assert_eq!(saved.id, "alpha");
        assert_eq!(saved.name, new_name);
        assert_eq!(saved.group, new_group);
        assert_eq!(saved.description, "Updated description");
        assert_eq!(saved.code, new_code);
        assert_eq!(futures_list(&service).unwrap(), vec![saved]);
    }
}

#[test]
fn save_template_rejects_blank_names_without_touching_disk() {
    for name in ["", "   ", "\t\n"] {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("templates");
        write_template(&dir, "alpha", "play", "Alpha", "decision: stop");
        let before = snapshot_dir(&dir);
        let service = FsTaskTemplateService::new(&dir);

        for id in [None, Some("alpha")] {
            let result = save_template(
                &service,
                save_request(id, name, TaskGroup::Play, "desc", "decision: stop"),
            );
            assert!(
                matches!(result, Err(ServiceError::InvalidInput(_))),
                "name {name:?}, id {id:?}: expected InvalidInput, got {result:?}"
            );
            assert_eq!(snapshot_dir(&dir), before, "disk must stay unchanged");
        }
    }
}

#[test]
fn save_template_rejects_case_insensitive_duplicate_names() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("templates");
    write_template(&dir, "alpha", "play", "Alpha", "decision: stop");
    write_template(&dir, "beta", "setpiece", "Бета", "decision: stop");
    let before = snapshot_dir(&dir);
    let service = FsTaskTemplateService::new(&dir);

    let cases = [
        save_request(None, "  alpha  ", TaskGroup::Play, "", "decision: stop"),
        save_request(None, "бета", TaskGroup::Play, "", "decision: stop"),
        save_request(
            Some("beta"),
            " ALPHA ",
            TaskGroup::SetPiece,
            "",
            "decision: stop",
        ),
    ];

    for request in cases {
        let result = save_template(&service, request);
        assert!(
            matches!(result, Err(ServiceError::InvalidInput(_))),
            "expected InvalidInput, got {result:?}"
        );
        assert_eq!(snapshot_dir(&dir), before, "disk must stay unchanged");
    }
}

#[test]
fn save_template_rejects_invalid_and_nonexistent_ids() {
    for id in ["../x", "BadId", "", "with space"] {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("templates");
        write_template(&dir, "alpha", "play", "Alpha", "decision: stop");
        let before = snapshot_dir(&dir);
        let service = FsTaskTemplateService::new(&dir);

        let result = save_template(
            &service,
            save_request(Some(id), "Name", TaskGroup::Play, "", "decision: stop"),
        );
        assert!(
            matches!(result, Err(ServiceError::InvalidInput(_))),
            "id {id:?}: expected InvalidInput, got {result:?}"
        );
        assert_eq!(snapshot_dir(&dir), before, "disk must stay unchanged");
    }

    let tmp = tempfile::tempdir().unwrap();
    let existing_dir = tmp.path().join("existing");
    write_template(&existing_dir, "alpha", "play", "Alpha", "decision: stop");
    let existing_before = snapshot_dir(&existing_dir);
    let existing = FsTaskTemplateService::new(&existing_dir);
    let result = save_template(
        &existing,
        save_request(
            Some("missing"),
            "Name",
            TaskGroup::Play,
            "",
            "decision: stop",
        ),
    );
    assert!(
        matches!(result, Err(ServiceError::InvalidInput(_))),
        "expected InvalidInput, got {result:?}"
    );
    assert_eq!(snapshot_dir(&existing_dir), existing_before);

    let missing_dir = tmp.path().join("missing");
    let missing = FsTaskTemplateService::new(&missing_dir);
    let result = save_template(
        &missing,
        save_request(
            Some("missing"),
            "Name",
            TaskGroup::Play,
            "",
            "decision: stop",
        ),
    );
    assert!(
        matches!(result, Err(ServiceError::InvalidInput(_))),
        "expected InvalidInput, got {result:?}"
    );
    assert!(
        !missing_dir.exists(),
        "missing directory must not be created"
    );
}

#[test]
fn save_template_rejects_uncompilable_code_and_description_prefix() {
    let cases = [
        ("", "end if"),
        ("", "let a = nope1"),
        ("{let x = @}", "decision: stop"),
        ("{let distance = 5}", "decision: stop"),
    ];

    for (description, code) in cases {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("templates");
        write_template(&dir, "alpha", "play", "Alpha", "decision: stop");
        let before = snapshot_dir(&dir);
        let service = FsTaskTemplateService::new(&dir);

        let result = save_template(
            &service,
            save_request(Some("alpha"), "Name", TaskGroup::Play, description, code),
        );
        assert!(
            matches!(result, Err(ServiceError::InvalidInput(_))),
            "description {description:?}, code {code:?}: expected InvalidInput, got {result:?}"
        );
        assert_eq!(snapshot_dir(&dir), before, "disk must stay unchanged");

        let missing_dir = tmp.path().join("missing");
        let missing = FsTaskTemplateService::new(&missing_dir);
        let result = save_template(
            &missing,
            save_request(None, "Name", TaskGroup::Play, description, code),
        );
        assert!(
            matches!(result, Err(ServiceError::InvalidInput(_))),
            "missing dir: description {description:?}, code {code:?}: expected InvalidInput, got {result:?}"
        );
        assert!(
            !missing_dir.exists(),
            "missing directory must not be created"
        );
    }
}

#[test]
fn save_template_maps_storage_failures_without_touching_disk() {
    let tmp = tempfile::tempdir().unwrap();

    let corrupted = tmp.path().join("corrupted");
    fs::create_dir_all(&corrupted).unwrap();
    fs::write(corrupted.join("broken.toml"), "not valid toml ][").unwrap();
    let corrupted_before = snapshot_dir(&corrupted);
    let service = FsTaskTemplateService::new(&corrupted);
    let result = save_template(&service, create_request("New"));
    assert!(
        matches!(result, Err(ServiceError::Storage(_))),
        "corrupted directory: expected Storage, got {result:?}"
    );
    assert_eq!(snapshot_dir(&corrupted), corrupted_before);

    let blocker = tmp.path().join("blocker");
    fs::write(&blocker, "not a directory").unwrap();
    let unwritable_dir = blocker.join("templates");
    let service = FsTaskTemplateService::new(&unwritable_dir);
    let result = save_template(&service, create_request("New"));
    assert!(
        matches!(result, Err(ServiceError::Storage(_))),
        "unwritable path: expected Storage, got {result:?}"
    );
    assert!(blocker.is_file());
    assert!(!unwritable_dir.exists());
}
