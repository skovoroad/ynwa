import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { tick } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import App from './App.svelte';
import { getSkillBudgetRules, getTeam, listTeams, saveTeam } from './api/teams';
import { listTemplates } from './api/templates';
import { checkTaskCode, runMatch } from './api/simulation';
import type { MatchReplay, TeamDetails, TeamSummary } from './api/types';

vi.mock('./api/teams', () => ({
  listTeams: vi.fn(),
  getTeam: vi.fn(),
  saveTeam: vi.fn(),
  getSkillBudgetRules: vi.fn(),
}));

vi.mock('./api/templates', () => ({
  listTemplates: vi.fn(),
}));

vi.mock('./api/simulation', () => ({
  runMatch: vi.fn(),
  checkTaskCode: vi.fn(),
}));

const listTeamsMock = vi.mocked(listTeams);
const getTeamMock = vi.mocked(getTeam);
const saveTeamMock = vi.mocked(saveTeam);
const getSkillBudgetRulesMock = vi.mocked(getSkillBudgetRules);
const listTemplatesMock = vi.mocked(listTemplates);
const runMatchMock = vi.mocked(runMatch);
const checkTaskCodeMock = vi.mocked(checkTaskCode);

const teams: TeamSummary[] = [
  { team_id: 'arsenal', display_name: 'Arsenal' },
  { team_id: 'chelsea', display_name: 'Chelsea' },
];

function sampleReplay(): MatchReplay {
  return {
    header: {
      width_cm: 6800,
      length_cm: 10500,
      sample_rate_hz: 20,
      duration_ms: 1000,
      teams: [
        { team_id: 'arsenal', display_name: 'Arsenal' },
        { team_id: 'chelsea', display_name: 'Chelsea' },
      ],
      players: [],
      zones: [],
    },
    frames: [
      {
        timestamp_ms: 0,
        players: [],
        ball: { x_cm: 3400, y_cm: 0, z_cm: 5200 },
        ball_owner: null,
      },
      {
        timestamp_ms: 1000,
        players: [],
        ball: { x_cm: 3400, y_cm: 0, z_cm: 5200 },
        ball_owner: null,
      },
    ],
    events: [],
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

function sampleTeamDetails(): TeamDetails {
  const code = { kind: 'code' as const, code: 'decision: stop' };
  const tasks = {
    i_have_ball: code,
    ball_is_free: code,
    team_has_ball: code,
    opponent_has_ball: code,
    i_have_set_piece: code,
    team_has_set_piece: code,
    opponent_has_set_piece: code,
  };
  return {
    team_id: 'arsenal',
    display_name: 'Arsenal',
    skill_budget: 500,
    players: [
      {
        number: 1,
        name: 'Keeper',
        static_attributes: {
          reaction_rate: 80,
          speed_rate: 50,
          tackle_rate: 40,
          shot_power: 30,
          shot_accuracy: 20,
        },
        play_positions: { basic: 'K1' },
        set_piece_positions: { 'kick off own': 'on_ball' },
        tasks,
      },
    ],
  };
}

describe('App screen navigation', () => {
  beforeEach(() => {
    listTeamsMock.mockReset();
    getTeamMock.mockReset();
    saveTeamMock.mockReset();
    getSkillBudgetRulesMock.mockReset();
    listTemplatesMock.mockReset();
    runMatchMock.mockReset();
    checkTaskCodeMock.mockReset();
    vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(
      null as unknown as CanvasRenderingContext2D,
    );
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('transitions from Home to MatchScreen on start and back to Home on exit', async () => {
    listTeamsMock.mockResolvedValue(teams);
    const pending = deferred<MatchReplay>();
    runMatchMock.mockReturnValue(pending.promise);

    render(App);

    await fireEvent.click(screen.getByTestId('home-match-btn'));
    await waitFor(() => {
      expect(
        screen.getByTestId('home-picker').querySelector('button'),
      ).toBeTruthy();
    });

    await fireEvent.click(screen.getByTestId('match-setup-start-btn'));

    await waitFor(() => {
      expect(screen.getByTestId('match-screen')).toBeTruthy();
    });
    expect(screen.queryByTestId('match-setup-dialog')).toBeNull();

    await fireEvent.click(screen.getByTestId('match-exit-btn'));
    const confirm = screen.queryByTestId('match-exit-confirm-btn');
    if (confirm) {
      await fireEvent.click(confirm);
    }

    await waitFor(() => {
      expect(
        screen.getByRole('heading', { name: 'Football::Code' }),
      ).toBeTruthy();
    });
    expect(screen.queryByTestId('match-screen')).toBeNull();
  });

  it('transitions from Home team selection to EditorScreen and back to Home on exit', async () => {
    listTeamsMock.mockResolvedValue(teams);
    getTeamMock.mockResolvedValue(sampleTeamDetails());
    getSkillBudgetRulesMock.mockResolvedValue({
      preset_budgets: [300, 500, 750, 1000, null],
      cost_table: [{ value: 10, step_cost: 0, cumulative_cost: 0 }],
    });
    listTemplatesMock.mockResolvedValue([]);
    render(App);

    await fireEvent.click(screen.getByTestId('home-my-teams-btn'));
    await waitFor(() => {
      expect(
        screen.getByTestId('team-select-list').querySelectorAll('button'),
      ).toHaveLength(teams.length);
    });
    await fireEvent.click(screen.getByTestId('team-select-confirm-btn'));

    await waitFor(() => {
      expect(screen.getByTestId('editor-screen')).toBeTruthy();
    });
    expect(screen.queryByTestId('team-select-dialog')).toBeNull();
    expect(screen.getByTestId('editor-team-name').textContent?.trim()).toBe(
      'Arsenal',
    );
    expect(getTeamMock).toHaveBeenCalledWith('arsenal');
    await waitFor(() => {
      expect(getSkillBudgetRulesMock).toHaveBeenCalledTimes(1);
      expect(listTemplatesMock).toHaveBeenCalledTimes(1);
    });
    expect(checkTaskCodeMock).not.toHaveBeenCalled();

    await fireEvent.click(screen.getByTestId('editor-back-btn'));
    await waitFor(() => {
      expect(
        screen.getByRole('heading', { name: 'Football::Code' }),
      ).toBeTruthy();
    });
    expect(screen.queryByTestId('editor-screen')).toBeNull();
  });
});

describe('App stale match responses', () => {
  beforeEach(() => {
    listTeamsMock.mockReset();
    getTeamMock.mockReset();
    saveTeamMock.mockReset();
    runMatchMock.mockReset();
    checkTaskCodeMock.mockReset();
    listTeamsMock.mockResolvedValue(teams);
    vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(
      null as unknown as CanvasRenderingContext2D,
    );
    vi.stubGlobal('requestAnimationFrame', vi.fn(() => 1));
    vi.stubGlobal('cancelAnimationFrame', vi.fn());
  });

  afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
  });

  async function startMatch() {
    await fireEvent.click(screen.getByTestId('home-match-btn'));
    await waitFor(() => {
      expect(
        screen.getByTestId('home-picker').querySelector('button'),
      ).toBeTruthy();
    });
    await fireEvent.click(screen.getByTestId('match-setup-start-btn'));
    await waitFor(() => {
      expect(screen.getByTestId('match-screen')).toBeTruthy();
    });
  }

  async function exitMatch() {
    await fireEvent.click(screen.getByTestId('match-exit-btn'));
    const confirm = screen.queryByTestId('match-exit-confirm-btn');
    if (confirm) {
      await fireEvent.click(confirm);
    }
    await waitFor(() => {
      expect(
        screen.getByRole('heading', { name: 'Football::Code' }),
      ).toBeTruthy();
    });
  }

  it('ignores a stale first-match resolve arriving before the second match resolves', async () => {
    const first = deferred<MatchReplay>();
    const second = deferred<MatchReplay>();
    runMatchMock.mockReturnValueOnce(first.promise);
    runMatchMock.mockReturnValueOnce(second.promise);
    render(App);

    await startMatch();
    await exitMatch();
    await startMatch();
    expect(runMatchMock).toHaveBeenCalledTimes(2);

    first.resolve(sampleReplay());
    await tick();
    const playButton = screen.getByTestId('match-play-btn') as HTMLButtonElement;
    expect(playButton.disabled).toBe(true);

    second.resolve(sampleReplay());
    await waitFor(() => {
      expect(playButton.disabled).toBe(false);
    });
  });

  it('ignores a stale first-match rejection arriving after the second match resolves', async () => {
    const first = deferred<MatchReplay>();
    const second = deferred<MatchReplay>();
    runMatchMock.mockReturnValueOnce(first.promise);
    runMatchMock.mockReturnValueOnce(second.promise);
    render(App);

    await startMatch();
    await exitMatch();
    await startMatch();

    second.resolve(sampleReplay());
    await waitFor(() => {
      expect(
        (screen.getByTestId('match-play-btn') as HTMLButtonElement).disabled,
      ).toBe(false);
    });

    first.reject({ code: 'SIMULATION_ERROR', message: 'late failure' });
    await tick();
    expect(screen.queryByTestId('match-error-dialog')).toBeNull();
    expect(
      (screen.getByTestId('match-play-btn') as HTMLButtonElement).disabled,
    ).toBe(false);
  });

  it('ignores a stale first-match rejection arriving before the second match resolves', async () => {
    const first = deferred<MatchReplay>();
    const second = deferred<MatchReplay>();
    runMatchMock.mockReturnValueOnce(first.promise);
    runMatchMock.mockReturnValueOnce(second.promise);
    render(App);

    await startMatch();
    await exitMatch();
    await startMatch();

    first.reject({ code: 'SIMULATION_ERROR', message: 'late failure' });
    await tick();
    expect(screen.queryByTestId('match-error-dialog')).toBeNull();
    expect(
      (screen.getByTestId('match-play-btn') as HTMLButtonElement).disabled,
    ).toBe(true);

    second.resolve(sampleReplay());
    await waitFor(() => {
      expect(
        (screen.getByTestId('match-play-btn') as HTMLButtonElement).disabled,
      ).toBe(false);
    });
  });
});
