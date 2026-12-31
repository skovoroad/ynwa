import { describe, expect, it, vi } from 'vitest';
import type { TeamDetails } from '../api/types';
import { createAutoSaveController } from './autoSave';

function makeTeam(displayName: string): TeamDetails {
  return {
    team_id: 'arsenal',
    display_name: displayName,
    skill_budget: 500,
    players: [],
  };
}

function deferred<T>() {
  let resolve!: (value: T) => void;
  let reject!: (reason?: unknown) => void;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

describe('createAutoSaveController', () => {
  it('starts the first save immediately without debounce and serializes single-flight', async () => {
    const first = deferred<void>();
    const save = vi
      .fn<(teamId: string, team: TeamDetails) => Promise<void>>()
      .mockReturnValueOnce(first.promise);
    const controller = createAutoSaveController('arsenal', { save });

    controller.enqueue(makeTeam('First'));
    expect(save).toHaveBeenCalledTimes(1);
    expect(save).toHaveBeenCalledWith('arsenal', makeTeam('First'));
    expect(controller.inFlight).toBe(true);

    controller.enqueue(makeTeam('Second'));
    controller.enqueue(makeTeam('Third'));
    expect(save).toHaveBeenCalledTimes(1);
    expect(controller.hasPending).toBe(true);

    const second = deferred<void>();
    save.mockReturnValueOnce(second.promise);
    first.resolve();
    await Promise.resolve();
    await Promise.resolve();
    expect(save).toHaveBeenCalledTimes(2);
    expect(save.mock.calls[1][1].display_name).toBe('Third');

    second.resolve();
    await controller.waitForIdle();
    expect(controller.inFlight).toBe(false);
    expect(controller.lastSaveFailed).toBe(false);
  });

  it('coalesces rapid edits into a single follow-up call carrying the latest snapshot', async () => {
    const saves: Array<ReturnType<typeof deferred<void>>> = [];
    const save = vi.fn((_teamId: string, _team: TeamDetails) => {
      const pending = deferred<void>();
      saves.push(pending);
      return pending.promise;
    });
    const controller = createAutoSaveController('arsenal', { save });

    const snapshot = makeTeam('One');
    controller.enqueue(snapshot);
    snapshot.display_name = 'Mutated after enqueue';
    controller.enqueue(makeTeam('Two'));
    controller.enqueue(makeTeam('Three'));
    controller.enqueue(makeTeam('Four'));
    expect(save).toHaveBeenCalledTimes(1);
    expect(save.mock.calls[0][1].display_name).toBe('One');

    saves[0].resolve();
    await Promise.resolve();
    await Promise.resolve();
    expect(save).toHaveBeenCalledTimes(2);
    expect(save.mock.calls[1][1].display_name).toBe('Four');

    saves[1].resolve();
    await controller.waitForIdle();
    expect(save).toHaveBeenCalledTimes(2);
    expect(controller.hasPending).toBe(false);
  });

  it('waitForIdle resolves immediately when idle and waits for queued follow-ups', async () => {
    const saves: Array<ReturnType<typeof deferred<void>>> = [];
    const save = vi.fn(() => {
      const pending = deferred<void>();
      saves.push(pending);
      return pending.promise;
    });
    const controller = createAutoSaveController('arsenal', { save });

    await expect(controller.waitForIdle()).resolves.toBeUndefined();

    controller.enqueue(makeTeam('One'));
    controller.enqueue(makeTeam('Two'));
    let idle = false;
    const wait = controller.waitForIdle().then(() => {
      idle = true;
    });
    await Promise.resolve();
    expect(idle).toBe(false);

    saves[0].resolve();
    await Promise.resolve();
    await Promise.resolve();
    expect(idle).toBe(false);

    saves[1].resolve();
    await wait;
    expect(idle).toBe(true);
  });

  it('tracks failures, reports them, and recovers on a later successful save', async () => {
    const first = deferred<void>();
    const second = deferred<void>();
    const save = vi
      .fn()
      .mockReturnValueOnce(first.promise)
      .mockReturnValueOnce(second.promise);
    const onSaveFailed = vi.fn();
    const onSaveSucceeded = vi.fn();
    const onInFlightChange = vi.fn();
    const controller = createAutoSaveController('arsenal', {
      save,
      onSaveFailed,
      onSaveSucceeded,
      onInFlightChange,
    });

    controller.enqueue(makeTeam('One'));
    const failure = new Error('disk full');
    first.reject(failure);
    await controller.waitForIdle();

    expect(controller.lastSaveFailed).toBe(true);
    expect(onSaveFailed).toHaveBeenCalledWith(failure);
    expect(onSaveSucceeded).not.toHaveBeenCalled();
    expect(onInFlightChange).toHaveBeenLastCalledWith(false);

    controller.enqueue(makeTeam('Two'));
    await Promise.resolve();
    second.resolve();
    await controller.waitForIdle();

    expect(controller.lastSaveFailed).toBe(false);
    expect(onSaveSucceeded).toHaveBeenCalledTimes(1);
    expect(save).toHaveBeenCalledTimes(2);
  });

  it('continues saving a queued snapshot after a failed in-flight save', async () => {
    const first = deferred<void>();
    const second = deferred<void>();
    const save = vi
      .fn()
      .mockReturnValueOnce(first.promise)
      .mockReturnValueOnce(second.promise);
    const controller = createAutoSaveController('arsenal', { save });

    controller.enqueue(makeTeam('One'));
    controller.enqueue(makeTeam('Two'));
    first.reject(new Error('transient'));
    await Promise.resolve();
    await Promise.resolve();
    expect(save).toHaveBeenCalledTimes(2);

    second.resolve();
    await controller.waitForIdle();
    expect(controller.lastSaveFailed).toBe(false);
  });
});
