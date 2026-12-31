import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { createRawSnippet, tick } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { EditorView } from '@codemirror/view';
import EditorScreen from './EditorScreen.svelte';
import { getSkillBudgetRules, getTeam, saveTeam } from '../api/teams';
import {
  checkTemplate,
  listTemplates,
  saveTemplate,
} from '../api/templates';
import { checkTaskCode } from '../api/simulation';
import type {
  CheckTemplateResult,
  PlayerTasks,
  SaveTemplateRequest,
  SkillBudgetRules,
  Task,
  TaskTemplate,
  TeamDetails,
  TeamSummary,
} from '../api/types';
import { messages } from '../i18n';
import { cloneTeam, type EditorPaneContext } from '../editor/session';
import { formatGridCell } from '../editor/pitchModel';

vi.mock('../api/teams', () => ({
  getTeam: vi.fn(),
  saveTeam: vi.fn(),
  getSkillBudgetRules: vi.fn(),
}));

vi.mock('../api/templates', () => ({
  listTemplates: vi.fn(),
  checkTemplate: vi.fn(),
  saveTemplate: vi.fn(),
}));

vi.mock('../api/simulation', () => ({
  checkTaskCode: vi.fn(),
}));

const getTeamMock = vi.mocked(getTeam);
const saveTeamMock = vi.mocked(saveTeam);
const getSkillBudgetRulesMock = vi.mocked(getSkillBudgetRules);
const listTemplatesMock = vi.mocked(listTemplates);
const checkTemplateMock = vi.mocked(checkTemplate);
const saveTemplateMock = vi.mocked(saveTemplate);
const checkTaskCodeMock = vi.mocked(checkTaskCode);

const teamSummary: TeamSummary = {
  team_id: 'arsenal',
  display_name: 'Arsenal',
};

function deferred<T>() {
  let resolve!: (value: T) => void;
  let reject!: (reason?: unknown) => void;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

function rulesFixture(): SkillBudgetRules {
  const rows = [
    [10, 0, 0],
    [20, 1, 1],
    [30, 1, 2],
    [40, 1, 3],
    [50, 2, 5],
    [60, 2, 7],
    [70, 4, 11],
    [80, 4, 15],
    [90, 8, 23],
    [100, 8, 31],
  ] as const;
  return {
    preset_budgets: [300, 500, 750, 1000, null],
    cost_table: rows.map(([value, step_cost, cumulative_cost]) => ({
      value,
      step_cost,
      cumulative_cost,
    })),
  };
}

function templatesFixture(): TaskTemplate[] {
  return [
    {
      id: 'press',
      name: 'Press or attack',
      group: 'play',
      description: 'Press if among {let press_count = 3} closest ({press_count}).',
      code: 'if is_among_closest_to_ball(count = press_count) then\n    decision: chase_ball\nend if\ndecision: run_to attack_position',
    },
    {
      id: 'run',
      name: 'Run to attack',
      group: 'play',
      description: 'Run to attack.',
      code: 'decision: run_to attack_position',
    },
    {
      id: 'kick',
      name: 'Set piece kick',
      group: 'setpiece',
      description: 'Kick the set piece.',
      code: 'decision: default_set_piece_kick',
    },
  ];
}

function code(codeValue = 'decision: stop'): Task {
  return { kind: 'code', code: codeValue };
}

function tasksFor(): PlayerTasks {
  return {
    i_have_ball: { kind: 'template', template_id: 'press', params: {} },
    ball_is_free: code('decision: stop'),
    team_has_ball: { kind: 'template', template_id: 'run', params: {} },
    opponent_has_ball: code('decision: stop'),
    i_have_set_piece: { kind: 'template', template_id: 'kick', params: {} },
    team_has_set_piece: code('decision: stop'),
    opponent_has_set_piece: code('decision: stop'),
  };
}

function makeTeam(skillBudget: number | null = 500): TeamDetails {
  return {
    team_id: 'arsenal',
    display_name: 'Arsenal',
    skill_budget: skillBudget,
    players: Array.from({ length: 11 }, (_, index) => {
      const number = index + 1;
      return {
        number,
        name: `Player ${number}`,
        static_attributes: {
          speed_rate: 50,
          reaction_rate: 50,
          tackle_rate: 50,
          shot_power: 50,
          shot_accuracy: 50,
        },
        play_positions: {
          basic: formatGridCell({ c: number, r: number + 2 }),
          attack: formatGridCell({ c: number + 11, r: number + 20 }),
          defence: formatGridCell({ c: number, r: number }),
        },
        set_piece_positions: {
          'kick off own': number === 1 ? 'on_ball' : formatGridCell({ c: number, r: number + 10 }),
        },
        tasks: tasksFor(),
      };
    }),
  };
}

function snippetWithButtons(
  testId: string,
  buttons: Array<{
    testId: string;
    onClick: (context: EditorPaneContext) => void;
  }>,
) {
  return createRawSnippet<[EditorPaneContext]>((getContext) => ({
    render: () =>
      `<div data-testid="${testId}">${buttons
        .map(
          (button) =>
            `<button type="button" data-testid="${button.testId}">${button.testId}</button>`,
        )
        .join('')}</div>`,
    setup: (element) => {
      for (const button of buttons) {
        element
          .querySelector(`[data-testid="${button.testId}"]`)!
          .addEventListener('click', () => button.onClick(getContext()));
      }
    },
  }));
}

function renderEditor(props: Record<string, unknown> = {}) {
  const onexit = vi.fn();
  const view = render(EditorScreen, { team: teamSummary, onexit, ...props });
  return { ...view, onexit };
}

async function renderLoaded(
  options: {
    team?: TeamDetails;
    templates?: TaskTemplate[];
    leftPane?: ReturnType<typeof snippetWithButtons>;
    centerPane?: ReturnType<typeof snippetWithButtons>;
    rightPane?: ReturnType<typeof snippetWithButtons>;
  } = {},
) {
  getTeamMock.mockResolvedValue(options.team ?? makeTeam());
  getSkillBudgetRulesMock.mockResolvedValue(rulesFixture());
  listTemplatesMock.mockResolvedValue(options.templates ?? templatesFixture());
  saveTeamMock.mockResolvedValue(undefined);
  checkTaskCodeMock.mockResolvedValue({ errors: [], warnings: [] });
  const view = renderEditor({
    leftPane: options.leftPane,
    centerPane: options.centerPane,
    rightPane: options.rightPane,
  });
  await waitFor(() => {
    expect(listTemplatesMock).toHaveBeenCalledTimes(1);
  });
  await waitFor(() => {
    if (options.leftPane || options.centerPane) {
      expect(
        screen.queryByTestId('harness-left') ??
          screen.queryByTestId('harness-center'),
      ).not.toBeNull();
    } else {
      expect(screen.getByTestId('tasks-editor-pane')).toBeTruthy();
    }
  });
  return view;
}

function getEditorView(testId: string): EditorView {
  const wrapper = screen.getByTestId(testId);
  const content = wrapper.querySelector<HTMLElement>('.cm-content');
  const view = content ? EditorView.findFromDOM(content) : null;
  if (!view) {
    throw new Error('editor view is missing');
  }
  return view;
}

async function setEditorValue(testId: string, value: string) {
  const view = getEditorView(testId);
  view.dispatch({
    changes: { from: 0, to: view.state.doc.length, insert: value },
  });
  await tick();
}

describe('EditorScreen loading lifecycle', () => {
  beforeEach(() => {
    getTeamMock.mockReset();
    saveTeamMock.mockReset();
    getSkillBudgetRulesMock.mockReset();
    listTemplatesMock.mockReset();
    checkTaskCodeMock.mockReset();
    vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(
      null as unknown as CanvasRenderingContext2D,
    );
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('loads team, budget rules, and templates in parallel without running global check', async () => {
    const pendingTeam = deferred<TeamDetails>();
    const pendingRules = deferred<SkillBudgetRules>();
    const pendingTemplates = deferred<TaskTemplate[]>();
    getTeamMock.mockReturnValue(pendingTeam.promise);
    getSkillBudgetRulesMock.mockReturnValue(pendingRules.promise);
    listTemplatesMock.mockReturnValue(pendingTemplates.promise);
    renderEditor();

    expect(getTeamMock).toHaveBeenCalledWith('arsenal');
    expect(getSkillBudgetRulesMock).toHaveBeenCalledTimes(1);
    expect(listTemplatesMock).toHaveBeenCalledTimes(1);
    expect(checkTaskCodeMock).not.toHaveBeenCalled();

    pendingTeam.resolve(makeTeam());
    pendingRules.resolve(rulesFixture());
    pendingTemplates.resolve(templatesFixture());
    await waitFor(() => {
      expect(screen.getByTestId('tasks-editor-pane')).toBeTruthy();
    });
    expect(checkTaskCodeMock).not.toHaveBeenCalled();
  });

  it.each<[string, () => void]>([
    [
      'getTeam',
      () =>
        getTeamMock.mockRejectedValue({
          code: 'STORAGE_ERROR',
          message: 'missing',
        }),
    ],
    [
      'getSkillBudgetRules',
      () =>
        getSkillBudgetRulesMock.mockRejectedValue({
          code: 'STORAGE_ERROR',
          message: 'rules missing',
        }),
    ],
    [
      'listTemplates',
      () =>
        listTemplatesMock.mockRejectedValue({
          code: 'STORAGE_ERROR',
          message: 'templates missing',
        }),
    ],
  ])(
    'displays a localized load error modal when %s fails and returns home on close',
    async (_label, fail) => {
      getTeamMock.mockResolvedValue(makeTeam());
      getSkillBudgetRulesMock.mockResolvedValue(rulesFixture());
      listTemplatesMock.mockResolvedValue(templatesFixture());
      fail();
      const view = renderEditor();

      await waitFor(() => {
        expect(screen.getByTestId('editor-error-dialog')).toBeTruthy();
      });
      expect(
        screen.getByTestId('editor-error-message').textContent?.trim(),
      ).toBe(messages.editor.loadErrors.STORAGE_ERROR);
      await fireEvent.click(screen.getByTestId('editor-error-close-btn'));
      expect(view.onexit).toHaveBeenCalledTimes(1);
      expect(screen.queryByTestId('editor-error-dialog')).toBeNull();
      view.unmount();
    },
  );

  it('discards stale load responses after exiting during loading', async () => {
    const pending = deferred<TeamDetails>();
    getTeamMock.mockReturnValue(pending.promise);
    getSkillBudgetRulesMock.mockResolvedValue(rulesFixture());
    listTemplatesMock.mockResolvedValue(templatesFixture());
    const view = renderEditor();

    await fireEvent.click(screen.getByTestId('editor-back-btn'));
    expect(view.onexit).toHaveBeenCalledTimes(1);
    pending.resolve(makeTeam());
    await tick();
    await tick();

    expect(view.onexit).toHaveBeenCalledTimes(1);
    expect(screen.queryByTestId('editor-error-dialog')).toBeNull();
    expect(screen.queryByTestId('tasks-editor-pane')).toBeNull();
    view.unmount();
  });
});

describe('EditorScreen shell layout', () => {
  beforeEach(() => {
    getTeamMock.mockReset();
    saveTeamMock.mockReset();
    getSkillBudgetRulesMock.mockReset();
    listTemplatesMock.mockReset();
    checkTaskCodeMock.mockReset();
    vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(
      null as unknown as CanvasRenderingContext2D,
    );
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('renders only team display_name and Back in the toolbar', async () => {
    const view = await renderLoaded();
    const toolbar = screen.getByTestId('editor-toolbar');
    const left = within(toolbar).getByTestId('editor-toolbar-left');
    const right = within(toolbar).getByTestId('editor-toolbar-right');
    const teamName = within(left).getByTestId('editor-team-name');

    expect(teamName.textContent?.trim()).toBe('Arsenal');
    expect(left.children).toHaveLength(1);
    const buttons = within(toolbar).getAllByRole('button');
    expect(buttons).toHaveLength(1);
    expect(buttons[0].textContent?.trim()).toBe(messages.editor.back);
    expect(buttons[0]).toBe(screen.getByTestId('editor-back-btn'));
    expect(within(right).getByTestId('editor-back-btn')).toBe(buttons[0]);
    expect(toolbar.querySelectorAll('select, input, textarea')).toHaveLength(0);
    view.unmount();
  });

  it('renders only skills in the right inspector and collapses to a clean rail', async () => {
    const view = await renderLoaded();
    const rightBody = screen.getByTestId('editor-right-body');

    expect(within(rightBody).getByTestId('inspector-skills-section')).toBeTruthy();
    expect(
      within(rightBody).queryByTestId(/^inspector-help-section-/),
    ).toBeNull();
    expect(rightBody.querySelectorAll('[data-testid^="inspector-help-"]')).toHaveLength(
      0,
    );

    await fireEvent.click(screen.getByTestId('editor-collapse-inspector-btn'));
    expect(screen.queryByTestId('editor-right-splitter')).toBeNull();
    const rail = screen.getByTestId('editor-right-expand-rail');
    expect(rail.querySelector('.ai-rail-chevron')?.textContent).toBe('«');
    expect(rail.children).toHaveLength(1);

    await fireEvent.click(screen.getByTestId('editor-expand-inspector-btn'));
    expect(screen.getByTestId('editor-right-splitter')).toBeTruthy();
    expect(screen.getByTestId('inspector-skills-section')).toBeTruthy();
    view.unmount();
  });

  it('mounts optional left, center, and right snippets into their pane slots', async () => {
    const leftPane = snippetWithButtons('harness-left', [
      { testId: 'left-btn', onClick: () => {} },
    ]);
    const centerPane = snippetWithButtons('harness-center', [
      { testId: 'center-btn', onClick: () => {} },
    ]);
    const rightPane = snippetWithButtons('harness-right', [
      { testId: 'right-btn', onClick: () => {} },
    ]);
    const view = await renderLoaded({ leftPane, centerPane, rightPane });
    expect(screen.getByTestId('harness-left')).toBeTruthy();
    expect(screen.getByTestId('harness-center')).toBeTruthy();
    expect(screen.getByTestId('harness-right')).toBeTruthy();
    view.unmount();
  });
});

describe('EditorScreen auto-save behavior', () => {
  beforeEach(() => {
    getTeamMock.mockReset();
    saveTeamMock.mockReset();
    getSkillBudgetRulesMock.mockReset();
    listTemplatesMock.mockReset();
    checkTaskCodeMock.mockReset();
    vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(
      null as unknown as CanvasRenderingContext2D,
    );
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('does not save during position preview and serializes/coalesces committed edits', async () => {
    const firstSave = deferred<void>();
    const secondSave = deferred<void>();
    saveTeamMock.mockReturnValueOnce(firstSave.promise).mockReturnValueOnce(secondSave.promise);
    const leftPane = snippetWithButtons('harness-left', [
      {
        testId: 'preview-pos',
        onClick: (context) => {
          const next = cloneTeam(context.team);
          next.players[0].play_positions.basic = 'D4';
          context.onPositionsPreview(next);
        },
      },
      {
        testId: 'commit-pos',
        onClick: (context) => {
          const next = cloneTeam(context.team);
          next.players[0].play_positions.basic = 'E5';
          context.onPositionsCommit(next);
        },
      },
    ]);
    const centerPane = snippetWithButtons('harness-center', [
      {
        testId: 'edit-task',
        onClick: (context) => {
          context.onTaskChange(1, 'i_have_ball', {
            kind: 'code',
            code: 'decision: changed',
          });
        },
      },
    ]);
    const view = await renderLoaded({ leftPane, centerPane });

    await fireEvent.click(screen.getByTestId('preview-pos'));
    expect(saveTeamMock).not.toHaveBeenCalled();

    await fireEvent.click(screen.getByTestId('commit-pos'));
    expect(saveTeamMock).toHaveBeenCalledTimes(1);
    const firstPayload = saveTeamMock.mock.calls[0][1];
    expect(firstPayload.players[0].play_positions.basic).toBe('E5');

    await fireEvent.click(screen.getByTestId('edit-task'));
    expect(saveTeamMock).toHaveBeenCalledTimes(1);

    firstSave.resolve();
    await waitFor(() => {
      expect(saveTeamMock).toHaveBeenCalledTimes(2);
    });
    const secondPayload = saveTeamMock.mock.calls[1][1];
    expect(secondPayload.players[0].play_positions.basic).toBe('E5');
    expect(secondPayload.players[0].tasks.i_have_ball).toEqual({
      kind: 'code',
      code: 'decision: changed',
    });

    secondSave.resolve();
    await waitFor(() => {
      expect(screen.getByTestId('harness-center')).toBeTruthy();
    });
    view.unmount();
  });

  it('auto-saves skill clicks through the skills inspector', async () => {
    const view = await renderLoaded({ team: makeTeam(null) });
    saveTeamMock.mockClear();

    await fireEvent.click(
      screen.getByTestId('inspector-skill-cube-speed_rate-100'),
    );
    await waitFor(() => {
      expect(saveTeamMock).toHaveBeenCalledTimes(1);
    });
    const team = saveTeamMock.mock.calls[0][1];
    expect(team.players[0].static_attributes.speed_rate).toBe(100);
    view.unmount();
  });

  it('auto-saves template selection and skips save on re-selecting the same template', async () => {
    const view = await renderLoaded();
    saveTeamMock.mockClear();

    await fireEvent.click(screen.getByTestId('task-change-btn-i_have_ball'));
    expect(screen.getByTestId('task-picker-dialog')).toBeTruthy();
    await fireEvent.click(screen.getByTestId('task-picker-template-apply-btn'));
    expect(saveTeamMock).not.toHaveBeenCalled();
    expect(screen.queryByTestId('task-picker-dialog')).toBeNull();

    await fireEvent.click(screen.getByTestId('task-change-btn-i_have_ball'));
    await fireEvent.click(screen.getByTestId('task-picker-template-run'));
    await fireEvent.click(screen.getByTestId('task-picker-template-apply-btn'));
    await waitFor(() => {
      expect(saveTeamMock).toHaveBeenCalledTimes(1);
    });
    expect(saveTeamMock.mock.calls[0][1].players[0].tasks.i_have_ball).toEqual({
      kind: 'template',
      template_id: 'run',
      params: {},
    });
    view.unmount();
  });

  it('auto-saves inline code applied from the direct code tab', async () => {
    const view = await renderLoaded();
    saveTeamMock.mockClear();
    checkTaskCodeMock.mockResolvedValue({ errors: [], warnings: [] });

    await fireEvent.click(screen.getByTestId('task-change-btn-ball_is_free'));
    expect(screen.getByTestId('task-picker-code-tab')).toBeTruthy();
    await setEditorValue('task-picker-code-editor', 'decision: chase_ball');
    await fireEvent.click(screen.getByTestId('task-picker-apply-btn'));
    await waitFor(() => {
      expect(saveTeamMock).toHaveBeenCalledTimes(1);
    });
    expect(saveTeamMock.mock.calls[0][1].players[0].tasks.ball_is_free).toEqual({
      kind: 'code',
      code: 'decision: chase_ball',
    });
    expect(checkTaskCodeMock).toHaveBeenCalledWith({
      code: 'decision: chase_ball',
      player_number: 1,
    });
    expect(screen.queryByTestId('task-picker-dialog')).toBeNull();
    view.unmount();
  });

  it('commits parameter edits on blur without debounce and flushes focused edits on exit', async () => {
    const view = await renderLoaded();
    saveTeamMock.mockClear();
    const input = screen.getByTestId(
      'task-param-input-i_have_ball-press_count',
    ) as HTMLInputElement;

    await fireEvent.input(input, { target: { value: '7' } });
    expect(saveTeamMock).not.toHaveBeenCalled();
    await fireEvent.blur(input);
    await waitFor(() => {
      expect(saveTeamMock).toHaveBeenCalledTimes(1);
    });
    expect(saveTeamMock.mock.calls[0][1].players[0].tasks.i_have_ball).toEqual({
      kind: 'template',
      template_id: 'press',
      params: { press_count: '7' },
    });
    view.unmount();
  });

  it('flushes a still-focused parameter input before awaiting Back exit', async () => {
    const pendingSave = deferred<void>();
    const view = await renderLoaded();
    saveTeamMock.mockReset();
    saveTeamMock.mockReturnValue(pendingSave.promise);
    const input = screen.getByTestId(
      'task-param-input-i_have_ball-press_count',
    ) as HTMLInputElement;
    await fireEvent.input(input, { target: { value: '9' } });

    await fireEvent.click(screen.getByTestId('editor-back-btn'));
    expect(saveTeamMock).toHaveBeenCalledTimes(1);
    expect(saveTeamMock.mock.calls[0][1].players[0].tasks.i_have_ball).toEqual({
      kind: 'template',
      template_id: 'press',
      params: { press_count: '9' },
    });
    expect(view.onexit).not.toHaveBeenCalled();

    pendingSave.resolve();
    await waitFor(() => {
      expect(view.onexit).toHaveBeenCalledTimes(1);
    });
    view.unmount();
  });

  it('Back awaits an active save and exits after success', async () => {
    const pendingSave = deferred<void>();
    const centerPane = snippetWithButtons('harness-center', [
      {
        testId: 'edit-task',
        onClick: (context) =>
          context.onTaskChange(1, 'i_have_ball', {
            kind: 'code',
            code: 'decision: changed',
          }),
      },
    ]);
    const view = await renderLoaded({ centerPane });
    saveTeamMock.mockReset();
    saveTeamMock.mockReturnValue(pendingSave.promise);

    await fireEvent.click(screen.getByTestId('edit-task'));
    expect(saveTeamMock).toHaveBeenCalledTimes(1);
    await fireEvent.click(screen.getByTestId('editor-back-btn'));
    expect(view.onexit).not.toHaveBeenCalled();
    expect(screen.queryByTestId('editor-exit-dialog')).toBeNull();

    pendingSave.resolve();
    await waitFor(() => {
      expect(view.onexit).toHaveBeenCalledTimes(1);
    });
    view.unmount();
  });

  it('Back exits immediately without confirmation when clean', async () => {
    const view = await renderLoaded();
    await fireEvent.click(screen.getByTestId('editor-back-btn'));
    expect(view.onexit).toHaveBeenCalledTimes(1);
    expect(screen.queryByTestId('editor-exit-dialog')).toBeNull();
    view.unmount();
  });

  it('prompts exit confirmation only after the last auto-save failed', async () => {
    const centerPane = snippetWithButtons('harness-center', [
      {
        testId: 'edit-task',
        onClick: (context) =>
          context.onTaskChange(1, 'i_have_ball', {
            kind: 'code',
            code: 'decision: changed',
          }),
      },
    ]);
    const view = await renderLoaded({ centerPane });
    saveTeamMock.mockReset();
    saveTeamMock.mockRejectedValue({ code: 'STORAGE_ERROR', message: 'disk full' });

    await fireEvent.click(screen.getByTestId('edit-task'));
    await waitFor(() => {
      expect(screen.getByTestId('editor-error-dialog')).toBeTruthy();
    });
    expect(
      screen.getByTestId('editor-error-message').textContent?.trim(),
    ).toBe(messages.editor.saveErrors.STORAGE_ERROR);
    await fireEvent.click(screen.getByTestId('editor-error-close-btn'));
    expect(screen.getByTestId('editor-screen')).toBeTruthy();
    expect(view.onexit).not.toHaveBeenCalled();

    await fireEvent.click(screen.getByTestId('editor-back-btn'));
    expect(screen.getByTestId('editor-exit-dialog')).toBeTruthy();
    expect(view.onexit).not.toHaveBeenCalled();
    await fireEvent.click(screen.getByTestId('editor-exit-cancel-btn'));
    expect(screen.queryByTestId('editor-exit-dialog')).toBeNull();
    expect(view.onexit).not.toHaveBeenCalled();

    await fireEvent.click(screen.getByTestId('editor-back-btn'));
    await fireEvent.click(screen.getByTestId('editor-exit-confirm-btn'));
    expect(view.onexit).toHaveBeenCalledTimes(1);
    view.unmount();
  });

  it('shows a check error modal without closing the task modal or losing the draft', async () => {
    const view = await renderLoaded();
    checkTaskCodeMock.mockRejectedValue({
      code: 'SIMULATION_ERROR',
      message: 'checker failed',
    });

    await fireEvent.click(screen.getByTestId('task-change-btn-ball_is_free'));
    await fireEvent.click(screen.getByTestId('task-picker-apply-btn'));
    await waitFor(() => {
      expect(screen.getByTestId('editor-error-dialog')).toBeTruthy();
    });
    expect(
      screen.getByTestId('editor-error-message').textContent?.trim(),
    ).toBe(messages.editor.checkErrors.SIMULATION_ERROR);
    expect(screen.getByTestId('task-picker-dialog')).toBeTruthy();
    expect(view.onexit).not.toHaveBeenCalled();

    await fireEvent.click(screen.getByTestId('editor-error-close-btn'));
    expect(screen.getByTestId('task-picker-dialog')).toBeTruthy();
    expect(screen.queryByTestId('editor-error-dialog')).toBeNull();
    expect(screen.getByTestId('editor-screen')).toBeTruthy();
    view.unmount();
  });
});

describe('EditorScreen template editor integration', () => {
  const tasksLabels = messages.editor.tasks;
  const modalLabels = messages.editor.templateModal;

  beforeEach(() => {
    getTeamMock.mockReset();
    saveTeamMock.mockReset();
    getSkillBudgetRulesMock.mockReset();
    listTemplatesMock.mockReset();
    checkTemplateMock.mockReset();
    saveTemplateMock.mockReset();
    checkTaskCodeMock.mockReset();
    vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(
      null as unknown as CanvasRenderingContext2D,
    );
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  async function openTemplatesTab() {
    await fireEvent.click(screen.getByTestId('tasks-tab-templates'));
  }

  async function fillTemplateModal(
    values: { name?: string; description?: string; code?: string } = {},
  ) {
    if (values.name !== undefined) {
      await fireEvent.input(screen.getByTestId('template-modal-name-input'), {
        target: { value: values.name },
      });
    }
    if (values.description !== undefined) {
      await fireEvent.input(
        screen.getByTestId('template-modal-description-input'),
        { target: { value: values.description } },
      );
    }
    if (values.code !== undefined) {
      await setEditorValue('template-modal-code-editor', values.code);
    }
  }

  function savedFromRequest(request: SaveTemplateRequest): TaskTemplate {
    return {
      id: request.id ?? 'generated-id',
      name: request.name,
      group: request.group,
      description: request.description,
      code: request.code,
    };
  }

  it('opens create and edit template modals from the templates tab', async () => {
    const view = await renderLoaded();
    await openTemplatesTab();

    await fireEvent.click(screen.getByTestId('templates-create-btn'));
    expect(screen.getByTestId('template-modal-dialog')).toBeTruthy();
    expect(
      screen.getByTestId('template-modal-title').textContent?.trim(),
    ).toBe(modalLabels.createTitle);
    expect(
      (screen.getByTestId('template-modal-name-input') as HTMLInputElement)
        .value,
    ).toBe('');
    await fireEvent.click(screen.getByTestId('template-modal-close-btn'));
    expect(screen.queryByTestId('template-modal-dialog')).toBeNull();

    const template = templatesFixture()[0];
    await fireEvent.click(screen.getByTestId('template-edit-btn-press'));
    expect(screen.getByTestId('template-modal-dialog')).toBeTruthy();
    expect(
      screen.getByTestId('template-modal-title').textContent?.trim(),
    ).toBe(modalLabels.editTitle);
    expect(
      (screen.getByTestId('template-modal-name-input') as HTMLInputElement)
        .value,
    ).toBe(template.name);
    expect(
      (
        screen.getByTestId(
          'template-modal-description-input',
        ) as HTMLTextAreaElement
      ).value,
    ).toBe(template.description);
    await waitFor(() => {
      expect(
        getEditorView('template-modal-code-editor').state.doc.toString(),
      ).toBe(template.code);
    });
    view.unmount();
  });

  it('creates a template, refreshes the templates tab and task picker, and skips saveTeam', async () => {
    const view = await renderLoaded();
    saveTeamMock.mockClear();
    checkTemplateMock.mockResolvedValue({ errors: [], warnings: [] });
    saveTemplateMock.mockImplementation(async (request) =>
      savedFromRequest(request),
    );
    await openTemplatesTab();
    expect(screen.getByTestId('templates-count').textContent?.trim()).toBe(
      tasksLabels.templatesCount(3),
    );

    await fireEvent.click(screen.getByTestId('templates-create-btn'));
    await fillTemplateModal({
      name: '  Created  ',
      description: '  Created description  ',
      code: 'decision: stop',
    });
    await fireEvent.click(screen.getByTestId('template-modal-save-btn'));

    await waitFor(() => {
      expect(screen.queryByTestId('template-modal-dialog')).toBeNull();
    });
    expect(checkTemplateMock).toHaveBeenCalledWith({
      description: '  Created description  ',
      code: 'decision: stop',
    });
    expect(saveTemplateMock).toHaveBeenCalledWith({
      id: null,
      name: 'Created',
      group: 'play',
      description: 'Created description',
      code: 'decision: stop',
    });
    expect(saveTeamMock).not.toHaveBeenCalled();

    expect(screen.getByTestId('templates-count').textContent?.trim()).toBe(
      tasksLabels.templatesCount(4),
    );
    const list = screen.getByTestId('templates-list');
    expect(
      Array.from(list.children).map((child) =>
        child.getAttribute('data-testid'),
      ),
    ).toEqual([
      'template-row-generated-id',
      'template-row-press',
      'template-row-run',
      'template-row-kick',
    ]);
    expect(
      screen.getByTestId('template-name-generated-id').textContent?.trim(),
    ).toBe('Created');

    await fireEvent.click(screen.getByTestId('tasks-tab-play'));
    await fireEvent.click(screen.getByTestId('task-change-btn-i_have_ball'));
    expect(
      screen.getByTestId('task-picker-template-generated-id'),
    ).toBeTruthy();
    expect(
      within(screen.getByTestId('task-picker-template-list'))
        .getAllByRole('button')
        .map((button) => button.getAttribute('data-testid')),
    ).toEqual([
      'task-picker-template-generated-id',
      'task-picker-template-press',
      'task-picker-template-run',
    ]);
    view.unmount();
  });

  it('edits an existing template and reflects the update in the templates tab and player cards', async () => {
    const view = await renderLoaded();
    saveTeamMock.mockClear();
    checkTemplateMock.mockResolvedValue({ errors: [], warnings: [] });
    saveTemplateMock.mockImplementation(async (request) =>
      savedFromRequest(request),
    );
    await openTemplatesTab();
    await fireEvent.click(screen.getByTestId('template-edit-btn-press'));

    await fillTemplateModal({
      name: 'Renamed Press',
      description: 'Updated description {let x = 1}',
      code: 'decision: pass_to teammate 9',
    });
    await fireEvent.click(screen.getByTestId('template-modal-group-setpiece'));
    await fireEvent.click(screen.getByTestId('template-modal-save-btn'));

    await waitFor(() => {
      expect(screen.queryByTestId('template-modal-dialog')).toBeNull();
    });
    expect(saveTemplateMock).toHaveBeenCalledWith({
      id: 'press',
      name: 'Renamed Press',
      group: 'setpiece',
      description: 'Updated description {let x = 1}',
      code: 'decision: pass_to teammate 9',
    });
    expect(saveTeamMock).not.toHaveBeenCalled();

    expect(
      screen.getByTestId('template-name-press').textContent?.trim(),
    ).toBe('Renamed Press');
    expect(
      screen.getByTestId('template-group-badge-press').textContent?.trim(),
    ).toBe(tasksLabels.templateGroupSetPiece);

    await fireEvent.click(screen.getByTestId('tasks-tab-play'));
    expect(
      screen.getByTestId('task-template-name-i_have_ball').textContent?.trim(),
    ).toBe('Renamed Press');
    expect(
      screen.getByTestId('task-description-i_have_ball').textContent,
    ).toContain('Updated description');

    await fireEvent.click(screen.getByTestId('task-change-btn-i_have_ball'));
    expect(
      screen.getByTestId('task-picker-template-press').textContent,
    ).toContain('Renamed Press');
    view.unmount();
  });

  it('shows an EditorErrorModal for checkTemplate failures, keeps the modal draft, and orders Escape', async () => {
    const view = await renderLoaded();
    checkTemplateMock.mockRejectedValue({
      code: 'SIMULATION_ERROR',
      message: 'checker failed',
    });
    await openTemplatesTab();
    await fireEvent.click(screen.getByTestId('templates-create-btn'));
    await fillTemplateModal({
      name: 'Draft Name',
      description: 'Draft description',
      code: 'decision: stop',
    });

    await fireEvent.click(screen.getByTestId('template-modal-check-btn'));
    await waitFor(() => {
      expect(screen.getByTestId('editor-error-dialog')).toBeTruthy();
    });
    expect(
      screen.getByTestId('editor-error-message').textContent?.trim(),
    ).toBe(messages.editor.templateCheckErrors.SIMULATION_ERROR);
    expect(screen.getByTestId('template-modal-dialog')).toBeTruthy();
    expect(
      (screen.getByTestId('template-modal-name-input') as HTMLInputElement)
        .value,
    ).toBe('Draft Name');
    expect(
      (
        screen.getByTestId(
          'template-modal-description-input',
        ) as HTMLTextAreaElement
      ).value,
    ).toBe('Draft description');

    const dialog = screen.getByTestId('template-modal-dialog');
    const errorDialog = screen.getByTestId('editor-error-dialog');
    expect(
      dialog.compareDocumentPosition(errorDialog) &
        Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy();

    await fireEvent.keyDown(window, { key: 'Escape' });
    expect(screen.queryByTestId('editor-error-dialog')).toBeNull();
    expect(screen.getByTestId('template-modal-dialog')).toBeTruthy();
    expect(
      (screen.getByTestId('template-modal-name-input') as HTMLInputElement)
        .value,
    ).toBe('Draft Name');

    await fireEvent.keyDown(window, { key: 'Escape' });
    expect(screen.queryByTestId('template-modal-dialog')).toBeNull();
    expect(view.onexit).not.toHaveBeenCalled();
    view.unmount();
  });

  it.each<[string, () => void, string]>([
    [
      'structured error',
      () =>
        saveTemplateMock.mockRejectedValue({
          code: 'STORAGE_ERROR',
          message: 'disk full',
        }),
      messages.editor.templateSaveErrors.STORAGE_ERROR,
    ],
    [
      'unexpected error',
      () =>
        saveTemplateMock.mockRejectedValue(new Error('ipc transport failed')),
      messages.editor.templateSaveErrors.unknown,
    ],
  ])(
    'shows an EditorErrorModal for saveTemplate %s failures and keeps the modal draft',
    async (_label, configureFailure, expectedMessage) => {
      const view = await renderLoaded();
      checkTemplateMock.mockResolvedValue({
        errors: [],
        warnings: [],
      } satisfies CheckTemplateResult);
      configureFailure();
      await openTemplatesTab();
      await fireEvent.click(screen.getByTestId('templates-create-btn'));
      await fillTemplateModal({
        name: 'Draft Name',
        description: 'Draft description',
        code: 'decision: stop',
      });

      await fireEvent.click(screen.getByTestId('template-modal-save-btn'));
      await waitFor(() => {
        expect(screen.getByTestId('editor-error-dialog')).toBeTruthy();
      });
      expect(
        screen.getByTestId('editor-error-message').textContent?.trim(),
      ).toBe(expectedMessage);
      expect(screen.getByTestId('template-modal-dialog')).toBeTruthy();
      expect(
        (screen.getByTestId('template-modal-name-input') as HTMLInputElement)
          .value,
      ).toBe('Draft Name');
      expect(
        (
          screen.getByTestId(
            'template-modal-description-input',
          ) as HTMLTextAreaElement
        ).value,
      ).toBe('Draft description');

      await fireEvent.click(screen.getByTestId('editor-error-close-btn'));
      expect(screen.queryByTestId('editor-error-dialog')).toBeNull();
      expect(screen.getByTestId('template-modal-dialog')).toBeTruthy();
      expect(view.onexit).not.toHaveBeenCalled();
      view.unmount();
    },
  );
});
