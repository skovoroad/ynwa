import { describe, expect, it } from 'vitest';
import type {
  PlayerStaticAttributes,
  SkillBudgetRules,
  TeamPlayer,
} from '../api/types';
import {
  SKILL_IDS,
  SKILL_LEVEL_COLORS,
  SKILL_MAX,
  SKILL_MIN,
  SKILL_STEP,
  SKILL_TIERS,
  buildSkillSegments,
  getMaxTeamCost,
  getPlayerSkillCost,
  getSkillColor,
  getSkillCumulativeCost,
  getSkillStepCost,
  getSkillTeamCost,
  getSkillTierIndex,
  getTeamSkillCost,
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
    expect(SKILL_MIN).toBe(10);
    expect(SKILL_MAX).toBe(100);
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

describe('buildSkillSegments', () => {
  it.each([
    [0, 0],
    [10, 1],
    [50, 5],
    [85, 8],
    [100, 10],
    [105, 10],
  ])(
    'builds 10 segments for value %i with %i filled',
    (value, filledCount) => {
      const segments = buildSkillSegments(value);

      expect(segments).toHaveLength(10);
      expect(segments.map((segment) => segment.tier)).toEqual([
        10, 20, 30, 40, 50, 60, 70, 80, 90, 100,
      ]);
      expect(segments.map((segment) => segment.filled)).toEqual(
        SKILL_TIERS.map((tier) => value >= tier),
      );
      expect(segments.filter((segment) => segment.filled)).toHaveLength(
        filledCount,
      );
      expect(segments.map((segment) => segment.color)).toEqual(
        SKILL_LEVEL_COLORS,
      );
    },
  );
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
    handlers: {
      i_have_ball: '',
      ball_is_free: '',
      team_has_ball: '',
      opponent_has_ball: '',
      i_have_set_piece: '',
      team_has_set_piece: '',
      opponent_has_set_piece: '',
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

  it('computes per-skill team cost and total team cost', () => {
    const rules = rulesFixture();
    const players = playersFixture();

    expect(getSkillTeamCost(players, 'speed_rate', rules)).toBe(36);
    expect(getSkillTeamCost(players, 'reaction_rate', rules)).toBe(5);
    expect(getTeamSkillCost(players, rules)).toBe(69);
  });

  it('computes the theoretical maximum team cost from the rules table', () => {
    const rules = rulesFixture();

    expect(getMaxTeamCost(11, rules)).toBe(1705);
    expect(getMaxTeamCost(2, rules)).toBe(310);
  });
});
