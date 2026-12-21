use std::path::PathBuf;

use crate::config::resolve_teams_dir;

#[test]
fn resolves_default_when_unset_or_blank() {
    for value in [None, Some(""), Some("   ")] {
        assert_eq!(
            resolve_teams_dir(value),
            PathBuf::from("./teams"),
            "value {value:?} must fall back to ./teams"
        );
    }
}

#[test]
fn resolves_custom_path() {
    assert_eq!(
        resolve_teams_dir(Some("/custom/teams")),
        PathBuf::from("/custom/teams")
    );
}
