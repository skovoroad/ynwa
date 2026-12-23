use crate::validate_team_id;

#[test]
fn accepts_latin_letters_digits_spaces_hyphens_and_underscores() {
    for team_id in [
        "arsenal",
        "Arsenal",
        "Team 2",
        "ABC 123",
        "A",
        "123",
        "Arsenal 2024",
        "team_1",
        "team-2",
        "Team_A-2 2024",
    ] {
        assert_eq!(validate_team_id(team_id), Ok(()), "team_id {team_id:?}");
    }
}

#[test]
fn rejects_empty_blank_and_disallowed_characters() {
    let cases = [
        ("", "empty"),
        (" ", "single space"),
        ("   ", "spaces only"),
        (".", "dot"),
        ("..", "double dot"),
        ("../other", "path traversal"),
        ("a/b", "slash"),
        ("a\\b", "backslash"),
        ("arsenal!", "punctuation"),
        ("Команда", "cyrillic"),
        ("Team\t2", "tab"),
        ("Team\n2", "newline"),
    ];

    for (team_id, label) in cases {
        let error = validate_team_id(team_id).expect_err(label);
        assert!(
            error.contains("invalid team_id"),
            "{label}: unexpected error: {error}"
        );
    }
}
