import { describe, expect, it } from 'vitest';
import type { PlayerStaticAttributes } from '../api/types';
import {
  SKILL_IDS,
  SKILL_LEVEL_COLORS,
  SKILL_MAX,
  SKILL_MIN,
  SKILL_STEP,
  SKILL_TIERS,
  buildSkillSegments,
  getSkillColor,
  getSkillTierIndex,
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
