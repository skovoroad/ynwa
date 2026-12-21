import type { Page } from '@playwright/test';

export interface MockTeam {
  team_id: string;
  display_name: string;
}

export interface MockApiError {
  code: string;
  message: string;
}

export interface TauriTeamsMockConfig {
  teams?: MockTeam[];
  error?: MockApiError;
  delayMs?: number;
}

export async function mockTauriTeams(
  page: Page,
  config: TauriTeamsMockConfig = {},
) {
  await page.addInitScript((mockConfig) => {
    const internals = {
      invoke: async (cmd: string) => {
        if (cmd !== 'list_teams') {
          throw new Error(`Unexpected Tauri command: ${cmd}`);
        }
        if (mockConfig.delayMs) {
          await new Promise((resolve) => setTimeout(resolve, mockConfig.delayMs));
        }
        if (mockConfig.error) {
          throw mockConfig.error;
        }
        return mockConfig.teams ?? [];
      },
    };
    (window as unknown as { __TAURI_INTERNALS__: unknown }).__TAURI_INTERNALS__ =
      internals;
  }, config);
}
