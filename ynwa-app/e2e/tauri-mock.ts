import type { Page } from '@playwright/test';
import type {
  CheckTaskCodeResult,
  CheckTemplateResult,
  MatchReplay,
  PlayerTasks,
  SaveTemplateRequest,
  SkillBudgetRules,
  Task,
  TaskTemplate,
  TeamDetails,
} from '../src/api/types';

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

export interface MockGetTeamResponse {
  team?: TeamDetails;
  error?: MockApiError;
  deferred?: boolean;
}

export interface MockCheckTaskCodeResponse {
  result?: CheckTaskCodeResult;
  error?: MockApiError;
  deferred?: boolean;
}

export interface MockSaveTeamResponse {
  error?: MockApiError;
  deferred?: boolean;
}

export interface MockCheckTemplateResponse {
  result?: CheckTemplateResult;
  error?: MockApiError;
  deferred?: boolean;
}

export interface MockSaveTemplateResponse {
  template?: TaskTemplate;
  error?: MockApiError;
  deferred?: boolean;
}

export interface MockSkillBudgetRulesResponse {
  rules?: SkillBudgetRules;
  error?: MockApiError;
}

export interface TauriTeamsMockConfig {
  teams?: MockTeam[];
  templates?: TaskTemplate[];
  error?: MockApiError;
  deferredListTeams?: boolean;
  runMatch?: MockReplayResponse | MockReplayResponse[];
  getTeam?: MockGetTeamResponse | MockGetTeamResponse[];
  checkTaskCode?: MockCheckTaskCodeResponse | MockCheckTaskCodeResponse[];
  checkTemplate?: MockCheckTemplateResponse | MockCheckTemplateResponse[];
  saveTemplate?: MockSaveTemplateResponse | MockSaveTemplateResponse[];
  saveTeam?: MockSaveTeamResponse | MockSaveTeamResponse[];
  getSkillBudgetRules?:
    | MockSkillBudgetRulesResponse
    | MockSkillBudgetRulesResponse[];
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

export const DEFAULT_TEMPLATES: TaskTemplate[] = [
  {
    id: 'press',
    name: 'Press or attack',
    group: 'play',
    description:
      'Если ты среди {let press_count = 3} ближайших к мячу - отбирай мяч. Всего {press_count}.',
    code: 'if is_among_closest_to_ball(count = press_count) then\n    decision: chase_ball\nend if\ndecision: run_to attack_position',
  },
  {
    id: 'run',
    name: 'Run to attack',
    group: 'play',
    description: 'Беги в атакующую позицию.',
    code: 'decision: run_to attack_position',
  },
  {
    id: 'kick',
    name: 'Set piece kick',
    group: 'setpiece',
    description: 'Выполни стандартный розыгрыш мяча.',
    code: 'decision: default_set_piece_kick',
  },
];

function inline(code: string): Task {
  return { kind: 'code', code };
}

function defaultTasks(): PlayerTasks {
  return {
    i_have_ball: {
      kind: 'template',
      template_id: 'press',
      params: {},
    },
    ball_is_free: inline('decision: stop'),
    team_has_ball: { kind: 'template', template_id: 'run', params: {} },
    opponent_has_ball: inline('decision: chase_ball'),
    i_have_set_piece: { kind: 'template', template_id: 'kick', params: {} },
    team_has_set_piece: inline('decision: stop'),
    opponent_has_set_piece: inline('decision: stop'),
  };
}

export function createMockTeamDetails(
  teamId: string,
  displayName: string,
): TeamDetails {
  return {
    team_id: teamId,
    display_name: displayName,
    skill_budget: 500,
    players: Array.from({ length: 11 }, (_, index) => {
      const number = index + 1;
      return {
        number,
        name: `Player ${number}`,
        static_attributes: {
          reaction_rate: 50,
          speed_rate: 50,
          tackle_rate: 50,
          shot_power: 50,
          shot_accuracy: 50,
        },
        play_positions: {
          basic: `B${number + 4}`,
          attack: `C${number + 6}`,
          defence: `A${number + 2}`,
        },
        set_piece_positions: {
          'kick off own': number === 10 ? 'on_ball' : `B${number + 4}`,
          'kick off opp': `D${number + 4}`,
          'goal kick own': `A${number}`,
          'goal kick opp': `C${number + 10}`,
          'corner own left': `B${number + 4}`,
          'corner own right': `B${number + 4}`,
          'corner opp left': `C${number + 10}`,
          'corner opp right': `C${number + 10}`,
        },
        tasks: defaultTasks(),
      };
    }),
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

interface PendingGetTeam {
  resolve: (value: unknown) => void;
  reject: (error: unknown) => void;
  response: MockGetTeamResponse;
  defaultTeam: TeamDetails;
}

interface PendingCheckTaskCode {
  resolve: (value: unknown) => void;
  reject: (error: unknown) => void;
  response: MockCheckTaskCodeResponse;
}

interface PendingSaveTeam {
  resolve: (value: unknown) => void;
  reject: (error: unknown) => void;
  response: MockSaveTeamResponse;
}

interface PendingCheckTemplate {
  resolve: (value: unknown) => void;
  reject: (error: unknown) => void;
  response: MockCheckTemplateResponse;
}

interface PendingSaveTemplate {
  resolve: (value: unknown) => void;
  reject: (error: unknown) => void;
  response: MockSaveTemplateResponse;
  request: SaveTemplateRequest;
}

interface BrowserMockControls {
  isListTeamsPending(index: number): boolean;
  releaseListTeams(index: number): void;
  isRunMatchPending(index: number): boolean;
  releaseRunMatch(index: number): void;
  getRunMatchCalls(): unknown[];
  isGetTeamPending(index: number): boolean;
  releaseGetTeam(index: number): void;
  getGetTeamCalls(): unknown[];
  isCheckTaskCodePending(index: number): boolean;
  releaseCheckTaskCode(index: number): void;
  getCheckTaskCodeCalls(): unknown[];
  isSaveTeamPending(index: number): boolean;
  releaseSaveTeam(index: number): void;
  getSaveTeamCalls(): unknown[];
  isCheckTemplatePending(index: number): boolean;
  releaseCheckTemplate(index: number): void;
  getCheckTemplateCalls(): unknown[];
  isSaveTemplatePending(index: number): boolean;
  releaseSaveTemplate(index: number): void;
  getSaveTemplateCalls(): unknown[];
}

export async function mockTauriTeams(
  page: Page,
  config: TauriTeamsMockConfig = {},
) {
  await page.addInitScript((mockConfig) => {
    const pendingListTeams: Array<PendingListTeams | undefined> = [];
    const pendingRunMatches: Array<PendingRunMatch | undefined> = [];
    const pendingGetTeams: Array<PendingGetTeam | undefined> = [];
    const pendingCheckTaskCodes: Array<PendingCheckTaskCode | undefined> = [];
    const pendingSaveTeams: Array<PendingSaveTeam | undefined> = [];
    const pendingCheckTemplates: Array<PendingCheckTemplate | undefined> = [];
    const pendingSaveTemplates: Array<PendingSaveTemplate | undefined> = [];
    const runMatchCalls: unknown[] = [];
    const getTeamCalls: unknown[] = [];
    const checkTaskCodeCalls: unknown[] = [];
    const checkTemplateCalls: unknown[] = [];
    const saveTemplateCalls: unknown[] = [];
    const saveTeamCalls: unknown[] = [];
    let runMatchIndex = 0;
    let getTeamIndex = 0;
    let checkTaskCodeIndex = 0;
    let checkTemplateIndex = 0;
    let saveTemplateIndex = 0;
    let saveTemplateCounter = 0;
    let saveTeamIndex = 0;
    let skillBudgetRulesIndex = 0;
    const defaultSkillBudgetRules = {
      preset_budgets: [300, 500, 750, 1000, null],
      cost_table: [
        { value: 10, step_cost: 0, cumulative_cost: 0 },
        { value: 20, step_cost: 1, cumulative_cost: 1 },
        { value: 30, step_cost: 1, cumulative_cost: 2 },
        { value: 40, step_cost: 1, cumulative_cost: 3 },
        { value: 50, step_cost: 2, cumulative_cost: 5 },
        { value: 60, step_cost: 2, cumulative_cost: 7 },
        { value: 70, step_cost: 4, cumulative_cost: 11 },
        { value: 80, step_cost: 4, cumulative_cost: 15 },
        { value: 90, step_cost: 8, cumulative_cost: 23 },
        { value: 100, step_cost: 8, cumulative_cost: 31 },
      ],
    };

    const createDefaultTeamDetails = (
      teamId: string,
      displayName: string,
    ): TeamDetails => {
      const inline = (code: string) => ({ kind: 'code' as const, code });
      const tasks = () => ({
        i_have_ball: {
          kind: 'template' as const,
          template_id: 'press',
          params: {},
        },
        ball_is_free: inline('decision: stop'),
        team_has_ball: {
          kind: 'template' as const,
          template_id: 'run',
          params: {},
        },
        opponent_has_ball: inline('decision: chase_ball'),
        i_have_set_piece: {
          kind: 'template' as const,
          template_id: 'kick',
          params: {},
        },
        team_has_set_piece: inline('decision: stop'),
        opponent_has_set_piece: inline('decision: stop'),
      });
      return {
        team_id: teamId,
        display_name: displayName,
        skill_budget: 500,
        players: Array.from({ length: 11 }, (_, index) => {
          const number = index + 1;
          return {
            number,
            name: `Player ${number}`,
            static_attributes: {
              reaction_rate: 50,
              speed_rate: 50,
              tackle_rate: 50,
              shot_power: 50,
              shot_accuracy: 50,
            },
            play_positions: {
              basic: `B${number + 4}`,
              attack: `C${number + 6}`,
              defence: `A${number + 2}`,
            },
            set_piece_positions: {
              'kick off own': number === 10 ? 'on_ball' : `B${number + 4}`,
              'kick off opp': `D${number + 4}`,
              'goal kick own': `A${number}`,
              'goal kick opp': `C${number + 10}`,
              'corner own left': `B${number + 4}`,
              'corner own right': `B${number + 4}`,
              'corner opp left': `C${number + 10}`,
              'corner opp right': `C${number + 10}`,
            },
            tasks: tasks(),
          };
        }),
      };
    };

    const defaultTemplates = [
      {
        id: 'press',
        name: 'Press or attack',
        group: 'play' as const,
        description:
          'Если ты среди {let press_count = 3} ближайших к мячу - отбирай мяч. Всего {press_count}.',
        code: 'if is_among_closest_to_ball(count = press_count) then\n    decision: chase_ball\nend if\ndecision: run_to attack_position',
      },
      {
        id: 'run',
        name: 'Run to attack',
        group: 'play' as const,
        description: 'Беги в атакующую позицию.',
        code: 'decision: run_to attack_position',
      },
      {
        id: 'kick',
        name: 'Set piece kick',
        group: 'setpiece' as const,
        description: 'Выполни стандартный розыгрыш мяча.',
        code: 'decision: default_set_piece_kick',
      },
    ];
    const templates: TaskTemplate[] = (
      mockConfig.templates ?? defaultTemplates
    ).map((template) => ({ ...template }));

    const applySavedTemplate = (
      request: SaveTemplateRequest,
      response: MockSaveTemplateResponse,
    ): TaskTemplate => {
      let saved: TaskTemplate;
      if (response.template) {
        saved = { ...response.template };
      } else {
        if (request.id === null) {
          saveTemplateCounter += 1;
        }
        saved = {
          id: request.id ?? `saved-template-${saveTemplateCounter}`,
          name: request.name,
          group: request.group,
          description: request.description,
          code: request.code,
        };
      }
      const existingIndex = templates.findIndex(
        (template) => template.id === saved.id,
      );
      if (existingIndex === -1) {
        templates.push(saved);
      } else {
        templates[existingIndex] = saved;
      }
      return { ...saved };
    };

    const defaultDisplayName = (teamId: string): string =>
      mockConfig.teams?.find((team) => team.team_id === teamId)?.display_name ??
      teamId;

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
      isGetTeamPending: (index) => pendingGetTeams[index] !== undefined,
      releaseGetTeam: (index) => {
        const pending = pendingGetTeams[index];
        if (!pending) {
          throw new Error(`No pending get_team call at index ${index}`);
        }
        pendingGetTeams[index] = undefined;
        if (pending.response.error) {
          pending.reject(pending.response.error);
        } else {
          pending.resolve(pending.response.team ?? pending.defaultTeam);
        }
      },
      getGetTeamCalls: () => getTeamCalls,
      isCheckTaskCodePending: (index) =>
        pendingCheckTaskCodes[index] !== undefined,
      releaseCheckTaskCode: (index) => {
        const pending = pendingCheckTaskCodes[index];
        if (!pending) {
          throw new Error(
            `No pending check_task_code call at index ${index}`,
          );
        }
        pendingCheckTaskCodes[index] = undefined;
        if (pending.response.error) {
          pending.reject(pending.response.error);
        } else {
          pending.resolve(
            pending.response.result ?? { errors: [], warnings: [] },
          );
        }
      },
      getCheckTaskCodeCalls: () => checkTaskCodeCalls,
      isSaveTeamPending: (index) => pendingSaveTeams[index] !== undefined,
      releaseSaveTeam: (index) => {
        const pending = pendingSaveTeams[index];
        if (!pending) {
          throw new Error(`No pending save_team call at index ${index}`);
        }
        pendingSaveTeams[index] = undefined;
        if (pending.response.error) {
          pending.reject(pending.response.error);
        } else {
          pending.resolve(undefined);
        }
      },
      getSaveTeamCalls: () => saveTeamCalls,
      isCheckTemplatePending: (index) =>
        pendingCheckTemplates[index] !== undefined,
      releaseCheckTemplate: (index) => {
        const pending = pendingCheckTemplates[index];
        if (!pending) {
          throw new Error(
            `No pending check_template call at index ${index}`,
          );
        }
        pendingCheckTemplates[index] = undefined;
        if (pending.response.error) {
          pending.reject(pending.response.error);
        } else {
          pending.resolve(
            pending.response.result ?? { errors: [], warnings: [] },
          );
        }
      },
      getCheckTemplateCalls: () => checkTemplateCalls,
      isSaveTemplatePending: (index) =>
        pendingSaveTemplates[index] !== undefined,
      releaseSaveTemplate: (index) => {
        const pending = pendingSaveTemplates[index];
        if (!pending) {
          throw new Error(`No pending save_template call at index ${index}`);
        }
        pendingSaveTemplates[index] = undefined;
        if (pending.response.error) {
          pending.reject(pending.response.error);
        } else {
          pending.resolve(
            applySavedTemplate(pending.request, pending.response),
          );
        }
      },
      getSaveTemplateCalls: () => saveTemplateCalls,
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
        if (cmd === 'list_templates') {
          return templates.map((template) => ({ ...template }));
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
        if (cmd === 'get_team') {
          getTeamCalls.push(args);
          const teamId =
            (args as { teamId?: string } | undefined)?.teamId ?? '';
          const defaultTeam = createDefaultTeamDetails(
            teamId,
            defaultDisplayName(teamId),
          );
          const responses =
            mockConfig.getTeam === undefined
              ? []
              : Array.isArray(mockConfig.getTeam)
                ? mockConfig.getTeam
                : [mockConfig.getTeam];
          const response =
            responses.length === 0
              ? { team: defaultTeam }
              : responses[Math.min(getTeamIndex, responses.length - 1)];
          const callIndex = getTeamIndex;
          getTeamIndex += 1;
          if (response.deferred) {
            return new Promise((resolve, reject) => {
              pendingGetTeams[callIndex] = {
                resolve,
                reject,
                response,
                defaultTeam,
              };
            });
          }
          if (response.error) {
            throw response.error;
          }
          return response.team ?? defaultTeam;
        }
        if (cmd === 'check_template') {
          checkTemplateCalls.push(args);
          const responses =
            mockConfig.checkTemplate === undefined
              ? []
              : Array.isArray(mockConfig.checkTemplate)
                ? mockConfig.checkTemplate
                : [mockConfig.checkTemplate];
          const response =
            responses.length === 0
              ? { result: { errors: [], warnings: [] } }
              : responses[
                  Math.min(checkTemplateIndex, responses.length - 1)
                ];
          const callIndex = checkTemplateIndex;
          checkTemplateIndex += 1;
          if (response.deferred) {
            return new Promise((resolve, reject) => {
              pendingCheckTemplates[callIndex] = {
                resolve,
                reject,
                response,
              };
            });
          }
          if (response.error) {
            throw response.error;
          }
          return response.result ?? { errors: [], warnings: [] };
        }
        if (cmd === 'save_template') {
          const request = (
            args as { request?: SaveTemplateRequest } | undefined
          )?.request;
          if (!request) {
            throw new Error('save_template called without request');
          }
          saveTemplateCalls.push(args);
          const responses =
            mockConfig.saveTemplate === undefined
              ? []
              : Array.isArray(mockConfig.saveTemplate)
                ? mockConfig.saveTemplate
                : [mockConfig.saveTemplate];
          const response =
            responses.length === 0
              ? {}
              : responses[Math.min(saveTemplateIndex, responses.length - 1)];
          const callIndex = saveTemplateIndex;
          saveTemplateIndex += 1;
          if (response.deferred) {
            return new Promise((resolve, reject) => {
              pendingSaveTemplates[callIndex] = {
                resolve,
                reject,
                response,
                request,
              };
            });
          }
          if (response.error) {
            throw response.error;
          }
          return applySavedTemplate(request, response);
        }
        if (cmd === 'check_task_code') {
          checkTaskCodeCalls.push(args);
          const responses =
            mockConfig.checkTaskCode === undefined
              ? []
              : Array.isArray(mockConfig.checkTaskCode)
                ? mockConfig.checkTaskCode
                : [mockConfig.checkTaskCode];
          const response =
            responses.length === 0
              ? { result: { errors: [], warnings: [] } }
              : responses[
                  Math.min(checkTaskCodeIndex, responses.length - 1)
                ];
          const callIndex = checkTaskCodeIndex;
          checkTaskCodeIndex += 1;
          if (response.deferred) {
            return new Promise((resolve, reject) => {
              pendingCheckTaskCodes[callIndex] = {
                resolve,
                reject,
                response,
              };
            });
          }
          if (response.error) {
            throw response.error;
          }
          return response.result ?? { errors: [], warnings: [] };
        }
        if (cmd === 'get_skill_budget_rules') {
          const responses =
            mockConfig.getSkillBudgetRules === undefined
              ? []
              : Array.isArray(mockConfig.getSkillBudgetRules)
                ? mockConfig.getSkillBudgetRules
                : [mockConfig.getSkillBudgetRules];
          const response =
            responses.length === 0
              ? {}
              : responses[
                  Math.min(skillBudgetRulesIndex, responses.length - 1)
                ];
          skillBudgetRulesIndex += 1;
          if (response.error) {
            throw response.error;
          }
          return response.rules ?? defaultSkillBudgetRules;
        }
        if (cmd === 'save_team') {
          saveTeamCalls.push(args);
          const responses =
            mockConfig.saveTeam === undefined
              ? []
              : Array.isArray(mockConfig.saveTeam)
                ? mockConfig.saveTeam
                : [mockConfig.saveTeam];
          const response =
            responses.length === 0
              ? {}
              : responses[Math.min(saveTeamIndex, responses.length - 1)];
          const callIndex = saveTeamIndex;
          saveTeamIndex += 1;
          if (response.deferred) {
            return new Promise((resolve, reject) => {
              pendingSaveTeams[callIndex] = { resolve, reject, response };
            });
          }
          if (response.error) {
            throw response.error;
          }
          return undefined;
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

export async function isGetTeamPending(
  page: Page,
  index = 0,
): Promise<boolean> {
  return page.evaluate(
    ({ index }) =>
      (
        window as unknown as {
          __tauriMock: { isGetTeamPending(index: number): boolean };
        }
      ).__tauriMock.isGetTeamPending(index),
    { index },
  );
}

export async function releaseGetTeam(page: Page, index = 0): Promise<void> {
  await page.evaluate(
    async ({ index }) => {
      (
        window as unknown as {
          __tauriMock: { releaseGetTeam(index: number): void };
        }
      ).__tauriMock.releaseGetTeam(index);
      await Promise.resolve();
      await Promise.resolve();
    },
    { index },
  );
}

export async function getGetTeamCalls(page: Page): Promise<unknown[]> {
  return page.evaluate(() =>
    (
      window as unknown as {
        __tauriMock: { getGetTeamCalls(): unknown[] };
      }
    ).__tauriMock.getGetTeamCalls(),
  );
}

export async function isCheckTaskCodePending(
  page: Page,
  index = 0,
): Promise<boolean> {
  return page.evaluate(
    ({ index }) =>
      (
        window as unknown as {
          __tauriMock: { isCheckTaskCodePending(index: number): boolean };
        }
      ).__tauriMock.isCheckTaskCodePending(index),
    { index },
  );
}

export async function releaseCheckTaskCode(
  page: Page,
  index = 0,
): Promise<void> {
  await page.evaluate(
    async ({ index }) => {
      (
        window as unknown as {
          __tauriMock: { releaseCheckTaskCode(index: number): void };
        }
      ).__tauriMock.releaseCheckTaskCode(index);
      await Promise.resolve();
      await Promise.resolve();
    },
    { index },
  );
}

export async function getCheckTaskCodeCalls(page: Page): Promise<unknown[]> {
  return page.evaluate(() =>
    (
      window as unknown as {
        __tauriMock: { getCheckTaskCodeCalls(): unknown[] };
      }
    ).__tauriMock.getCheckTaskCodeCalls(),
  );
}

export async function isSaveTeamPending(
  page: Page,
  index = 0,
): Promise<boolean> {
  return page.evaluate(
    ({ index }) =>
      (
        window as unknown as {
          __tauriMock: { isSaveTeamPending(index: number): boolean };
        }
      ).__tauriMock.isSaveTeamPending(index),
    { index },
  );
}

export async function releaseSaveTeam(page: Page, index = 0): Promise<void> {
  await page.evaluate(
    async ({ index }) => {
      (
        window as unknown as {
          __tauriMock: { releaseSaveTeam(index: number): void };
        }
      ).__tauriMock.releaseSaveTeam(index);
      await Promise.resolve();
      await Promise.resolve();
    },
    { index },
  );
}

export async function getSaveTeamCalls(page: Page): Promise<unknown[]> {
  return page.evaluate(() =>
    (
      window as unknown as {
        __tauriMock: { getSaveTeamCalls(): unknown[] };
      }
    ).__tauriMock.getSaveTeamCalls(),
  );
}

export async function isCheckTemplatePending(
  page: Page,
  index = 0,
): Promise<boolean> {
  return page.evaluate(
    ({ index }) =>
      (
        window as unknown as {
          __tauriMock: { isCheckTemplatePending(index: number): boolean };
        }
      ).__tauriMock.isCheckTemplatePending(index),
    { index },
  );
}

export async function releaseCheckTemplate(
  page: Page,
  index = 0,
): Promise<void> {
  await page.evaluate(
    async ({ index }) => {
      (
        window as unknown as {
          __tauriMock: { releaseCheckTemplate(index: number): void };
        }
      ).__tauriMock.releaseCheckTemplate(index);
      await Promise.resolve();
      await Promise.resolve();
    },
    { index },
  );
}

export async function getCheckTemplateCalls(
  page: Page,
): Promise<unknown[]> {
  return page.evaluate(() =>
    (
      window as unknown as {
        __tauriMock: { getCheckTemplateCalls(): unknown[] };
      }
    ).__tauriMock.getCheckTemplateCalls(),
  );
}

export async function isSaveTemplatePending(
  page: Page,
  index = 0,
): Promise<boolean> {
  return page.evaluate(
    ({ index }) =>
      (
        window as unknown as {
          __tauriMock: { isSaveTemplatePending(index: number): boolean };
        }
      ).__tauriMock.isSaveTemplatePending(index),
    { index },
  );
}

export async function releaseSaveTemplate(
  page: Page,
  index = 0,
): Promise<void> {
  await page.evaluate(
    async ({ index }) => {
      (
        window as unknown as {
          __tauriMock: { releaseSaveTemplate(index: number): void };
        }
      ).__tauriMock.releaseSaveTemplate(index);
      await Promise.resolve();
      await Promise.resolve();
    },
    { index },
  );
}

export async function getSaveTemplateCalls(
  page: Page,
): Promise<unknown[]> {
  return page.evaluate(() =>
    (
      window as unknown as {
        __tauriMock: { getSaveTemplateCalls(): unknown[] };
      }
    ).__tauriMock.getSaveTemplateCalls(),
  );
}
