import { invoke } from '@tauri-apps/api/core';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { checkTeam, runMatch } from './simulation';
import type {
  CheckTeamRequest,
  CheckTeamResult,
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

function sampleCheckRequest(): CheckTeamRequest {
  return {
    preamble: 'let x = 1',
    players: [
      {
        number: 1,
        handlers: {
          i_have_ball: 'decision: stop',
          ball_is_free: 'decision: stop',
          team_has_ball: 'decision: stop',
          opponent_has_ball: 'decision: stop',
          i_have_set_piece: 'decision: stop',
          team_has_set_piece: 'decision: stop',
          opponent_has_set_piece: 'decision: stop',
        },
      },
    ],
  };
}

function sampleCheckResult(): CheckTeamResult {
  return {
    errors: [
      {
        location: { scope: 'preamble' },
        severity: 'error',
        line: 2,
        col: 5,
        message: 'error at 2:5: boom',
      },
    ],
    warnings: [
      {
        location: { scope: 'handler', player: 9, handler: 'ball_is_free' },
        severity: 'warning',
        line: 1,
        col: 1,
        message: 'warning at 1:1: unused',
      },
    ],
  };
}

describe('checkTeam', () => {
  beforeEach(() => {
    invokeMock.mockReset();
  });

  it('invokes check_team once with the request payload and returns typed diagnostics', async () => {
    const request = sampleCheckRequest();
    const result = sampleCheckResult();
    invokeMock.mockResolvedValue(result);

    await expect(checkTeam(request)).resolves.toEqual(result);
    expect(invokeMock).toHaveBeenCalledTimes(1);
    expect(invokeMock).toHaveBeenCalledWith('check_team', { request });
  });

  it.each<[string, CheckTeamResult]>([
    [
      'preamble error',
      {
        errors: [
          {
            location: { scope: 'preamble' },
            severity: 'error',
            line: 1,
            col: 1,
            message: 'syntax error',
          },
        ],
        warnings: [],
      },
    ],
    [
      'handler warning',
      {
        errors: [],
        warnings: [
          {
            location: {
              scope: 'handler',
              player: 7,
              handler: 'team_has_set_piece',
            },
            severity: 'warning',
            line: 3,
            col: 9,
            message: 'unused variable',
          },
        ],
      },
    ],
  ])('preserves %s diagnostics unchanged', async (_label, result) => {
    const request = sampleCheckRequest();
    invokeMock.mockResolvedValue(result);

    await expect(checkTeam(request)).resolves.toEqual(result);
    expect(invokeMock).toHaveBeenCalledWith('check_team', { request });
  });

  it('propagates structured and unstructured errors unchanged', async () => {
    const request = sampleCheckRequest();
    const failures: unknown[] = [
      { code: 'INVALID_INPUT', message: 'invalid roster' },
      { code: 'SIMULATION_ERROR', message: 'compiler crashed' },
      { code: 'STORAGE_ERROR', message: 'disk full' },
      { code: 'UNKNOWN_CODE', message: 'unexpected' },
      new Error('ipc transport failed'),
    ];

    for (const failure of failures) {
      invokeMock.mockReset();
      invokeMock.mockRejectedValue(failure);

      await expect(checkTeam(request)).rejects.toBe(failure);
      expect(invokeMock).toHaveBeenCalledWith('check_team', { request });
    }
  });
});
