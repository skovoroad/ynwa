import type { PlayerStaticAttributes } from '../api/types';

export type SkillId = keyof PlayerStaticAttributes;

export const SKILL_IDS: readonly SkillId[] = [
  'speed_rate',
  'reaction_rate',
  'tackle_rate',
  'shot_power',
  'shot_accuracy',
];

export const SKILL_MIN = 10;
export const SKILL_MAX = 100;
export const SKILL_STEP = 10;

export const SKILL_TIERS = [
  10, 20, 30, 40, 50, 60, 70, 80, 90, 100,
] as const;

export const SKILL_LEVEL_COLORS: readonly string[] = [
  '#475569',
  '#5c7085',
  '#2e6f6a',
  '#0d9488',
  '#10b981',
  '#34d399',
  '#38bdf8',
  '#60a5fa',
  '#f59e0b',
  '#f43f5e',
];

export interface SkillSegment {
  tier: number;
  filled: boolean;
  color: string;
}

export function getSkillTierIndex(value: number): number {
  if (Number.isNaN(value)) {
    return 0;
  }
  const raw = Math.floor(value / SKILL_STEP) - 1;
  return Math.max(0, Math.min(SKILL_LEVEL_COLORS.length - 1, raw));
}

export function getSkillColor(value: number): string {
  return SKILL_LEVEL_COLORS[getSkillTierIndex(value)];
}

export function buildSkillSegments(value: number): SkillSegment[] {
  return SKILL_TIERS.map((tier, index) => ({
    tier,
    filled: value >= tier,
    color: SKILL_LEVEL_COLORS[index],
  }));
}
