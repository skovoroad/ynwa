import { describe, expect, it } from 'vitest';
import type {
  PlayerStaticAttributes,
  SkillBudgetRules,
  TeamDetails,
  TeamPlayer,
} from '../api/types';
import {
  SKILL_IDS,
  SKILL_LEVEL_COLORS,
  SKILL_STEP,
  SKILL_TIERS,
  canSelectSkillTier,
  getMaxTeamCost,
  getPlayerSkillCost,
  getSkillColor,
  getSkillCumulativeCost,
  getSkillStepCost,
  getSkillTierIndex,
  getTeamSkillCost,
  updatePlayerSkill,
} from './skillsModel';

function attributesFixture(): PlayerStaticAttributes {
  return {
    reaction_rate: 50,
    speed_rate: 50,
    tackle_rate: 50,
    shot_power: 50,
    shot_accuracy: 50,
  };
}

describe('skills model constants', () => {
  it('defines all 5 player static attributes in canonical order', () => {
    expect(SKILL_IDS).toEqual([
      'speed_rate',
      'reaction_rate',
      'tackle_rate',
      'shot_power',
      'shot_accuracy',
    ]);
    expect([...SKILL_IDS].sort()).toEqual(
      Object.keys(attributesFixture()).sort(),
    );
  });

  it('defines the 10-tier scale constants', () => {
    expect(SKILL_STEP).toBe(10);
    expect(SKILL_TIERS).toEqual([10, 20, 30, 40, 50, 60, 70, 80, 90, 100]);
  });

  it('defines the 10-tier palette with tier 50 matching the IDE accent', () => {
    expect(SKILL_LEVEL_COLORS).toHaveLength(10);
    expect(SKILL_LEVEL_COLORS[4]).toBe('#10b981');
    expect(new Set(SKILL_LEVEL_COLORS).size).toBe(10);
  });
});

describe('getSkillTierIndex', () => {
  it.each([
    [10, 0],
    [20, 1],
    [30, 2],
    [40, 3],
    [50, 4],
    [60, 5],
    [70, 6],
    [80, 7],
    [90, 8],
    [100, 9],
    [19, 0],
    [55, 4],
    [99, 8],
    [0, 0],
    [-10, 0],
    [150, 9],
    [Number.NaN, 0],
    [Number.POSITIVE_INFINITY, 9],
    [Number.NEGATIVE_INFINITY, 0],
  ])('maps %s to tier index %i', (value, expected) => {
    expect(getSkillTierIndex(value)).toBe(expected);
  });
});

describe('getSkillColor', () => {
  it.each([
    [10, '#475569'],
    [20, '#5c7085'],
    [30, '#2e6f6a'],
    [40, '#0d9488'],
    [50, '#10b981'],
    [60, '#34d399'],
    [70, '#38bdf8'],
    [80, '#60a5fa'],
    [90, '#f59e0b'],
    [100, '#f43f5e'],
    [19, '#475569'],
    [55, '#10b981'],
    [99, '#f59e0b'],
    [-10, '#475569'],
    [150, '#f43f5e'],
    [Number.NaN, '#475569'],
    [Number.POSITIVE_INFINITY, '#f43f5e'],
    [Number.NEGATIVE_INFINITY, '#475569'],
  ])('maps %s to palette color %s', (value, expected) => {
    expect(getSkillColor(value)).toBe(expected);
  });
});

function rulesFixture(): SkillBudgetRules {
  const costs = [
    [10, 0, 0],
    [20, 1, 1],
    [30, 1, 2],
    [40, 1, 3],
    [50, 2, 5],
    [60, 2, 7],
    [70, 4, 11],
    [80, 4, 15],
    [90, 8, 23],
    [100, 8, 31],
  ] as const;
  return {
    preset_budgets: [300, 500, 750, 1000, null],
    cost_table: costs.map(([value, step_cost, cumulative_cost]) => ({
      value,
      step_cost,
      cumulative_cost,
    })),
  };
}

function teamFixture(): TeamDetails {
  return {
    team_id: 'arsenal',
    display_name: 'Arsenal',
    skill_budget: 500,
    players: playersFixture(),
  };
}

function playersFixture(): TeamPlayer[] {
  const make = (
    number: number,
    values: Partial<PlayerStaticAttributes>,
  ): TeamPlayer => ({
    number,
    name: `Player ${number}`,
    static_attributes: { ...attributesFixture(), ...values },
    play_positions: {},
    set_piece_positions: {},
    tasks: {
      i_have_ball: { kind: 'code', code: '' },
      ball_is_free: { kind: 'code', code: '' },
      team_has_ball: { kind: 'code', code: '' },
      opponent_has_ball: { kind: 'code', code: '' },
      i_have_set_piece: { kind: 'code', code: '' },
      team_has_set_piece: { kind: 'code', code: '' },
      opponent_has_set_piece: { kind: 'code', code: '' },
    },
  });
  return [
    make(1, { speed_rate: 100, reaction_rate: 10, tackle_rate: 50 }),
    make(2, { speed_rate: 50, shot_power: 60, shot_accuracy: 20 }),
  ];
}

describe('skill cost helpers driven by SkillBudgetRules', () => {
  it.each([
    [10, 0, 0],
    [20, 1, 1],
    [30, 2, 1],
    [40, 3, 1],
    [50, 5, 2],
    [60, 7, 2],
    [70, 11, 4],
    [80, 15, 4],
    [90, 23, 8],
    [100, 31, 8],
  ])(
    'looks up cumulative and step cost for skill value %i as %i and %i',
    (value, expectedCumulative, expectedStep) => {
      const rules = rulesFixture();

      expect(getSkillCumulativeCost(rules, value)).toBe(expectedCumulative);
      expect(getSkillStepCost(rules, value)).toBe(expectedStep);
    },
  );

  it('uses custom rules cost table values instead of hardcoded constants', () => {
    const rules: SkillBudgetRules = {
      preset_budgets: [null],
      cost_table: [{ value: 10, step_cost: 7, cumulative_cost: 42 }],
    };

    expect(getSkillCumulativeCost(rules, 10)).toBe(42);
    expect(getSkillStepCost(rules, 10)).toBe(7);
  });

  it('sums player cost across all five skills', () => {
    const rules = rulesFixture();

    expect(getPlayerSkillCost(attributesFixture(), rules)).toBe(25);
    expect(
      getPlayerSkillCost(
        {
          speed_rate: 100,
          reaction_rate: 10,
          tackle_rate: 10,
          shot_power: 10,
          shot_accuracy: 10,
        },
        rules,
      ),
    ).toBe(31);
  });

  it('computes total team cost across all players and skills', () => {
    const rules = rulesFixture();
    const players = playersFixture();

    expect(getTeamSkillCost(players, rules)).toBe(69);
  });

  it('computes the theoretical maximum team cost from the rules table', () => {
    const rules = rulesFixture();

    expect(getMaxTeamCost(11, rules)).toBe(1705);
    expect(getMaxTeamCost(2, rules)).toBe(310);
  });
});

describe('updatePlayerSkill', () => {
  it.each(SKILL_IDS)(
    'updates %s for the target player across boundary tiers 10 and 100',
    (skillId) => {
      for (const value of [10, 100]) {
        const team = teamFixture();
        const originalValue = team.players[1].static_attributes[skillId];

        const updated = updatePlayerSkill(team, 2, skillId, value);

        const player = updated.players.find((candidate) => candidate.number === 2)!;
        expect(player.static_attributes[skillId]).toBe(value);
        expect(team.players[1].static_attributes[skillId]).toBe(originalValue);
      }
    },
  );

  it('updates only the target player skill and preserves every other player and field', () => {
    const team = teamFixture();
    const original = structuredClone(team);

    const updated = updatePlayerSkill(team, 2, 'shot_power', 100);

    expect(updated).not.toBe(team);
    expect(updated.players).not.toBe(team.players);
    expect(updated.players[1]).not.toBe(team.players[1]);
    expect(updated.players[1].static_attributes).not.toBe(
      team.players[1].static_attributes,
    );
    expect(updated.players[1].static_attributes).toEqual({
      ...original.players[1].static_attributes,
      shot_power: 100,
    });
    expect(updated.players[0]).toEqual(original.players[0]);
    expect(updated).toMatchObject({
      team_id: original.team_id,
      display_name: original.display_name,
      skill_budget: original.skill_budget,
    });
    expect(team).toEqual(original);
  });

  it('is a no-op when the value is unchanged', () => {
    const team = teamFixture();
    const original = structuredClone(team);

    const updated = updatePlayerSkill(team, 1, 'reaction_rate', 10);

    expect(updated).toEqual(original);
    expect(team).toEqual(original);
  });

  it('is a no-op when the player number is missing', () => {
    const team = teamFixture();
    const original = structuredClone(team);

    const updated = updatePlayerSkill(team, 99, 'speed_rate', 100);

    expect(updated).toEqual(original);
    expect(team).toEqual(original);
  });
});

function tierPlayer(
  number: number,
  values: Partial<PlayerStaticAttributes> = {},
): TeamPlayer {
  return {
    number,
    name: `Player ${number}`,
    static_attributes: { ...attributesFixture(), ...values },
    play_positions: {},
    set_piece_positions: {},
    tasks: {
      i_have_ball: { kind: 'code', code: '' },
      ball_is_free: { kind: 'code', code: '' },
      team_has_ball: { kind: 'code', code: '' },
      opponent_has_ball: { kind: 'code', code: '' },
      i_have_set_piece: { kind: 'code', code: '' },
      team_has_set_piece: { kind: 'code', code: '' },
      opponent_has_set_piece: { kind: 'code', code: '' },
    },
  };
}

function tierTeam(
  players: TeamPlayer[],
  skillBudget: number | null,
): TeamDetails {
  return {
    team_id: 'arsenal',
    display_name: 'Arsenal',
    skill_budget: skillBudget,
    players,
  };
}

describe('canSelectSkillTier', () => {
  const rules = rulesFixture();

  it.each<[string, number | null, number, number]>([
    ['exact cap', 51, 50, 100],
    ['over cap by one point', 50, 50, 100],
    ['affordable under cap', 100, 50, 100],
    ['current tier at exact cap', 25, 50, 50],
    ['reducing skill frees budget', 25, 100, 10],
    ['unlimited budget allows max tier', null, 10, 100],
  ])('handles %s', (_label, budget, currentTier, targetTier) => {
    const player = tierPlayer(1, {
      speed_rate: currentTier as PlayerStaticAttributes['speed_rate'],
    });
    const team = tierTeam([player], budget);
    const result = canSelectSkillTier(
      team,
      1,
      'speed_rate',
      targetTier,
      rules,
    );
    const otherSkills =
      getTeamSkillCost([player], rules) -
      getSkillCumulativeCost(rules, currentTier);
    const expected =
      budget === null ||
      otherSkills + getSkillCumulativeCost(rules, targetTier) <= budget;
    expect(result).toBe(expected);
  });

  it('enforces a zero budget against any priced skill tier', () => {
    const freePlayer = tierPlayer(1, {
      speed_rate: 10,
      reaction_rate: 10,
      tackle_rate: 10,
      shot_power: 10,
      shot_accuracy: 10,
    });
    const team = tierTeam([freePlayer], 0);
    expect(canSelectSkillTier(team, 1, 'speed_rate', 10, rules)).toBe(true);
    expect(canSelectSkillTier(team, 1, 'speed_rate', 20, rules)).toBe(false);
    expect(canSelectSkillTier(team, 1, 'speed_rate', 100, rules)).toBe(false);
  });

  it('returns false for a missing player in a capped team and true for an unlimited team', () => {
    expect(
      canSelectSkillTier(tierTeam([tierPlayer(1)], 500), 99, 'speed_rate', 100, rules),
    ).toBe(false);
    expect(
      canSelectSkillTier(tierTeam([tierPlayer(1)], null), 99, 'speed_rate', 100, rules),
    ).toBe(true);
  });

  it('accounts for every player on the team when computing remaining budget', () => {
    const team = tierTeam([tierPlayer(1), tierPlayer(2)], 56);
    const baseCost = getTeamSkillCost(team.players, rules);
    expect(baseCost).toBe(50);
    expect(canSelectSkillTier(team, 1, 'speed_rate', 70, rules)).toBe(
      baseCost - 5 + 11 <= 56,
    );
    expect(canSelectSkillTier(team, 1, 'speed_rate', 80, rules)).toBe(
      baseCost - 5 + 15 <= 56,
    );
    expect(canSelectSkillTier(team, 1, 'speed_rate', 70, rules)).toBe(true);
    expect(canSelectSkillTier(team, 1, 'speed_rate', 80, rules)).toBe(false);
  });
});
