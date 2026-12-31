import { invoke } from '@tauri-apps/api/core';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { listTemplates } from './templates';
import type { TaskTemplate } from './types';

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
}));

const invokeMock = vi.mocked(invoke);

describe('listTemplates', () => {
  beforeEach(() => {
    invokeMock.mockReset();
  });

  it('invokes list_templates and returns typed templates', async () => {
    const templates: TaskTemplate[] = [
      {
        id: 'press_or_attack',
        name: 'Press or attack',
        group: 'play',
        description: 'If {let press_count = 3} closest.',
        code: 'decision: chase_ball',
      },
      {
        id: 'set_piece_default_kick',
        name: 'Set piece default kick',
        group: 'setpiece',
        description: 'Take the set piece.',
        code: 'decision: default_set_piece_kick',
      },
    ];
    invokeMock.mockResolvedValue(templates);

    await expect(listTemplates()).resolves.toEqual(templates);
    expect(invokeMock).toHaveBeenCalledTimes(1);
    expect(invokeMock).toHaveBeenCalledWith('list_templates');
  });

  it('propagates structured and unstructured errors unchanged', async () => {
    const failures: unknown[] = [
      { code: 'STORAGE_ERROR', message: 'templates missing' },
      { code: 'UNKNOWN_CODE', message: 'unexpected' },
      new Error('ipc transport failed'),
    ];

    for (const failure of failures) {
      invokeMock.mockReset();
      invokeMock.mockRejectedValue(failure);

      await expect(listTemplates()).rejects.toBe(failure);
      expect(invokeMock).toHaveBeenCalledWith('list_templates');
    }
  });
});
