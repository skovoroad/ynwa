import { invoke } from '@tauri-apps/api/core';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import {
  getSkillBudgetRules,
  getTeam,
  listTeams,
  saveTeam,
  saveTeamSkills,
} from './teams';
import {
  isApiError,
  type PlayerSkillsUpdate,
  type SkillBudgetRules,
  type TeamDetails,
  type TeamSummary,
} from './types';

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
}));

const invokeMock = vi.mocked(invoke);

describe('listTeams', () => {
  beforeEach(() => {
    invokeMock.mockReset();
  });

  it('invokes list_teams and returns typed team summaries', async () => {
    const teams: TeamSummary[] = [
      { team_id: 'arsenal', display_name: 'Arsenal' },
      { team_id: 'chelsea', display_name: 'Chelsea' },
    ];
    invokeMock.mockResolvedValue(teams);

    await expect(listTeams()).resolves.toEqual(teams);
    expect(invokeMock).toHaveBeenCalledWith('list_teams');
  });

  it('propagates structured and unstructured invoke errors unchanged', async () => {
    const failures: unknown[] = [
      { code: 'STORAGE_ERROR', message: 'disk full' },
      { code: 'NOT_IMPLEMENTED', message: 'not ready' },
      { code: 'UNKNOWN_CODE', message: 'unexpected' },
      new Error('ipc transport failed'),
    ];

    for (const failure of failures) {
      invokeMock.mockReset();
      invokeMock.mockRejectedValue(failure);

      await expect(listTeams()).rejects.toEqual(failure);
      expect(invokeMock).toHaveBeenCalledWith('list_teams');
    }
  });
});

describe('isApiError', () => {
  it('accepts structured ApiError objects', () => {
    expect(isApiError({ code: 'STORAGE_ERROR', message: 'disk full' })).toBe(
      true,
    );
    expect(isApiError({ code: 'UNKNOWN_CODE', message: 'something' })).toBe(
      true,
    );
  });

  it('rejects unstructured errors and non-objects', () => {
    const cases: unknown[] = [
      new Error('boom'),
      'storage failed',
      null,
      undefined,
      { code: 'STORAGE_ERROR' },
      { message: 'disk full' },
      { code: 42, message: 'disk full' },
    ];

    for (const error of cases) {
      expect(isApiError(error), `expected not ApiError: ${String(error)}`).toBe(
        false,
      );
    }
  });
});

function sampleTeam(): TeamDetails {
  return {
    team_id: 'arsenal',
    display_name: 'Arsenal',
    skill_budget: 500,
    preamble: 'let x = 1',
    players: [
      {
        number: 1,
        name: 'Keeper',
        static_attributes: {
          reaction_rate: 80,
          speed_rate: 50,
          tackle_rate: 40,
          shot_power: 30,
          shot_accuracy: 20,
        },
        play_positions: { basic: 'K1' },
        set_piece_positions: { 'kick off own': 'on_ball' },
        handlers: {
          i_have_ball: 'decision: shoot_to_goal',
          ball_is_free: 'decision: chase_ball',
          team_has_ball: 'decision: run_to attack_position',
          opponent_has_ball: 'decision: defend',
          i_have_set_piece: 'decision: pass_to teammate 9',
          team_has_set_piece: 'decision: run_to attack_position',
          opponent_has_set_piece: 'decision: defend',
        },
      },
    ],
  };
}

describe('getTeam', () => {
  beforeEach(() => {
    invokeMock.mockReset();
  });

  it.each(['arsenal', 'chelsea'])(
    'invokes get_team once with the teamId payload and returns typed team details for %s',
    async (teamId) => {
      const team = sampleTeam();
      invokeMock.mockResolvedValue(team);

      await expect(getTeam(teamId)).resolves.toEqual(team);
      expect(invokeMock).toHaveBeenCalledTimes(1);
      expect(invokeMock).toHaveBeenCalledWith('get_team', { teamId });
    },
  );

  it('propagates structured and unstructured errors unchanged', async () => {
    const failures: unknown[] = [
      { code: 'INVALID_INPUT', message: 'invalid team id' },
      { code: 'STORAGE_ERROR', message: 'disk full' },
      { code: 'UNKNOWN_CODE', message: 'unexpected' },
      new Error('ipc transport failed'),
    ];

    for (const failure of failures) {
      invokeMock.mockReset();
      invokeMock.mockRejectedValue(failure);

      await expect(getTeam('arsenal')).rejects.toBe(failure);
      expect(invokeMock).toHaveBeenCalledWith('get_team', { teamId: 'arsenal' });
    }
  });
});

describe('saveTeam', () => {
  beforeEach(() => {
    invokeMock.mockReset();
  });

  it.each(['arsenal', 'chelsea'])(
    'invokes save_team once with the nested request payload for %s and resolves unit',
    async (teamId) => {
      const team = sampleTeam();
      invokeMock.mockResolvedValue(undefined);

      await expect(saveTeam(teamId, team)).resolves.toBeUndefined();
      expect(invokeMock).toHaveBeenCalledTimes(1);
      expect(invokeMock).toHaveBeenCalledWith('save_team', {
        request: { team_id: teamId, team },
      });
    },
  );

  it('propagates structured and unstructured errors unchanged', async () => {
    const team = sampleTeam();
    const failures: unknown[] = [
      { code: 'INVALID_INPUT', message: 'invalid roster' },
      { code: 'STORAGE_ERROR', message: 'disk full' },
      { code: 'UNKNOWN_CODE', message: 'unexpected' },
      new Error('ipc transport failed'),
    ];

    for (const failure of failures) {
      invokeMock.mockReset();
      invokeMock.mockRejectedValue(failure);

      await expect(saveTeam('arsenal', team)).rejects.toBe(failure);
      expect(invokeMock).toHaveBeenCalledWith('save_team', {
        request: { team_id: 'arsenal', team },
      });
    }
  });
});

function sampleSkillUpdates(): PlayerSkillsUpdate[] {
  return [
    {
      number: 1,
      static_attributes: {
        reaction_rate: 80,
        speed_rate: 50,
        tackle_rate: 40,
        shot_power: 30,
        shot_accuracy: 20,
      },
    },
  ];
}

describe('getSkillBudgetRules', () => {
  beforeEach(() => {
    invokeMock.mockReset();
  });

  it('invokes get_skill_budget_rules and returns typed rules', async () => {
    const rules: SkillBudgetRules = {
      preset_budgets: [300, 500, 750, 1000, null],
      cost_table: [
        { value: 10, step_cost: 0, cumulative_cost: 0 },
        { value: 100, step_cost: 8, cumulative_cost: 31 },
      ],
    };
    invokeMock.mockResolvedValue(rules);

    await expect(getSkillBudgetRules()).resolves.toEqual(rules);
    expect(invokeMock).toHaveBeenCalledTimes(1);
    expect(invokeMock).toHaveBeenCalledWith('get_skill_budget_rules');
  });

  it('propagates structured and unstructured errors unchanged', async () => {
    const failures: unknown[] = [
      { code: 'NOT_IMPLEMENTED', message: 'not ready' },
      new Error('ipc transport failed'),
    ];

    for (const failure of failures) {
      invokeMock.mockReset();
      invokeMock.mockRejectedValue(failure);

      await expect(getSkillBudgetRules()).rejects.toBe(failure);
      expect(invokeMock).toHaveBeenCalledWith('get_skill_budget_rules');
    }
  });
});

describe('saveTeamSkills', () => {
  beforeEach(() => {
    invokeMock.mockReset();
  });

  it.each(['arsenal', 'chelsea'])(
    'invokes save_team_skills once with the nested request payload for %s and resolves unit',
    async (teamId) => {
      const players = sampleSkillUpdates();
      invokeMock.mockResolvedValue(undefined);

      await expect(saveTeamSkills(teamId, players)).resolves.toBeUndefined();
      expect(invokeMock).toHaveBeenCalledTimes(1);
      expect(invokeMock).toHaveBeenCalledWith('save_team_skills', {
        request: { team_id: teamId, players },
      });
    },
  );

  it('propagates structured and unstructured errors unchanged', async () => {
    const players = sampleSkillUpdates();
    const failures: unknown[] = [
      { code: 'INVALID_INPUT', message: 'budget exceeded' },
      { code: 'STORAGE_ERROR', message: 'disk full' },
      { code: 'UNKNOWN_CODE', message: 'unexpected' },
      new Error('ipc transport failed'),
    ];

    for (const failure of failures) {
      invokeMock.mockReset();
      invokeMock.mockRejectedValue(failure);

      await expect(saveTeamSkills('arsenal', players)).rejects.toBe(failure);
      expect(invokeMock).toHaveBeenCalledWith('save_team_skills', {
        request: { team_id: 'arsenal', players },
      });
    }
  });
});
