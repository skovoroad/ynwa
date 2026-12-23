/// Validates a team identifier against the stage-one naming rule: non-blank
/// and limited to Latin letters, digits, spaces, hyphens, and underscores.
pub fn validate_team_id(team_id: &str) -> Result<(), String> {
    let valid = !team_id.trim().is_empty()
        && team_id
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, ' ' | '-' | '_'));
    if valid {
        Ok(())
    } else {
        Err(format!(
            "invalid team_id '{team_id}': must contain only Latin letters, digits, spaces, hyphens, and underscores"
        ))
    }
}
