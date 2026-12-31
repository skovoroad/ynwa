import type { TeamDetails } from '../api/types';
import { cloneTeam } from './session';

export interface AutoSaveOptions {
  save: (teamId: string, team: TeamDetails) => Promise<void>;
  clone?: (team: TeamDetails) => TeamDetails;
  onInFlightChange?: (inFlight: boolean) => void;
  onSaveFailed?: (error: unknown) => void;
  onSaveSucceeded?: () => void;
}

export interface AutoSaveController {
  enqueue(team: TeamDetails): void;
  waitForIdle(): Promise<void>;
  readonly inFlight: boolean;
  readonly lastSaveFailed: boolean;
  readonly hasPending: boolean;
}

export function createAutoSaveController(
  teamId: string,
  options: AutoSaveOptions,
): AutoSaveController {
  const clone = options.clone ?? cloneTeam;
  let inFlight = false;
  let lastSaveFailed = false;
  let pendingTeam: TeamDetails | null = null;
  let idleWaiters: Array<() => void> = [];

  function resolveIdleWaiters() {
    const waiters = idleWaiters;
    idleWaiters = [];
    for (const resolve of waiters) {
      resolve();
    }
  }

  async function runSave(team: TeamDetails): Promise<void> {
    inFlight = true;
    options.onInFlightChange?.(true);
    try {
      await options.save(teamId, team);
      lastSaveFailed = false;
      options.onSaveSucceeded?.();
    } catch (error) {
      lastSaveFailed = true;
      options.onSaveFailed?.(error);
    }

    if (pendingTeam !== null) {
      const next = pendingTeam;
      pendingTeam = null;
      await runSave(next);
      return;
    }

    inFlight = false;
    options.onInFlightChange?.(false);
    resolveIdleWaiters();
  }

  function enqueue(team: TeamDetails) {
    const snapshot = clone(team);
    if (inFlight) {
      pendingTeam = snapshot;
      return;
    }
    void runSave(snapshot);
  }

  function waitForIdle(): Promise<void> {
    if (!inFlight && pendingTeam === null) {
      return Promise.resolve();
    }
    return new Promise((resolve) => {
      idleWaiters.push(resolve);
    });
  }

  return {
    enqueue,
    waitForIdle,
    get inFlight() {
      return inFlight;
    },
    get lastSaveFailed() {
      return lastSaveFailed;
    },
    get hasPending() {
      return pendingTeam !== null;
    },
  };
}
