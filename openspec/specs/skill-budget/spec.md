# skill-budget Specification

## Purpose
Defines progressive skill pricing and standalone team budget validation over player attributes and team rosters, independent of match simulation.

## Requirements

### Requirement: Progressive Discrete Skill Cost
The core skill budget module SHALL accept only discrete skill values from `10` to `100` in steps of `10` and compute each skill's point cost using the progressive doubling-zone scale (`10 -> 40`: `1` per `+10`, `40 -> 60`: `2` per `+10`, `60 -> 80`: `4` per `+10`, `80 -> 100`: `8` per `+10`, with base value `10` costing `0`).

#### Scenario: Skill cost for valid discrete values
- **WHEN** the caller computes the cost for each valid skill value `10, 20, 30, 40, 50, 60, 70, 80, 90, 100`
- **THEN** the returned costs MUST be `0, 1, 2, 3, 5, 7, 11, 15, 23, 31` respectively

#### Scenario: Skill cost rejects out-of-range or non-multiple-of-10 values
- **WHEN** the caller computes the cost for a skill value below `10`, above `100`, or not divisible by `10` (such as `0`, `9`, `15`, `55`, `101`)
- **THEN** the function MUST return an invalid-skill error reporting the offending value

#### Scenario: Skill cost table matches progressive scale
- **WHEN** the caller requests the skill cost table
- **THEN** it MUST return all 10 valid `(value, step_cost, cumulative_cost)` entries in ascending order from `10` to `100` consistent with individual skill cost calculations

### Requirement: Player and Team Cost Aggregation
The core skill budget module SHALL compute a player's total cost from `PlayerSkills` as the sum of costs of all five discrete skills (`reaction_rate`, `speed_rate`, `tackle_rate`, `shot_power`, `shot_accuracy`), and a team's total cost as the sum of player costs across a `&[PlayerSkills]` slice without requiring player metadata such as names.

#### Scenario: Player cost sums all five static skills
- **WHEN** the caller computes the cost of a `PlayerSkills` value with valid discrete skills (for example `reaction_rate = 90`, `speed_rate = 50`, `tackle_rate = 50`, `shot_power = 50`, `shot_accuracy = 50`)
- **THEN** the returned cost MUST equal the exact sum of the five individual skill costs (`23 + 5 + 5 + 5 + 5 = 43`)

#### Scenario: Player cost propagates invalid skill error
- **WHEN** the caller computes the cost of a `PlayerSkills` value that has at least one invalid skill value (out of `10..=100` or not divisible by `10`)
- **THEN** the function MUST return an invalid-skill error without silently clamping or rounding the value

#### Scenario: Team cost sums all players in the roster
- **WHEN** the caller computes the cost of a `&[PlayerSkills]` slice with valid discrete skills (for example 11 players each having all five skills set to `50`)
- **THEN** the returned cost MUST equal the exact sum of all player costs (`11 * 25 = 275`)

### Requirement: Standalone Team Budget Validation
The core skill budget module SHALL provide a standalone validation function that checks a `&[PlayerSkills]` roster slice against an arbitrary `Option<u32>` budget (`Some(limit)` for a capped budget, `None` for unlimited) without coupling budget checks to match simulation (`World`) or player identity metadata.

#### Scenario: Budget validation passes when team cost is within or equal to numeric limit
- **WHEN** the caller validates a `&[PlayerSkills]` slice whose total cost is less than or equal to `Some(limit)` (for example `275` against `Some(300)`, or `300` against `Some(300)`)
- **THEN** validation MUST succeed and return the total spent points

#### Scenario: Budget validation rejects team when cost exceeds numeric limit
- **WHEN** the caller validates a `&[PlayerSkills]` slice whose total cost exceeds `Some(limit)` (for example `305` against `Some(300)`)
- **THEN** validation MUST fail with a budget-exceeded error containing both `spent` (`305`) and `limit` (`300`)

#### Scenario: Budget validation passes for unlimited budget with valid skills
- **WHEN** the caller validates a `&[PlayerSkills]` slice of valid discrete skills (including all skills set to `100`, total `1705`) against `None`
- **THEN** validation MUST succeed and return the total spent points (`1705`)

#### Scenario: Budget validation rejects invalid skills even when budget is unlimited
- **WHEN** the caller validates a `&[PlayerSkills]` slice containing an invalid skill value against `None`
- **THEN** validation MUST fail with an invalid-skill error
