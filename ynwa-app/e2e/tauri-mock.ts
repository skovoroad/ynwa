import type { Page } from '@playwright/test';
import type { MatchReplay } from '../src/api/types';

export interface MockTeam {
  team_id: string;
  display_name: string;
}

export interface MockApiError {
  code: string;
  message: string;
}

export interface MockReplayResponse {
  replay?: MatchReplay;
  error?: MockApiError;
  deferred?: boolean;
}

export interface TauriTeamsMockConfig {
  teams?: MockTeam[];
  error?: MockApiError;
  deferredListTeams?: boolean;
  runMatch?: MockReplayResponse | MockReplayResponse[];
}

const PLAYER_NUMBERS = [1, 7, 1, 9] as const;
const PLAYER_TEAM_INDICES = [0, 0, 1, 1] as const;

export function createMockReplay(durationMs = 2000): MatchReplay {
  const fractions = [0, 0.25, 0.5, 0.75, 1];
  const frames = fractions.map((fraction) => ({
    timestamp_ms: Math.round(durationMs * fraction),
    players: [
      { x_cm: 3400, z_cm: 200 },
      {
        x_cm: Math.round(3000 + 800 * fraction),
        z_cm: Math.round(2500 + 2500 * fraction),
      },
      { x_cm: 3400, z_cm: 10300 },
      {
        x_cm: Math.round(3800 - 800 * fraction),
        z_cm: Math.round(8000 - 2500 * fraction),
      },
    ],
    ball: {
      x_cm: 3400,
      y_cm: 0,
      z_cm: Math.round(5250 + 300 * Math.sin(fraction * Math.PI)),
    },
    ball_owner: null,
  }));
  const scoreTimestamp = Math.round(durationMs / 2);

  return {
    header: {
      width_cm: 6800,
      length_cm: 10500,
      sample_rate_hz: 20,
      duration_ms: durationMs,
      teams: [
        { team_id: 'arsenal', display_name: 'Arsenal' },
        { team_id: 'chelsea', display_name: 'Chelsea' },
      ],
      players: PLAYER_NUMBERS.map((number, index) => ({
        team_index: PLAYER_TEAM_INDICES[index],
        number,
        name: `Player ${number}`,
      })),
      zones: [
        {
          name: 'field',
          team_index: null,
          geometry: {
            kind: 'rectangle',
            min_x_cm: 0,
            min_z_cm: 0,
            max_x_cm: 6800,
            max_z_cm: 10500,
          },
        },
        {
          name: 'penalty_area',
          team_index: 0,
          geometry: {
            kind: 'rectangle',
            min_x_cm: 1046,
            min_z_cm: 0,
            max_x_cm: 5754,
            max_z_cm: 1831,
          },
        },
        {
          name: 'penalty_area',
          team_index: 1,
          geometry: {
            kind: 'rectangle',
            min_x_cm: 1046,
            min_z_cm: 8669,
            max_x_cm: 5754,
            max_z_cm: 10500,
          },
        },
        {
          name: 'center_circle',
          team_index: null,
          geometry: {
            kind: 'circle',
            center_x_cm: 3400,
            center_z_cm: 5250,
            radius_cm: 915,
          },
        },
        {
          name: 'center_spot',
          team_index: null,
          geometry: { kind: 'point', x_cm: 3400, z_cm: 5250 },
        },
        {
          name: 'goal',
          team_index: 0,
          geometry: {
            kind: 'rectangle',
            min_x_cm: 3034,
            min_z_cm: -250,
            max_x_cm: 3766,
            max_z_cm: 0,
          },
        },
        {
          name: 'goal',
          team_index: 1,
          geometry: {
            kind: 'rectangle',
            min_x_cm: 3034,
            min_z_cm: 10500,
            max_x_cm: 3766,
            max_z_cm: 10750,
          },
        },
      ],
    },
    frames,
    events: [
      {
        kind: 'stats_snapshot',
        timestamp_ms: 0,
        team_stats: [{ score: 0 }, { score: 0 }],
      },
      {
        kind: 'stats_snapshot',
        timestamp_ms: scoreTimestamp,
        team_stats: [{ score: 1 }, { score: 2 }],
      },
    ],
  };
}

interface PendingListTeams {
  resolve: (value: unknown) => void;
  reject: (error: unknown) => void;
  teams: MockTeam[];
  error?: MockApiError;
}

interface PendingRunMatch {
  resolve: (value: unknown) => void;
  reject: (error: unknown) => void;
  response: MockReplayResponse;
}

interface BrowserMockControls {
  isListTeamsPending(index: number): boolean;
  releaseListTeams(index: number): void;
  isRunMatchPending(index: number): boolean;
  releaseRunMatch(index: number): void;
  getRunMatchCalls(): unknown[];
}

export async function mockTauriTeams(
  page: Page,
  config: TauriTeamsMockConfig = {},
) {
  await page.addInitScript((mockConfig) => {
    const pendingListTeams: Array<PendingListTeams | undefined> = [];
    const pendingRunMatches: Array<PendingRunMatch | undefined> = [];
    const runMatchCalls: unknown[] = [];
    let runMatchIndex = 0;

    const controls: BrowserMockControls = {
      isListTeamsPending: (index) => pendingListTeams[index] !== undefined,
      releaseListTeams: (index) => {
        const pending = pendingListTeams[index];
        if (!pending) {
          throw new Error(`No pending list_teams call at index ${index}`);
        }
        pendingListTeams[index] = undefined;
        if (pending.error) {
          pending.reject(pending.error);
        } else {
          pending.resolve(pending.teams);
        }
      },
      isRunMatchPending: (index) => pendingRunMatches[index] !== undefined,
      releaseRunMatch: (index) => {
        const pending = pendingRunMatches[index];
        if (!pending) {
          throw new Error(`No pending run_match call at index ${index}`);
        }
        pendingRunMatches[index] = undefined;
        if (pending.response.error) {
          pending.reject(pending.response.error);
        } else {
          pending.resolve(pending.response.replay);
        }
      },
      getRunMatchCalls: () => runMatchCalls,
    };

    const internals = {
      invoke: async (cmd: string, args?: unknown) => {
        if (cmd === 'list_teams') {
          if (mockConfig.deferredListTeams) {
            return new Promise((resolve, reject) => {
              const index = pendingListTeams.length;
              pendingListTeams[index] = {
                resolve,
                reject,
                teams: mockConfig.teams ?? [],
                error: mockConfig.error,
              };
            });
          }
          if (mockConfig.error) {
            throw mockConfig.error;
          }
          return mockConfig.teams ?? [];
        }
        if (cmd === 'run_match') {
          runMatchCalls.push(args);
          const responses =
            mockConfig.runMatch === undefined
              ? []
              : Array.isArray(mockConfig.runMatch)
                ? mockConfig.runMatch
                : [mockConfig.runMatch];
          const response =
            responses.length === 0
              ? {
                  error: {
                    code: 'SIMULATION_ERROR',
                    message: 'run_match is not mocked',
                  },
                }
              : responses[Math.min(runMatchIndex, responses.length - 1)];
          const callIndex = runMatchIndex;
          runMatchIndex += 1;
          if (response.deferred) {
            return new Promise((resolve, reject) => {
              pendingRunMatches[callIndex] = { resolve, reject, response };
            });
          }
          if (response.error) {
            throw response.error;
          }
          return response.replay;
        }
        throw new Error(`Unexpected Tauri command: ${cmd}`);
      },
    };
    (
      window as unknown as {
        __TAURI_INTERNALS__: unknown;
        __tauriMock: BrowserMockControls;
      }
    ).__TAURI_INTERNALS__ = internals;
    (
      window as unknown as {
        __TAURI_INTERNALS__: unknown;
        __tauriMock: BrowserMockControls;
      }
    ).__tauriMock = controls;
  }, config);
}

export async function isListTeamsPending(
  page: Page,
  index = 0,
): Promise<boolean> {
  return page.evaluate(
    ({ index }) =>
      (
        window as unknown as {
          __tauriMock: { isListTeamsPending(index: number): boolean };
        }
      ).__tauriMock.isListTeamsPending(index),
    { index },
  );
}

export async function releaseListTeams(page: Page, index = 0): Promise<void> {
  await page.evaluate(
    async ({ index }) => {
      (
        window as unknown as {
          __tauriMock: { releaseListTeams(index: number): void };
        }
      ).__tauriMock.releaseListTeams(index);
      await Promise.resolve();
      await Promise.resolve();
    },
    { index },
  );
}

export async function isRunMatchPending(
  page: Page,
  index: number,
): Promise<boolean> {
  return page.evaluate(
    ({ index }) =>
      (
        window as unknown as {
          __tauriMock: { isRunMatchPending(index: number): boolean };
        }
      ).__tauriMock.isRunMatchPending(index),
    { index },
  );
}

export async function releaseRunMatch(page: Page, index: number): Promise<void> {
  await page.evaluate(
    async ({ index }) => {
      (
        window as unknown as {
          __tauriMock: { releaseRunMatch(index: number): void };
        }
      ).__tauriMock.releaseRunMatch(index);
      await Promise.resolve();
      await Promise.resolve();
    },
    { index },
  );
}

export async function getRunMatchCalls(page: Page): Promise<unknown[]> {
  return page.evaluate(() =>
    (
      window as unknown as {
        __tauriMock: { getRunMatchCalls(): unknown[] };
      }
    ).__tauriMock.getRunMatchCalls(),
  );
}
