import { invoke } from '@tauri-apps/api/core';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { runMatch } from './simulation';
import type { MatchReplay } from './types';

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
