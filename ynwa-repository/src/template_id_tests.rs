use crate::validate_template_id;

#[test]
fn accepts_lowercase_letters_digits_hyphens_and_underscores() {
    for template_id in ["press_or_attack", "a-1_b", "0", "run-to-zone", "_", "a"] {
        assert_eq!(
            validate_template_id(template_id),
            Ok(()),
            "template_id {template_id:?}"
        );
    }
}

#[test]
fn rejects_empty_uppercase_whitespace_path_and_non_ascii_ids() {
    let cases = [
        ("", "empty"),
        ("  ", "spaces only"),
        ("\t", "tab"),
        ("Upper", "uppercase"),
        ("Press_or_attack", "leading uppercase"),
        ("has space", "space"),
        ("a\nb", "newline"),
        ("../escape", "path traversal"),
        ("a/b", "slash"),
        ("a\\b", "backslash"),
        ("name.toml", "dot"),
        (".", "single dot"),
        ("шаблон", "non-ascii"),
    ];

    for (template_id, label) in cases {
        let error = validate_template_id(template_id).expect_err(label);
        assert!(
            error.contains("invalid template_id"),
            "{label}: unexpected error: {error}"
        );
    }
}
