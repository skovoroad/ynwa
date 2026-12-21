use std::fs;

use crate::{FsTeamService, ServiceError, TeamService, TeamSummary};

#[test]
fn list_teams_sorts_by_id_and_reads_display_name() {
    let tmp = tempfile::tempdir().unwrap();
    fs::create_dir_all(tmp.path().join("zeta")).unwrap();
    fs::write(
        tmp.path().join("zeta/meta.toml"),
        "display_name = \"Zeta United\"",
    )
    .unwrap();
    fs::create_dir_all(tmp.path().join("alpha")).unwrap();

    let service = FsTeamService::new(tmp.path());
    let teams = futures_list(&service).unwrap();

    assert_eq!(
        teams,
        vec![
            TeamSummary {
                team_id: "alpha".to_string(),
                display_name: "alpha".to_string(),
            },
            TeamSummary {
                team_id: "zeta".to_string(),
                display_name: "Zeta United".to_string(),
            },
        ]
    );
}

#[test]
fn list_teams_returns_empty_list_for_empty_directory() {
    let tmp = tempfile::tempdir().unwrap();
    let service = FsTeamService::new(tmp.path());

    assert_eq!(futures_list(&service).unwrap(), vec![]);
}

#[test]
fn list_teams_reports_missing_directory_without_panicking() {
    let tmp = tempfile::tempdir().unwrap();
    let missing = tmp.path().join("does-not-exist");
    let service = FsTeamService::new(&missing);

    let result = futures_list(&service);
    assert!(
        matches!(result, Err(ServiceError::Storage(_))),
        "expected Storage error, got {result:?}"
    );
}

fn futures_list(service: &FsTeamService) -> Result<Vec<TeamSummary>, ServiceError> {
    futures::executor::block_on(service.list_teams())
}
