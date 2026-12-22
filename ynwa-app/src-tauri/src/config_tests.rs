use std::path::{Path, PathBuf};

use crate::config::{resolve_app_paths, resolve_preambles_dir, resolve_teams_dir};

#[test]
fn resolves_default_teams_dir_when_unset_or_blank() {
    let expected = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../teams");
    for value in [None, Some(""), Some("   ")] {
        assert_eq!(
            resolve_teams_dir(value),
            expected,
            "value {value:?} must fall back to the repository teams directory"
        );
    }
}

#[test]
fn resolves_custom_teams_path() {
    assert_eq!(
        resolve_teams_dir(Some("/custom/teams")),
        PathBuf::from("/custom/teams")
    );
}

#[test]
fn resolves_default_preambles_dir_when_unset_or_blank() {
    let expected = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ynwa-scripts/preambles");
    for value in [None, Some(""), Some("   ")] {
        assert_eq!(
            resolve_preambles_dir(value),
            expected,
            "value {value:?} must fall back to the repository preambles directory"
        );
    }
}

#[test]
fn resolves_custom_preambles_path() {
    assert_eq!(
        resolve_preambles_dir(Some("/custom/preambles")),
        PathBuf::from("/custom/preambles")
    );
}

#[test]
fn resolves_app_paths_together() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let expected_default = crate::config::AppPaths {
        teams_dir: repo_root.join("../../teams"),
        preambles_dir: repo_root.join("../../ynwa-scripts/preambles"),
    };

    assert_eq!(resolve_app_paths(None, None), expected_default);
    assert_eq!(resolve_app_paths(Some("   "), Some("")), expected_default);

    assert_eq!(
        resolve_app_paths(Some("/custom/teams"), Some("/custom/preambles")),
        crate::config::AppPaths {
            teams_dir: PathBuf::from("/custom/teams"),
            preambles_dir: PathBuf::from("/custom/preambles"),
        }
    );
}
