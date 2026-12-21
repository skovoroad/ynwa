import { invoke } from '@tauri-apps/api/core';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { listTeams } from './teams';
import { isApiError, type TeamSummary } from './types';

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
