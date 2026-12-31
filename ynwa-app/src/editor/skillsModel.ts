import type {
  PlayerStaticAttributes,
  SkillBudgetRules,
  SkillCostEntry,
  TeamDetails,
  TeamPlayer,
} from '../api/types';

export type SkillId = keyof PlayerStaticAttributes;

export const SKILL_IDS: readonly SkillId[] = [
  'speed_rate',
  'reaction_rate',
  'tackle_rate',
  'shot_power',
  'shot_accuracy',
];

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

function findSkillCostEntry(
  rules: SkillBudgetRules,
  value: number,
): SkillCostEntry | undefined {
  if (rules.cost_table.length === 0) {
    return undefined;
  }
  const exact = rules.cost_table.find((entry) => entry.value === value);
  if (exact) {
    return exact;
  }
  const lower = rules.cost_table
    .filter((entry) => entry.value <= value)
    .reduce<SkillCostEntry | undefined>(
      (best, entry) =>
        best === undefined || entry.value > best.value ? entry : best,
      undefined,
    );
  return lower ?? rules.cost_table[0];
}

export function getSkillCumulativeCost(
  rules: SkillBudgetRules,
  value: number,
): number {
  return findSkillCostEntry(rules, value)?.cumulative_cost ?? 0;
}

export function getSkillStepCost(
  rules: SkillBudgetRules,
  value: number,
): number {
  return findSkillCostEntry(rules, value)?.step_cost ?? 0;
}

export function getPlayerSkillCost(
  attributes: PlayerStaticAttributes,
  rules: SkillBudgetRules,
): number {
  return SKILL_IDS.reduce(
    (total, skillId) =>
      total + getSkillCumulativeCost(rules, attributes[skillId]),
    0,
  );
}

export function getTeamSkillCost(
  players: readonly TeamPlayer[],
  rules: SkillBudgetRules,
): number {
  return players.reduce(
    (total, player) => total + getPlayerSkillCost(player.static_attributes, rules),
    0,
  );
}

export function getMaxTeamCost(
  playerCount: number,
  rules: SkillBudgetRules,
): number {
  const maxSkillCost = rules.cost_table.reduce(
    (max, entry) => Math.max(max, entry.cumulative_cost),
    0,
  );
  return playerCount * SKILL_IDS.length * maxSkillCost;
}

export function canSelectSkillTier(
  team: TeamDetails,
  playerNumber: number,
  skillId: SkillId,
  tier: number,
  rules: SkillBudgetRules,
): boolean {
  if (team.skill_budget === null) {
    return true;
  }
  const player = team.players.find(
    (candidate) => candidate.number === playerNumber,
  );
  if (!player) {
    return false;
  }
  const currentTeamCost = getTeamSkillCost(team.players, rules);
  const currentSkillCost = getSkillCumulativeCost(
    rules,
    player.static_attributes[skillId],
  );
  const targetSkillCost = getSkillCumulativeCost(rules, tier);
  return (
    currentTeamCost - currentSkillCost + targetSkillCost <= team.skill_budget
  );
}

export function updatePlayerSkill(
  team: TeamDetails,
  playerNumber: number,
  skillId: SkillId,
  value: number,
): TeamDetails {
  const player = team.players.find(
    (candidate) => candidate.number === playerNumber,
  );
  if (!player || player.static_attributes[skillId] === value) {
    return team;
  }
  return {
    ...team,
    players: team.players.map((candidate) =>
      candidate.number === playerNumber
        ? {
            ...candidate,
            static_attributes: {
              ...candidate.static_attributes,
              [skillId]: value,
            },
          }
        : candidate,
    ),
  };
}
