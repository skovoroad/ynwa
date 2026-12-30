/// Validates a task template identifier: non-empty and limited to ASCII
/// lowercase letters, digits, hyphens, and underscores.
pub fn validate_template_id(id: &str) -> Result<(), String> {
    let valid = !id.is_empty()
        && id
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || matches!(ch, '-' | '_'));
    if valid {
        Ok(())
    } else {
        Err(format!(
            "invalid template_id '{id}': must contain only lowercase Latin letters, digits, hyphens, and underscores"
        ))
    }
}
