import { invoke } from '@tauri-apps/api/core';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { checkTemplate, listTemplates, saveTemplate } from './templates';
import type {
  CheckTemplateRequest,
  CheckTemplateResult,
  SaveTemplateRequest,
  TaskTemplate,
} from './types';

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

describe('checkTemplate', () => {
  beforeEach(() => {
    invokeMock.mockReset();
  });

  it('invokes check_template with the exact request payload and returns typed diagnostics', async () => {
    const request: CheckTemplateRequest = {
      description: 'Press within {let press_count = 3}.',
      code: 'decision: chase_ball',
    };
    const result: CheckTemplateResult = {
      errors: [
        {
          severity: 'error',
          line: 0,
          col: 0,
          message: 'error at 0:0: boom',
        },
      ],
      warnings: [
        {
          severity: 'warning',
          line: 1,
          col: 5,
          message: 'warning at 1:5: unused',
        },
      ],
    };
    invokeMock.mockResolvedValue(result);

    await expect(checkTemplate(request)).resolves.toEqual(result);
    expect(invokeMock).toHaveBeenCalledTimes(1);
    expect(invokeMock).toHaveBeenCalledWith('check_template', { request });
  });

  it('propagates structured and unstructured errors unchanged', async () => {
    const request: CheckTemplateRequest = { description: '', code: '' };
    const failures: unknown[] = [
      { code: 'INVALID_INPUT', message: 'bad request' },
      new Error('ipc transport failed'),
    ];

    for (const failure of failures) {
      invokeMock.mockReset();
      invokeMock.mockRejectedValue(failure);

      await expect(checkTemplate(request)).rejects.toBe(failure);
      expect(invokeMock).toHaveBeenCalledWith('check_template', { request });
    }
  });
});

describe('saveTemplate', () => {
  beforeEach(() => {
    invokeMock.mockReset();
  });

  it('invokes save_template with create and update payloads and returns the saved template', async () => {
    const requests: SaveTemplateRequest[] = [
      {
        id: null,
        name: 'New Template',
        group: 'play',
        description: 'Description',
        code: 'decision: stop',
      },
      {
        id: 'press_or_attack',
        name: 'Renamed',
        group: 'setpiece',
        description: 'Updated',
        code: 'decision: chase_ball',
      },
    ];

    for (const request of requests) {
      const saved: TaskTemplate = {
        id: request.id ?? 'generated-uuid',
        name: request.name,
        group: request.group,
        description: request.description,
        code: request.code,
      };
      invokeMock.mockReset();
      invokeMock.mockResolvedValue(saved);

      await expect(saveTemplate(request)).resolves.toEqual(saved);
      expect(invokeMock).toHaveBeenCalledTimes(1);
      expect(invokeMock).toHaveBeenCalledWith('save_template', { request });
    }
  });

  it('propagates structured and unstructured errors unchanged', async () => {
    const request: SaveTemplateRequest = {
      id: null,
      name: 'Name',
      group: 'play',
      description: '',
      code: 'decision: stop',
    };
    const failures: unknown[] = [
      { code: 'STORAGE_ERROR', message: 'disk full' },
      { code: 'INVALID_INPUT', message: 'duplicate name' },
      new Error('ipc transport failed'),
    ];

    for (const failure of failures) {
      invokeMock.mockReset();
      invokeMock.mockRejectedValue(failure);

      await expect(saveTemplate(request)).rejects.toBe(failure);
      expect(invokeMock).toHaveBeenCalledWith('save_template', { request });
    }
  });
});
