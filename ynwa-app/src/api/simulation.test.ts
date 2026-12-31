import { invoke } from '@tauri-apps/api/core';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { checkTaskCode, runMatch } from './simulation';
import type {
  CheckTaskCodeRequest,
  CheckTaskCodeResult,
  MatchReplay,
} from './types';

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
}));

const invokeMock = vi.mocked(invoke);

function sampleReplay(): MatchReplay {
  return {
    header: {
      width_cm: 6800,
      length_cm: 10500,
      sample_rate_hz: 20,
      duration_ms: 1000,
      teams: [],
      players: [],
      zones: [],
    },
    frames: [],
    events: [],
  };
}

describe('runMatch', () => {
  beforeEach(() => {
    invokeMock.mockReset();
  });

  it.each([
    ['arsenal', 'chelsea'],
    ['chelsea', 'arsenal'],
    ['arsenal', 'arsenal'],
  ])(
    'invokes run_match once with nested request payload for %s vs %s and returns replay',
    async (teamAId, teamBId) => {
      const replay = sampleReplay();
      invokeMock.mockResolvedValue(replay);

      await expect(runMatch(teamAId, teamBId)).resolves.toBe(replay);
      expect(invokeMock).toHaveBeenCalledTimes(1);
      expect(invokeMock).toHaveBeenCalledWith('run_match', {
        request: { team_a_id: teamAId, team_b_id: teamBId },
      });
    },
  );

  it('propagates structured and unstructured errors unchanged', async () => {
    const failures: unknown[] = [
      { code: 'SIMULATION_ERROR', message: 'bad team' },
      { code: 'STORAGE_ERROR', message: 'disk full' },
      { code: 'UNKNOWN_CODE', message: 'unexpected' },
      new Error('ipc transport failed'),
    ];

    for (const failure of failures) {
      invokeMock.mockReset();
      invokeMock.mockRejectedValue(failure);

      await expect(runMatch('arsenal', 'chelsea')).rejects.toBe(failure);
      expect(invokeMock).toHaveBeenCalledTimes(1);
      expect(invokeMock).toHaveBeenCalledWith('run_match', {
        request: { team_a_id: 'arsenal', team_b_id: 'chelsea' },
      });
    }
  });
});

function sampleCheckRequest(): CheckTaskCodeRequest {
  return {
    code: 'decision: stop',
    player_number: 1,
  };
}

function sampleCheckResult(): CheckTaskCodeResult {
  return {
    errors: [
      {
        severity: 'error',
        line: 2,
        col: 5,
        message: 'error at 2:5: boom',
      },
    ],
    warnings: [
      {
        severity: 'warning',
        line: 1,
        col: 1,
        message: 'warning at 1:1: unused',
      },
    ],
  };
}

describe('checkTaskCode', () => {
  beforeEach(() => {
    invokeMock.mockReset();
  });

  it('invokes check_task_code once with the request payload and returns typed diagnostics', async () => {
    const request = sampleCheckRequest();
    const result = sampleCheckResult();
    invokeMock.mockResolvedValue(result);

    await expect(checkTaskCode(request)).resolves.toEqual(result);
    expect(invokeMock).toHaveBeenCalledTimes(1);
    expect(invokeMock).toHaveBeenCalledWith('check_task_code', { request });
  });

  it.each<[string, CheckTaskCodeRequest, CheckTaskCodeResult]>([
    [
      'player-less request',
      { code: 'decision: stop', player_number: null },
      { errors: [], warnings: [] },
    ],
    [
      'compiler error',
      { code: 'decision: bogus_action', player_number: 3 },
      {
        errors: [
          {
            severity: 'error',
            line: 1,
            col: 11,
            message: 'error at 1:11: unknown action',
          },
        ],
        warnings: [],
      },
    ],
    [
      'compiler warning',
      { code: 'let unused = 5\ndecision: stop', player_number: 7 },
      {
        errors: [],
        warnings: [
          {
            severity: 'warning',
            line: 1,
            col: 5,
            message: 'warning at 1:5: unused variable',
          },
        ],
      },
    ],
  ])('preserves %s diagnostics unchanged', async (_label, request, result) => {
    invokeMock.mockResolvedValue(result);

    await expect(checkTaskCode(request)).resolves.toEqual(result);
    expect(invokeMock).toHaveBeenCalledTimes(1);
    expect(invokeMock).toHaveBeenCalledWith('check_task_code', { request });
  });

  it('propagates structured and unstructured errors unchanged', async () => {
    const request = sampleCheckRequest();
    const failures: unknown[] = [
      { code: 'INVALID_INPUT', message: 'invalid player number' },
      { code: 'SIMULATION_ERROR', message: 'compiler crashed' },
      { code: 'STORAGE_ERROR', message: 'disk full' },
      { code: 'UNKNOWN_CODE', message: 'unexpected' },
      new Error('ipc transport failed'),
    ];

    for (const failure of failures) {
      invokeMock.mockReset();
      invokeMock.mockRejectedValue(failure);

      await expect(checkTaskCode(request)).rejects.toBe(failure);
      expect(invokeMock).toHaveBeenCalledTimes(1);
      expect(invokeMock).toHaveBeenCalledWith('check_task_code', { request });
    }
  });
});
