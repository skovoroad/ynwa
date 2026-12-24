use std::collections::HashSet;

use crate::contracts::ServiceError;

pub(crate) fn validate_roster_numbers(numbers: &[u32]) -> Result<(), ServiceError> {
    if numbers.len() != 11 {
        return Err(ServiceError::InvalidInput(format!(
            "team must have exactly 11 players, found {}",
            numbers.len()
        )));
    }
    let mut seen_numbers = HashSet::new();
    for &number in numbers {
        if !(1..=11).contains(&number) {
            return Err(ServiceError::InvalidInput(format!(
                "player {number}: tactical number must be in 1..=11"
            )));
        }
        if !seen_numbers.insert(number) {
            return Err(ServiceError::InvalidInput(format!(
                "duplicate player number {number}"
            )));
        }
    }
    Ok(())
}
