use super::*;

#[test]
fn skill_cost_valid_values() {
    let cases = [
        (10, 0),
        (20, 1),
        (30, 2),
        (40, 3),
        (50, 5),
        (60, 7),
        (70, 11),
        (80, 15),
        (90, 23),
        (100, 31),
    ];
    for (value, expected) in cases {
        assert_eq!(skill_cost(value), Ok(expected), "value = {value}");
    }
}

#[test]
fn skill_cost_rejects_invalid_values() {
    let cases = [0, 1, 9, 11, 15, 45, 55, 99, 101, 110, u32::MAX];
    for value in cases {
        assert_eq!(
            skill_cost(value),
            Err(SkillBudgetError::InvalidSkillValue { value }),
            "value = {value}"
        );
    }
}

#[test]
fn skill_cost_table_is_consistent() {
    let table = skill_cost_table();
    assert_eq!(table.len(), 10);
    let mut running = 0u32;
    for (index, entry) in table.iter().enumerate() {
        let expected_value = 10 + index as u32 * 10;
        assert_eq!(entry.value, expected_value);
        running += entry.step_cost;
        assert_eq!(entry.cumulative_cost, running, "value = {}", entry.value);
        assert_eq!(
            skill_cost(entry.value),
            Ok(entry.cumulative_cost),
            "value = {}",
            entry.value
        );
    }
}

fn player(values: [u32; 5]) -> PlayerStatic {
    PlayerStatic {
        name: "player".to_string(),
        reaction_rate: values[0],
        speed_rate: values[1],
        tackle_rate: values[2],
        shot_power: values[3],
        shot_accuracy: values[4],
    }
}

fn roster(count: usize, values: [u32; 5]) -> Vec<PlayerStatic> {
    (0..count)
        .map(|index| PlayerStatic {
            name: format!("player-{index}"),
            ..player(values)
        })
        .collect()
}

#[test]
fn player_cost_sums_all_five_skills() {
    let cases = [
        ([10, 10, 10, 10, 10], 0),
        ([50, 50, 50, 50, 50], 25),
        ([90, 50, 50, 50, 50], 43),
        ([100, 100, 100, 100, 100], 155),
    ];
    for (values, expected) in cases {
        assert_eq!(
            player_cost(&player(values)),
            Ok(expected),
            "values = {values:?}"
        );
    }
}

#[test]
fn player_cost_rejects_any_invalid_field() {
    let base = [50, 50, 50, 50, 50];
    let cases = [(0, 45), (1, 0), (2, 105), (3, 45), (4, 105)];
    for (field, invalid) in cases {
        let mut values = base;
        values[field] = invalid;
        assert_eq!(
            player_cost(&player(values)),
            Err(SkillBudgetError::InvalidSkillValue { value: invalid }),
            "field = {field}"
        );
    }
}

#[test]
fn team_cost_sums_roster() {
    assert_eq!(team_cost(&[]), Ok(0));

    let single = vec![player([50, 50, 50, 50, 50])];
    assert_eq!(team_cost(&single), Ok(25));

    assert_eq!(team_cost(&roster(11, [50, 50, 50, 50, 50])), Ok(275));
    assert_eq!(team_cost(&roster(11, [100, 100, 100, 100, 100])), Ok(1705));

    let mut invalid_roster = roster(11, [50, 50, 50, 50, 50]);
    invalid_roster[5].tackle_rate = 45;
    assert_eq!(
        team_cost(&invalid_roster),
        Err(SkillBudgetError::InvalidSkillValue { value: 45 })
    );
}

#[test]
fn validate_team_budget_capped_boundaries() {
    let below = roster(11, [50, 50, 50, 50, 50]);
    assert_eq!(validate_team_budget(&below, Some(300)), Ok(275));

    let equal = roster(12, [50, 50, 50, 50, 50]);
    assert_eq!(validate_team_budget(&equal, Some(300)), Ok(300));

    let mut over = roster(12, [50, 50, 50, 50, 50]);
    over.push(player([20, 10, 10, 10, 10]));
    assert_eq!(
        validate_team_budget(&over, Some(300)),
        Err(SkillBudgetError::BudgetExceeded {
            spent: 301,
            limit: 300,
        })
    );

    assert_eq!(validate_team_budget(&[], Some(0)), Ok(0));
    assert_eq!(
        validate_team_budget(&[player([20, 10, 10, 10, 10])], Some(0)),
        Err(SkillBudgetError::BudgetExceeded { spent: 1, limit: 0 })
    );
}

#[test]
fn validate_team_budget_unlimited() {
    let maxed = roster(11, [100, 100, 100, 100, 100]);
    assert_eq!(validate_team_budget(&maxed, None), Ok(1705));

    let mut invalid_roster = roster(11, [50, 50, 50, 50, 50]);
    invalid_roster[3].shot_power = 45;
    assert_eq!(
        validate_team_budget(&invalid_roster, None),
        Err(SkillBudgetError::InvalidSkillValue { value: 45 })
    );
}
