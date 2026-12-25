import {
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from '@testing-library/svelte';
import { createRawSnippet, tick } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import EditorScreen from './EditorScreen.svelte';
import {
  getSkillBudgetRules,
  getTeam,
  saveTeam,
} from '../api/teams';
import { checkTeam } from '../api/simulation';
import type {
  CheckDiagnostic,
  CheckTeamResult,
  PlayerHandlers,
  SkillBudgetRules,
  TeamDetails,
  TeamSummary,
} from '../api/types';
import { formatApiError } from '../i18n/errors';
import { messages } from '../i18n';
import { cellToPx, computePitchMetrics } from '../editor/pitchRenderer';
import {
  formatDiagnosticText,
  type DiagnosticLabels,
} from '../editor/codeModel';
import {
  cloneTeam,
  toCheckTeamRequest,
  type EditorPaneContext,
} from '../editor/session';
import { SKILL_IDS, type SkillId } from '../editor/skillsModel';
import { formatGridCell } from '../editor/pitchModel';

vi.mock('../api/teams', () => ({
  getTeam: vi.fn(),
  saveTeam: vi.fn(),
  getSkillBudgetRules: vi.fn(),
}));

vi.mock('../api/simulation', () => ({
  checkTeam: vi.fn(),
}));

const getTeamMock = vi.mocked(getTeam);
const saveTeamMock = vi.mocked(saveTeam);
const getSkillBudgetRulesMock = vi.mocked(getSkillBudgetRules);
const checkTeamMock = vi.mocked(checkTeam);

const teamSummary: TeamSummary = {
  team_id: 'arsenal',
  display_name: 'Arsenal',
};

function makeHandlers(): PlayerHandlers {
  return {
    i_have_ball: 'decision: shoot_to_goal',
    ball_is_free: 'decision: chase_ball',
    team_has_ball: 'decision: run_to attack_position',
    opponent_has_ball: 'decision: defend',
    i_have_set_piece: 'decision: pass_to teammate 9',
    team_has_set_piece: 'decision: run_to attack_position',
    opponent_has_set_piece: 'decision: defend',
  };
}

function makeTeam(): TeamDetails {
  return {
    team_id: 'arsenal',
    display_name: 'Arsenal',
    skill_budget: 500,
    preamble: 'let attack_speed = 2',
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
        play_positions: { basic: 'K1', attack: 'K2' },
        set_piece_positions: { 'kick off own': 'on_ball' },
        handlers: makeHandlers(),
      },
      {
        number: 9,
        name: 'Striker',
        static_attributes: {
          reaction_rate: 90,
          speed_rate: 85,
          tackle_rate: 35,
          shot_power: 95,
          shot_accuracy: 88,
        },
        play_positions: { basic: 'B20', defence: 'A18' },
        set_piece_positions: {
          'kick off own': 'D5',
          'kick off opp': 'C15',
        },
        handlers: {
          ...makeHandlers(),
          i_have_ball: 'decision: pass_to teammate 7',
        },
      },
    ],
  };
}

function skillRulesFixture(): SkillBudgetRules {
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

function makeFullTeam(): TeamDetails {
  return {
    team_id: 'arsenal',
    display_name: 'Arsenal',
    skill_budget: 500,
    preamble: 'let attack_speed = 2',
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
          'kick off own':
            number === 1 ? 'on_ball' : formatGridCell({ c: number, r: number + 10 }),
        },
        handlers: makeHandlers(),
      };
    }),
  };
}

function diagnostic(severity: 'error' | 'warning'): CheckDiagnostic {
  return {
    location: { scope: 'preamble' },
    severity,
    line: 1,
    col: 1,
    message: `${severity} at 1:1`,
  };
}

function cleanResult(): CheckTeamResult {
  return { errors: [], warnings: [] };
}

function errorResult(): CheckTeamResult {
  return { errors: [diagnostic('error')], warnings: [] };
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

function createHarnessSnippets() {
  let positionEdits = 0;
  let codeEdits = 0;

  const leftPane = createRawSnippet<[EditorPaneContext]>((getContext) => ({
    render: () => `
      <div class="harness-left">
        <button data-testid="harness-edit-position" type="button">edit position</button>
        <button data-testid="harness-read-position" type="button">read position</button>
        <output data-testid="harness-position-value"></output>
        <button data-testid="harness-read-set-piece" type="button">read set piece</button>
        <output data-testid="harness-set-piece-value"></output>
      </div>
    `,
    setup: (element) => {
      element
        .querySelector('[data-testid="harness-edit-position"]')!
        .addEventListener('click', () => {
          const context = getContext();
          const next = cloneTeam(context.team);
          positionEdits += 1;
          next.players[0].play_positions.basic = `A${positionEdits}`;
          next.players[0].set_piece_positions['kick off own'] = `S${positionEdits}`;
          context.onPositionsChange(next);
        });
      element
        .querySelector('[data-testid="harness-read-position"]')!
        .addEventListener('click', () => {
          const output = element.querySelector(
            '[data-testid="harness-position-value"]',
          )!;
          output.textContent = getContext().team.players[0].play_positions.basic;
        });
      element
        .querySelector('[data-testid="harness-read-set-piece"]')!
        .addEventListener('click', () => {
          const output = element.querySelector(
            '[data-testid="harness-set-piece-value"]',
          )!;
          output.textContent =
            getContext().team.players[0].set_piece_positions['kick off own'];
        });
    },
  }));

  const centerPane = createRawSnippet<[EditorPaneContext]>((getContext) => ({
    render: () => `
      <div class="harness-center">
        <button data-testid="harness-edit-code" type="button">edit code</button>
        <button data-testid="harness-read-code" type="button">read code</button>
        <output data-testid="harness-code-value"></output>
      </div>
    `,
    setup: (element) => {
      element
        .querySelector('[data-testid="harness-edit-code"]')!
        .addEventListener('click', () => {
          const context = getContext();
          const next = cloneTeam(context.team);
          codeEdits += 1;
          next.preamble = `${context.team.preamble}\n-- edit ${codeEdits}`;
          context.onCodeChange(next);
        });
      element
        .querySelector('[data-testid="harness-read-code"]')!
        .addEventListener('click', () => {
          const output = element.querySelector(
            '[data-testid="harness-code-value"]',
          )!;
          output.textContent = getContext().team.preamble;
        });
    },
  }));

  const rightPane = createRawSnippet<[EditorPaneContext]>(() => ({
    render: () => '<div data-testid="harness-right-slot">right slot</div>',
  }));

  return { leftPane, centerPane, rightPane };
}

function createTeamProbe() {
  return createRawSnippet<[EditorPaneContext]>((getContext) => ({
    render: () => `
      <div class="harness-probe">
        <button data-testid="probe-refresh" type="button">refresh</button>
        <output data-testid="probe-p1-basic"></output>
        <output data-testid="probe-p9-basic"></output>
        <output data-testid="probe-p1-kickoff"></output>
        <output data-testid="probe-p9-kickoff"></output>
        <output data-testid="probe-selected"></output>
      </div>
    `,
    setup: (element) => {
      element
        .querySelector('[data-testid="probe-refresh"]')!
        .addEventListener('click', () => {
          const context = getContext();
          const p1 = context.team.players.find((player) => player.number === 1)!;
          const p9 = context.team.players.find((player) => player.number === 9)!;
          element.querySelector('[data-testid="probe-p1-basic"]')!.textContent =
            p1.play_positions.basic;
          element.querySelector('[data-testid="probe-p9-basic"]')!.textContent =
            p9.play_positions.basic;
          element.querySelector(
            '[data-testid="probe-p1-kickoff"]',
          )!.textContent = p1.set_piece_positions['kick off own'];
          element.querySelector(
            '[data-testid="probe-p9-kickoff"]',
          )!.textContent = p9.set_piece_positions['kick off own'];
          element.querySelector('[data-testid="probe-selected"]')!.textContent =
            String(context.selectedPlayerNumber);
        });
    },
  }));
}

function createCanvasContext() {
  return {
    fillStyle: '',
    strokeStyle: '',
    lineWidth: 1,
    font: '',
    textAlign: '',
    textBaseline: '',
    fillRect: vi.fn(),
    strokeRect: vi.fn(),
    clearRect: vi.fn(),
    beginPath: vi.fn(),
    closePath: vi.fn(),
    moveTo: vi.fn(),
    lineTo: vi.fn(),
    arc: vi.fn(),
    ellipse: vi.fn(),
    fill: vi.fn(),
    stroke: vi.fn(),
    fillText: vi.fn(),
    strokeText: vi.fn(),
    save: vi.fn(),
    restore: vi.fn(),
    setTransform: vi.fn(),
  } as unknown as CanvasRenderingContext2D;
}

function installPitchLayout() {
  vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(
    createCanvasContext(),
  );
  vi.stubGlobal('ResizeObserver', undefined);
  vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(360);
  vi.spyOn(HTMLElement.prototype, 'clientHeight', 'get').mockReturnValue(620);
  vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockReturnValue({
    x: 0,
    y: 0,
    width: 360,
    height: 620,
    top: 0,
    left: 0,
    right: 360,
    bottom: 620,
    toJSON: () => ({}),
  } as DOMRect);
}

async function pitchPointer(
  canvas: Element,
  type: 'pointerDown' | 'pointerMove' | 'pointerUp',
  cell: { c: number; r: number },
) {
  const metrics = computePitchMetrics(360, 620, 1)!;
  const point = cellToPx(metrics, cell.c, cell.r);
  await fireEvent[type](canvas, {
    clientX: point.x,
    clientY: point.y,
    pointerId: 1,
  });
  await tick();
}

async function dragPitchMarker(
  canvas: Element,
  from: { c: number; r: number },
  to: { c: number; r: number },
) {
  await pitchPointer(canvas, 'pointerDown', from);
  await pitchPointer(canvas, 'pointerMove', to);
  await pitchPointer(canvas, 'pointerUp', to);
}

async function readProbeValue(testId: string) {
  await fireEvent.click(screen.getByTestId('probe-refresh'));
  return screen.getByTestId(testId).textContent;
}

function renderEditor(
  options: {
    withSnippets?: boolean;
    centerPane?: ReturnType<typeof createTeamProbe>;
  } = {},
) {
  const onexit = vi.fn();
  const props: Record<string, unknown> = { team: teamSummary, onexit };
  if (options.withSnippets) {
    const snippets = createHarnessSnippets();
    props.leftPane = snippets.leftPane;
    props.centerPane = snippets.centerPane;
    props.rightPane = snippets.rightPane;
  } else if (options.centerPane) {
    props.centerPane = options.centerPane;
  }
  const view = render(EditorScreen, props);
  return { ...view, onexit };
}

function checkButton(): HTMLButtonElement {
  return screen.getByTestId('editor-check-btn') as HTMLButtonElement;
}

function saveButton(): HTMLButtonElement {
  return screen.getByTestId('editor-save-btn') as HTMLButtonElement;
}

function revertButton(): HTMLButtonElement {
  return screen.getByTestId('editor-revert-btn') as HTMLButtonElement;
}

function backButton(): HTMLButtonElement {
  return screen.getByTestId('editor-back-btn') as HTMLButtonElement;
}

function paneWidth(testId: string): number {
  const element = screen.getByTestId(testId) as HTMLElement;
  return Number.parseFloat(element.style.width);
}

async function readOutput(buttonTestId: string, outputTestId: string) {
  await fireEvent.click(screen.getByTestId(buttonTestId));
  return screen.getByTestId(outputTestId).textContent;
}

async function renderLoaded(
  options: {
    withSnippets?: boolean;
    initialCheck?: CheckTeamResult;
    centerPane?: ReturnType<typeof createTeamProbe>;
    team?: TeamDetails;
  } = {},
) {
  getTeamMock.mockResolvedValue(options.team ?? makeTeam());
  getSkillBudgetRulesMock.mockResolvedValue(skillRulesFixture());
  checkTeamMock.mockResolvedValue(options.initialCheck ?? cleanResult());
  const view = renderEditor({
    withSnippets: options.withSnippets,
    centerPane: options.centerPane,
  });
  const expectedState =
    (options.initialCheck ?? cleanResult()).errors.length > 0 ? 'error' : 'ok';
  await waitFor(() => {
    expect(checkTeamMock).toHaveBeenCalledTimes(1);
  });
  await waitFor(() => {
    expect(checkButton().dataset.checkState).toBe(expectedState);
  });
  return view;
}

describe('EditorScreen shell layout', () => {
  beforeEach(() => {
    getTeamMock.mockReset();
    saveTeamMock.mockReset();
    checkTeamMock.mockReset();
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('renders toolbar layout and empty structural panes without snippets', async () => {
    const pending = deferred<TeamDetails>();
    getTeamMock.mockReturnValue(pending.promise);
    renderEditor();

    const toolbar = screen.getByTestId('editor-toolbar');
    const left = within(toolbar).getByTestId('editor-toolbar-left');
    const right = within(toolbar).getByTestId('editor-toolbar-right');
    const teamName = within(left).getByTestId('editor-team-name');
    expect(teamName.textContent?.trim()).toBe(teamSummary.display_name);
    expect(
      left.compareDocumentPosition(right) & Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy();

    const toolbarButtons = within(toolbar).getAllByRole('button');
    expect(toolbarButtons).toHaveLength(4);
    expect(toolbarButtons.map((button) => button.textContent?.trim())).toEqual([
      messages.editor.check,
      messages.editor.save,
      messages.editor.revert,
      messages.editor.back,
    ]);
    expect(toolbarButtons[0]).toBe(checkButton());
    expect(toolbarButtons[1]).toBe(saveButton());
    expect(toolbarButtons[2]).toBe(revertButton());
    expect(toolbarButtons[3]).toBe(backButton());
    const actions = within(toolbar).getByTestId('editor-toolbar-actions');
    expect(within(actions).getAllByRole('button')).toEqual([
      checkButton(),
      saveButton(),
      revertButton(),
    ]);
    expect((actions as HTMLElement).style.right).toBe('285px');
    expect(within(right).getByTestId('editor-back-btn')).toBe(backButton());
    expect(left.children).toHaveLength(1);
    expect(left.children[0]).toBe(teamName);
    expect(toolbar.querySelectorAll('select, input, textarea')).toHaveLength(0);

    const workspace = screen.getByTestId('editor-workspace');
    const leftPane = screen.getByTestId('editor-left-pane');
    const centerPane = screen.getByTestId('editor-center-pane');
    const rightPane = screen.getByTestId('editor-right-pane');
    const leftSplitter = screen.getByTestId('editor-left-splitter');
    const rightSplitter = screen.getByTestId('editor-right-splitter');
    expect(workspace).toBeTruthy();
    expect(leftPane.children).toHaveLength(0);
    expect(leftPane.textContent?.trim()).toBe('');
    expect(centerPane.children).toHaveLength(0);
    expect(centerPane.textContent?.trim()).toBe('');
    expect(screen.getByTestId('editor-right-body').children).toHaveLength(0);
    expect(
      leftPane.compareDocumentPosition(leftSplitter) &
        Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy();
    expect(
      leftSplitter.compareDocumentPosition(centerPane) &
        Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy();
    expect(
      centerPane.compareDocumentPosition(rightSplitter) &
        Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy();
    expect(
      rightSplitter.compareDocumentPosition(rightPane) &
        Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy();
  });

  it('mounts optional left, center, and right snippets into their pane slots', async () => {
    await renderLoaded({ withSnippets: true });

    expect(
      within(screen.getByTestId('editor-left-pane')).getByTestId(
        'harness-edit-position',
      ),
    ).toBeTruthy();
    expect(
      within(screen.getByTestId('editor-center-pane')).getByTestId(
        'harness-edit-code',
      ),
    ).toBeTruthy();
    expect(
      within(screen.getByTestId('editor-right-body')).getByTestId(
        'harness-right-slot',
      ),
    ).toBeTruthy();
  });
});

describe('EditorScreen loading lifecycle', () => {
  beforeEach(() => {
    getTeamMock.mockReset();
    saveTeamMock.mockReset();
    checkTeamMock.mockReset();
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('disables actions while getTeam is pending', async () => {
    const pending = deferred<TeamDetails>();
    getTeamMock.mockReturnValue(pending.promise);
    renderEditor();

    expect(screen.getByTestId('editor-team-name').textContent?.trim()).toBe(
      teamSummary.display_name,
    );
    expect(checkButton().disabled).toBe(true);
    expect(saveButton().disabled).toBe(true);
    expect(revertButton().disabled).toBe(true);
    expect(backButton().disabled).toBe(false);
    expect(checkTeamMock).not.toHaveBeenCalled();
  });

  it('runs an automatic initial checkTeam after getTeam resolves', async () => {
    getTeamMock.mockResolvedValue(makeTeam());
    const pending = deferred<CheckTeamResult>();
    checkTeamMock.mockReturnValue(pending.promise);
    renderEditor();

    await waitFor(() => {
      expect(checkTeamMock).toHaveBeenCalledTimes(1);
    });
    expect(checkTeamMock).toHaveBeenCalledWith(toCheckTeamRequest(makeTeam()));
    await waitFor(() => {
      expect(checkButton().dataset.checkState).toBe('checking');
    });
    expect(checkButton().disabled).toBe(true);
    expect(saveButton().disabled).toBe(true);
    expect(revertButton().disabled).toBe(true);

    pending.resolve(cleanResult());
    await waitFor(() => {
      expect(checkButton().dataset.checkState).toBe('ok');
    });
  });

  it.each<[string, CheckTeamResult, string, boolean]>([
    ['clean', cleanResult(), 'ok', false],
    [
      'warnings-only',
      { errors: [], warnings: [diagnostic('warning')] },
      'ok',
      false,
    ],
    ['compiler errors', errorResult(), 'error', true],
  ])(
    'reflects %s initial check result in the toolbar indicator',
    async (_label, result, expectedState, hasDot) => {
      getTeamMock.mockResolvedValue(makeTeam());
      checkTeamMock.mockResolvedValue(result);
      const view = renderEditor();

      await waitFor(() => {
        expect(checkButton().dataset.checkState).toBe(expectedState);
      });

      expect(checkButton().disabled).toBe(true);
      expect(screen.queryByTestId('editor-check-error-dot') !== null).toBe(
        hasDot,
      );
      expect(saveButton().disabled).toBe(true);
      expect(revertButton().disabled).toBe(true);
      view.unmount();
    },
  );
});

describe('EditorScreen live editing, check, save, and revert', () => {
  beforeEach(() => {
    getTeamMock.mockReset();
    saveTeamMock.mockReset();
    checkTeamMock.mockReset();
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it.each<[string, CheckTeamResult, string]>([
    ['clean ok', cleanResult(), 'ok'],
    ['compiler errors', errorResult(), 'error'],
  ])(
    'position edits enable save and revert without changing %s check state',
    async (_label, initialResult, expectedState) => {
      const view = await renderLoaded({
        withSnippets: true,
        initialCheck: initialResult,
      });
      const dotBefore = screen.queryByTestId('editor-check-error-dot') !== null;

      await fireEvent.click(screen.getByTestId('harness-edit-position'));

      expect(saveButton().disabled).toBe(false);
      expect(revertButton().disabled).toBe(false);
      expect(checkButton().dataset.checkState).toBe(expectedState);
      expect(checkButton().disabled).toBe(true);
      expect(screen.queryByTestId('editor-check-error-dot') !== null).toBe(
        dotBefore,
      );
      expect(await readOutput('harness-read-position', 'harness-position-value')).toBe(
        'A1',
      );
      view.unmount();
    },
  );

  it('code edits enable save and revert, brighten check, and clear the red dot', async () => {
    const view = await renderLoaded({
      withSnippets: true,
      initialCheck: errorResult(),
    });
    expect(checkButton().dataset.checkState).toBe('error');
    expect(checkButton().disabled).toBe(true);
    expect(screen.getByTestId('editor-check-error-dot')).toBeTruthy();

    await fireEvent.click(screen.getByTestId('harness-edit-code'));

    expect(checkButton().dataset.checkState).toBe('stale');
    expect(checkButton().disabled).toBe(false);
    expect(screen.queryByTestId('editor-check-error-dot')).toBeNull();
    expect(saveButton().disabled).toBe(false);
    expect(revertButton().disabled).toBe(false);
    view.unmount();
  });

  it('manual check runs on the in-memory draft without saving and prevents double submission', async () => {
    getTeamMock.mockResolvedValue(makeTeam());
    const pending = deferred<CheckTeamResult>();
    checkTeamMock
      .mockResolvedValueOnce(cleanResult())
      .mockReturnValueOnce(pending.promise);
    saveTeamMock.mockResolvedValue(undefined);
    const view = renderEditor({ withSnippets: true });
    await waitFor(() => {
      expect(checkButton().dataset.checkState).toBe('ok');
    });

    await fireEvent.click(screen.getByTestId('harness-edit-code'));
    await fireEvent.click(checkButton());

    expect(checkTeamMock).toHaveBeenCalledTimes(2);
    const request = checkTeamMock.mock.calls[1][0];
    expect(request.preamble).toContain('-- edit 1');
    expect(saveTeamMock).not.toHaveBeenCalled();
    expect(checkButton().disabled).toBe(true);
    expect(checkButton().dataset.checkState).toBe('checking');
    expect(saveButton().disabled).toBe(false);
    expect(revertButton().disabled).toBe(false);

    await fireEvent.click(checkButton());
    expect(checkTeamMock).toHaveBeenCalledTimes(2);

    pending.resolve(cleanResult());
    await waitFor(() => {
      expect(checkButton().dataset.checkState).toBe('ok');
    });
    expect(checkButton().disabled).toBe(true);
    expect(saveButton().disabled).toBe(false);
    expect(revertButton().disabled).toBe(false);
    expect(saveTeamMock).not.toHaveBeenCalled();
    view.unmount();
  });

  it('manual check with compiler errors shows the red dot', async () => {
    getTeamMock.mockResolvedValue(makeTeam());
    checkTeamMock
      .mockResolvedValueOnce(cleanResult())
      .mockResolvedValueOnce(errorResult());
    const view = renderEditor({ withSnippets: true });
    await waitFor(() => {
      expect(checkButton().dataset.checkState).toBe('ok');
    });

    await fireEvent.click(screen.getByTestId('harness-edit-code'));
    await fireEvent.click(checkButton());

    await waitFor(() => {
      expect(checkButton().dataset.checkState).toBe('error');
    });
    expect(screen.getByTestId('editor-check-error-dot')).toBeTruthy();
    expect(checkButton().disabled).toBe(true);
    view.unmount();
  });

  it.each<[string, 'resolve' | 'reject']>([
    ['a success response', 'resolve'],
    ['an error response', 'reject'],
  ])(
    'discards %s of an in-flight check when code changes mid-flight',
    async (_label, settle) => {
      getTeamMock.mockResolvedValue(makeTeam());
      const pending = deferred<CheckTeamResult>();
      checkTeamMock
        .mockResolvedValueOnce(cleanResult())
        .mockReturnValueOnce(pending.promise);
      const view = renderEditor({ withSnippets: true });
      await waitFor(() => {
        expect(checkButton().dataset.checkState).toBe('ok');
      });

      await fireEvent.click(screen.getByTestId('harness-edit-code'));
      await fireEvent.click(checkButton());
      expect(checkButton().dataset.checkState).toBe('checking');

      await fireEvent.click(screen.getByTestId('harness-edit-code'));
      expect(checkButton().dataset.checkState).toBe('stale');
      expect(checkButton().disabled).toBe(false);

      if (settle === 'resolve') {
        pending.resolve(errorResult());
      } else {
        pending.reject({ code: 'SIMULATION_ERROR', message: 'late failure' });
      }
      await tick();
      await Promise.resolve();

      expect(screen.queryByTestId('editor-error-dialog')).toBeNull();
      expect(checkButton().dataset.checkState).toBe('stale');
      expect(checkButton().disabled).toBe(false);
      expect(screen.queryByTestId('editor-check-error-dot')).toBeNull();
      expect(saveButton().disabled).toBe(false);
      expect(revertButton().disabled).toBe(false);
      view.unmount();
    },
  );

  it.each<
    [
      string,
      string,
      CheckTeamResult,
      string,
      boolean,
    ]
  >([
    [
      'position edit after compiler errors',
      'harness-edit-position',
      errorResult(),
      'error',
      true,
    ],
    [
      'code edit after a clean check',
      'harness-edit-code',
      cleanResult(),
      'stale',
      false,
    ],
  ])(
    'manual save persists the draft without rechecking and preserves %s state',
    async (_label, editTestId, initialResult, expectedState, hasDot) => {
      getTeamMock.mockResolvedValue(makeTeam());
      checkTeamMock.mockResolvedValue(initialResult);
      const pending = deferred<void>();
      saveTeamMock.mockReturnValue(pending.promise);
      const view = renderEditor({ withSnippets: true });
      const initialState = initialResult.errors.length > 0 ? 'error' : 'ok';
      await waitFor(() => {
        expect(checkButton().dataset.checkState).toBe(initialState);
      });

      await fireEvent.click(screen.getByTestId(editTestId));
      expect(saveButton().disabled).toBe(false);
      await fireEvent.click(saveButton());

      expect(saveTeamMock).toHaveBeenCalledTimes(1);
      expect(saveTeamMock.mock.calls[0][0]).toBe(teamSummary.team_id);
      expect(saveTeamMock.mock.calls[0][1]).toBeTruthy();
      expect(checkTeamMock).toHaveBeenCalledTimes(1);
      expect(checkButton().dataset.checkState).toBe(expectedState);
      expect(screen.queryByTestId('editor-check-error-dot') !== null).toBe(
        hasDot,
      );
      expect(saveButton().disabled).toBe(true);
      expect(revertButton().disabled).toBe(true);

      await fireEvent.click(saveButton());
      expect(saveTeamMock).toHaveBeenCalledTimes(1);

      pending.resolve();
      await waitFor(() => {
        expect(saveButton().disabled).toBe(true);
        expect(revertButton().disabled).toBe(true);
      });
      expect(checkButton().dataset.checkState).toBe(expectedState);
      expect(checkTeamMock).toHaveBeenCalledTimes(1);
      view.unmount();
    },
  );

  it('revert confirmation cancel keeps the draft and confirm restores positions without rechecking', async () => {
    const view = await renderLoaded({
      withSnippets: true,
      initialCheck: cleanResult(),
    });
    await fireEvent.click(screen.getByTestId('harness-edit-position'));
    expect(
      await readOutput('harness-read-position', 'harness-position-value'),
    ).toBe('A1');
    expect(await readOutput('harness-read-set-piece', 'harness-set-piece-value')).toBe(
      'S1',
    );
    expect(checkTeamMock).toHaveBeenCalledTimes(1);

    await fireEvent.click(revertButton());
    const dialog = screen.getByTestId('editor-revert-dialog');
    expect(dialog.textContent).toContain(messages.editor.revertConfirmTitle);
    expect(dialog.textContent).toContain(messages.editor.revertConfirmMessage);
    await fireEvent.click(screen.getByTestId('editor-revert-cancel-btn'));
    expect(screen.queryByTestId('editor-revert-dialog')).toBeNull();
    expect(saveButton().disabled).toBe(false);
    expect(revertButton().disabled).toBe(false);
    expect(
      await readOutput('harness-read-position', 'harness-position-value'),
    ).toBe('A1');

    await fireEvent.click(revertButton());
    await fireEvent.click(screen.getByTestId('editor-revert-confirm-btn'));
    expect(screen.queryByTestId('editor-revert-dialog')).toBeNull();
    expect(saveButton().disabled).toBe(true);
    expect(revertButton().disabled).toBe(true);
    expect(
      await readOutput('harness-read-position', 'harness-position-value'),
    ).toBe('K1');
    expect(await readOutput('harness-read-set-piece', 'harness-set-piece-value')).toBe(
      'on_ball',
    );
    expect(checkTeamMock).toHaveBeenCalledTimes(1);
    expect(checkButton().dataset.checkState).toBe('ok');
    expect(saveTeamMock).not.toHaveBeenCalled();
    view.unmount();
  });

  it('revert restores both positions and code and rechecks when code differed', async () => {
    getTeamMock.mockResolvedValue(makeTeam());
    const recheck = deferred<CheckTeamResult>();
    checkTeamMock
      .mockResolvedValueOnce(cleanResult())
      .mockReturnValueOnce(recheck.promise);
    const view = renderEditor({ withSnippets: true });
    await waitFor(() => {
      expect(checkButton().dataset.checkState).toBe('ok');
    });

    await fireEvent.click(screen.getByTestId('harness-edit-position'));
    await fireEvent.click(screen.getByTestId('harness-edit-code'));
    expect(
      (await readOutput('harness-read-code', 'harness-code-value'))?.trim(),
    ).toContain('-- edit 1');

    await fireEvent.click(revertButton());
    await fireEvent.click(screen.getByTestId('editor-revert-confirm-btn'));

    expect(checkTeamMock).toHaveBeenCalledTimes(2);
    expect(checkTeamMock.mock.calls[1][0]).toEqual(
      toCheckTeamRequest(makeTeam()),
    );
    await waitFor(() => {
      expect(checkButton().dataset.checkState).toBe('checking');
    });
    expect(
      await readOutput('harness-read-position', 'harness-position-value'),
    ).toBe('K1');
    expect(
      (await readOutput('harness-read-code', 'harness-code-value'))?.trim(),
    ).toBe('let attack_speed = 2');

    recheck.resolve(errorResult());
    await waitFor(() => {
      expect(checkButton().dataset.checkState).toBe('error');
    });
    expect(screen.getByTestId('editor-check-error-dot')).toBeTruthy();
    expect(saveButton().disabled).toBe(true);
    expect(revertButton().disabled).toBe(true);
    view.unmount();
  });

  it('cancels revert confirmation via Escape and backdrop', async () => {
    const view = await renderLoaded({ withSnippets: true });
    await fireEvent.click(screen.getByTestId('harness-edit-position'));

    for (const cancel of [
      () => fireEvent.keyDown(window, { key: 'Escape' }),
      () => fireEvent.click(screen.getByTestId('editor-revert-backdrop')),
    ]) {
      await fireEvent.click(revertButton());
      expect(screen.getByTestId('editor-revert-dialog')).toBeTruthy();
      await cancel();
      expect(screen.queryByTestId('editor-revert-dialog')).toBeNull();
      expect(saveButton().disabled).toBe(false);
      expect(revertButton().disabled).toBe(false);
    }
    view.unmount();
  });
});

describe('EditorScreen splitters and inspector rail', () => {
  beforeEach(() => {
    getTeamMock.mockReset();
    saveTeamMock.mockReset();
    checkTeamMock.mockReset();
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('drags the left splitter smoothly and clamps within bounds until pointer up', async () => {
    const view = await renderLoaded();
    expect(paneWidth('editor-left-pane')).toBe(340);

    const splitter = screen.getByTestId('editor-left-splitter');
    await fireEvent.pointerDown(splitter, { clientX: 400 });
    await fireEvent.pointerMove(window, { clientX: 450 });
    expect(paneWidth('editor-left-pane')).toBe(390);

    await fireEvent.pointerMove(window, { clientX: 5000 });
    const maxLeft = 1024 - 10 - 280 - 260;
    expect(paneWidth('editor-left-pane')).toBe(maxLeft);

    await fireEvent.pointerMove(window, { clientX: -5000 });
    expect(paneWidth('editor-left-pane')).toBe(260);

    await fireEvent.pointerUp(window);
    await fireEvent.pointerMove(window, { clientX: 700 });
    expect(paneWidth('editor-left-pane')).toBe(260);
    view.unmount();
  });

  it('drags the right splitter within bounds and stops on pointer cancel', async () => {
    const view = await renderLoaded();
    expect(paneWidth('editor-right-pane')).toBe(280);
    const actions = screen.getByTestId('editor-toolbar-actions') as HTMLElement;
    expect(actions.style.right).toBe('285px');

    const splitter = screen.getByTestId('editor-right-splitter');
    await fireEvent.pointerDown(splitter, { clientX: 800 });
    await fireEvent.pointerMove(window, { clientX: 750 });
    expect(paneWidth('editor-right-pane')).toBe(330);
    expect(actions.style.right).toBe('335px');

    await fireEvent.pointerMove(window, { clientX: -5000 });
    const maxRight = 1024 - 340 - 10 - 260;
    expect(paneWidth('editor-right-pane')).toBe(maxRight);
    expect(actions.style.right).toBe(`${maxRight + 5}px`);

    await fireEvent.pointerMove(window, { clientX: 5000 });
    expect(paneWidth('editor-right-pane')).toBe(220);
    expect(actions.style.right).toBe('225px');

    await fireEvent.pointerCancel(window);
    await fireEvent.pointerMove(window, { clientX: 0 });
    expect(paneWidth('editor-right-pane')).toBe(220);
    expect(actions.style.right).toBe('225px');
    view.unmount();
  });

  it('collapses the right inspector to a vertical rail and restores its previous width', async () => {
    const view = await renderLoaded({ withSnippets: true });
    const rightSplitter = screen.getByTestId('editor-right-splitter');
    await fireEvent.pointerDown(rightSplitter, { clientX: 800 });
    await fireEvent.pointerMove(window, { clientX: 750 });
    await fireEvent.pointerUp(window);
    expect(paneWidth('editor-right-pane')).toBe(330);
    expect(screen.getByTestId('harness-right-slot')).toBeTruthy();
    const actions = screen.getByTestId('editor-toolbar-actions') as HTMLElement;
    expect(actions.style.right).toBe('335px');
    expect(
      within(screen.getByTestId('editor-right-pane')).queryByRole('heading'),
    ).toBeNull();

    const collapse = screen.getByTestId('editor-collapse-inspector-btn');
    expect(collapse.getAttribute('aria-label')).toBe(
      messages.editor.collapseInspector,
    );
    expect(collapse.textContent?.trim()).toBe('»');
    expect(collapse.parentElement?.children).toHaveLength(1);
    expect(collapse.parentElement?.textContent?.trim()).toBe('»');
    await fireEvent.click(collapse);

    expect(screen.queryByTestId('editor-right-splitter')).toBeNull();
    expect(screen.queryByTestId('editor-collapse-inspector-btn')).toBeNull();
    expect(screen.queryByTestId('harness-right-slot')).toBeNull();
    expect(paneWidth('editor-right-pane')).toBe(34);
    expect(actions.style.right).toBe('335px');
    expect(
      within(screen.getByTestId('editor-right-pane')).queryByRole('heading'),
    ).toBeNull();
    const expand = screen.getByTestId('editor-expand-inspector-btn');
    expect(expand.getAttribute('aria-label')).toBe(
      messages.editor.expandInspector,
    );
    expect(expand.textContent?.trim()).toBe('«');

    await fireEvent.click(expand);
    expect(screen.getByTestId('editor-right-splitter')).toBeTruthy();
    expect(screen.getByTestId('editor-collapse-inspector-btn')).toBeTruthy();
    expect(screen.getByTestId('harness-right-slot')).toBeTruthy();
    expect(paneWidth('editor-right-pane')).toBe(330);
    expect(actions.style.right).toBe('335px');
    view.unmount();
  });
});

describe('EditorScreen error modals', () => {
  const failures: Array<[string, unknown]> = [
    ['INVALID_INPUT', { code: 'INVALID_INPUT', message: 'detail' }],
    ['STORAGE_ERROR', { code: 'STORAGE_ERROR', message: 'detail' }],
    ['SIMULATION_ERROR', { code: 'SIMULATION_ERROR', message: 'detail' }],
    ['NOT_IMPLEMENTED', { code: 'NOT_IMPLEMENTED', message: 'detail' }],
    ['unknown code', { code: 'BRAND_NEW_CODE', message: 'detail' }],
    ['unstructured error', new Error('transport failed')],
  ];

  beforeEach(() => {
    getTeamMock.mockReset();
    saveTeamMock.mockReset();
    checkTeamMock.mockReset();
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it.each(failures)(
    'shows a localized getTeam error modal for %s and exits on close',
    async (_label, failure) => {
      getTeamMock.mockRejectedValueOnce(failure);
      const { onexit, unmount } = renderEditor();

      await waitFor(() => {
        expect(screen.getByTestId('editor-error-dialog')).toBeTruthy();
      });
      expect(screen.getByTestId('editor-error-message').textContent?.trim()).toBe(
        formatApiError(failure, messages.editor.loadErrors),
      );
      expect(screen.getByTestId('editor-error-dialog').getAttribute('aria-label')).toBe(
        messages.editor.errorTitle,
      );

      await fireEvent.click(screen.getByTestId('editor-error-close-btn'));
      expect(screen.queryByTestId('editor-error-dialog')).toBeNull();
      expect(onexit).toHaveBeenCalledTimes(1);
      unmount();
    },
  );

  it.each(failures)(
    'shows a localized getSkillBudgetRules error modal for %s and exits on close',
    async (_label, failure) => {
      getTeamMock.mockResolvedValue(makeTeam());
      getSkillBudgetRulesMock.mockRejectedValueOnce(failure);
      const { onexit, unmount } = renderEditor();

      await waitFor(() => {
        expect(screen.getByTestId('editor-error-dialog')).toBeTruthy();
      });
      expect(screen.getByTestId('editor-error-message').textContent?.trim()).toBe(
        formatApiError(failure, messages.editor.loadErrors),
      );
      expect(checkTeamMock).not.toHaveBeenCalled();

      await fireEvent.click(screen.getByTestId('editor-error-close-btn'));
      expect(screen.queryByTestId('editor-error-dialog')).toBeNull();
      expect(onexit).toHaveBeenCalledTimes(1);
      unmount();
    },
  );

  it.each<[string, 'button' | 'backdrop' | 'Escape']>([
    ['button', 'button'],
    ['backdrop', 'backdrop'],
    ['Escape', 'Escape'],
  ])(
    'closing a getTeam error via %s exits to Home',
    async (_label, dismissal) => {
      getTeamMock.mockRejectedValueOnce({
        code: 'STORAGE_ERROR',
        message: 'disk full',
      });
      const { onexit, unmount } = renderEditor();
      await waitFor(() => {
        expect(screen.getByTestId('editor-error-dialog')).toBeTruthy();
      });
      await fireEvent.click(screen.getByTestId('editor-error-dialog'));
      expect(screen.getByTestId('editor-error-dialog')).toBeTruthy();

      if (dismissal === 'button') {
        await fireEvent.click(screen.getByTestId('editor-error-close-btn'));
      } else if (dismissal === 'backdrop') {
        await fireEvent.click(screen.getByTestId('editor-error-backdrop'));
      } else {
        await fireEvent.keyDown(window, { key: 'Escape' });
      }

      expect(screen.queryByTestId('editor-error-dialog')).toBeNull();
      expect(onexit).toHaveBeenCalledTimes(1);
      unmount();
    },
  );

  it.each(failures)(
    'shows a localized checkTeam error modal for %s and allows retry',
    async (_label, failure) => {
      getTeamMock.mockResolvedValue(makeTeam());
      checkTeamMock
        .mockRejectedValueOnce(failure)
        .mockResolvedValueOnce(cleanResult());
      const { onexit, unmount } = renderEditor();

      await waitFor(() => {
        expect(screen.getByTestId('editor-error-dialog')).toBeTruthy();
      });
      expect(screen.getByTestId('editor-error-message').textContent?.trim()).toBe(
        formatApiError(failure, messages.editor.checkErrors),
      );

      await fireEvent.click(screen.getByTestId('editor-error-close-btn'));
      expect(screen.queryByTestId('editor-error-dialog')).toBeNull();
      expect(onexit).not.toHaveBeenCalled();
      expect(screen.getByTestId('editor-screen')).toBeTruthy();
      expect(checkButton().dataset.checkState).toBe('stale');
      expect(checkButton().disabled).toBe(false);

      await fireEvent.click(checkButton());
      expect(checkTeamMock).toHaveBeenCalledTimes(2);
      await waitFor(() => {
        expect(checkButton().dataset.checkState).toBe('ok');
      });
      expect(screen.queryByTestId('editor-check-error-dot')).toBeNull();
      unmount();
    },
  );

  it.each(failures)(
    'shows a localized saveTeam error modal for %s and preserves the draft',
    async (_label, failure) => {
      getTeamMock.mockResolvedValue(makeTeam());
      checkTeamMock.mockResolvedValue(cleanResult());
      saveTeamMock.mockRejectedValueOnce(failure);
      const { onexit, unmount } = renderEditor({ withSnippets: true });
      await waitFor(() => {
        expect(checkButton().dataset.checkState).toBe('ok');
      });

      await fireEvent.click(screen.getByTestId('harness-edit-code'));
      await fireEvent.click(saveButton());

      await waitFor(() => {
        expect(screen.getByTestId('editor-error-dialog')).toBeTruthy();
      });
      expect(screen.getByTestId('editor-error-message').textContent?.trim()).toBe(
        formatApiError(failure, messages.editor.saveErrors),
      );

      await fireEvent.click(screen.getByTestId('editor-error-close-btn'));
      expect(screen.queryByTestId('editor-error-dialog')).toBeNull();
      expect(onexit).not.toHaveBeenCalled();
      expect(screen.getByTestId('editor-screen')).toBeTruthy();
      expect(saveButton().disabled).toBe(false);
      expect(revertButton().disabled).toBe(false);
      expect(checkButton().dataset.checkState).toBe('stale');
      expect(
        (await readOutput('harness-read-code', 'harness-code-value'))?.trim(),
      ).toContain('-- edit 1');
      unmount();
    },
  );

  it('dismisses the error modal via button, backdrop, and Escape without exiting on Escape', async () => {
    const dismissals: Array<() => Promise<unknown>> = [
      () => fireEvent.click(screen.getByTestId('editor-error-close-btn')),
      () => fireEvent.click(screen.getByTestId('editor-error-backdrop')),
      () => fireEvent.keyDown(window, { key: 'Escape' }),
    ];

    for (const dismiss of dismissals) {
      getTeamMock.mockReset();
      checkTeamMock.mockReset();
      getTeamMock.mockResolvedValue(makeTeam());
      checkTeamMock.mockRejectedValueOnce({
        code: 'SIMULATION_ERROR',
        message: 'failed',
      });
      const view = renderEditor();
      await waitFor(() => {
        expect(screen.getByTestId('editor-error-dialog')).toBeTruthy();
      });

      await fireEvent.click(screen.getByTestId('editor-error-dialog'));
      expect(screen.getByTestId('editor-error-dialog')).toBeTruthy();

      await dismiss();
      expect(screen.queryByTestId('editor-error-dialog')).toBeNull();
      expect(screen.getByTestId('editor-screen')).toBeTruthy();
      expect(view.onexit).not.toHaveBeenCalled();

      await fireEvent.keyDown(window, { key: 'Escape' });
      expect(screen.getByTestId('editor-screen')).toBeTruthy();
      expect(view.onexit).not.toHaveBeenCalled();
      view.unmount();
    }
  });
});

describe('EditorScreen back navigation and stale responses', () => {
  beforeEach(() => {
    getTeamMock.mockReset();
    saveTeamMock.mockReset();
    checkTeamMock.mockReset();
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('exits immediately while loading and discards late getTeam responses', async () => {
    for (const settle of ['resolve', 'reject'] as const) {
      getTeamMock.mockReset();
      checkTeamMock.mockReset();
      const pending = deferred<TeamDetails>();
      getTeamMock.mockReturnValueOnce(pending.promise);
      const { onexit, unmount } = renderEditor();

      await fireEvent.click(backButton());
      expect(onexit).toHaveBeenCalledTimes(1);
      expect(screen.queryByTestId('editor-exit-dialog')).toBeNull();

      if (settle === 'resolve') {
        pending.resolve(makeTeam());
      } else {
        pending.reject({ code: 'STORAGE_ERROR', message: 'late failure' });
      }
      await tick();
      await Promise.resolve();

      expect(onexit).toHaveBeenCalledTimes(1);
      expect(checkTeamMock).not.toHaveBeenCalled();
      expect(screen.queryByTestId('editor-error-dialog')).toBeNull();
      unmount();
    }
  });

  it('exits immediately when clean and discards late check responses', async () => {
    for (const settle of ['resolve', 'reject'] as const) {
      getTeamMock.mockReset();
      checkTeamMock.mockReset();
      getTeamMock.mockResolvedValue(makeTeam());
      const pending = deferred<CheckTeamResult>();
      checkTeamMock.mockReturnValueOnce(pending.promise);
      const { onexit, unmount } = renderEditor();
      await waitFor(() => {
        expect(checkTeamMock).toHaveBeenCalledTimes(1);
        expect(checkButton().dataset.checkState).toBe('checking');
      });

      await fireEvent.click(backButton());
      expect(onexit).toHaveBeenCalledTimes(1);
      expect(screen.queryByTestId('editor-exit-dialog')).toBeNull();

      if (settle === 'resolve') {
        pending.resolve(errorResult());
      } else {
        pending.reject({ code: 'SIMULATION_ERROR', message: 'late failure' });
      }
      await tick();
      await Promise.resolve();

      expect(onexit).toHaveBeenCalledTimes(1);
      expect(screen.queryByTestId('editor-error-dialog')).toBeNull();
      expect(screen.queryByTestId('editor-check-error-dot')).toBeNull();
      unmount();
    }
  });

  it('prompts when dirty, supports cancel mechanisms, and confirms exit without saving', async () => {
    const view = await renderLoaded({ withSnippets: true });
    await fireEvent.click(screen.getByTestId('harness-edit-code'));

    await fireEvent.click(backButton());
    const dialog = screen.getByTestId('editor-exit-dialog');
    expect(dialog.textContent).toContain(messages.editor.exitConfirmTitle);
    expect(dialog.textContent).toContain(messages.editor.exitConfirmMessage);

    await fireEvent.click(screen.getByTestId('editor-exit-cancel-btn'));
    expect(screen.queryByTestId('editor-exit-dialog')).toBeNull();
    expect(screen.getByTestId('editor-screen')).toBeTruthy();
    expect(view.onexit).not.toHaveBeenCalled();
    expect(
      (await readOutput('harness-read-code', 'harness-code-value'))?.trim(),
    ).toContain('-- edit 1');

    for (const cancel of [
      () => fireEvent.keyDown(window, { key: 'Escape' }),
      () => fireEvent.click(screen.getByTestId('editor-exit-backdrop')),
    ]) {
      await fireEvent.click(backButton());
      expect(screen.getByTestId('editor-exit-dialog')).toBeTruthy();
      await cancel();
      expect(screen.queryByTestId('editor-exit-dialog')).toBeNull();
      expect(screen.getByTestId('editor-screen')).toBeTruthy();
      expect(view.onexit).not.toHaveBeenCalled();
    }

    await fireEvent.click(backButton());
    await fireEvent.click(screen.getByTestId('editor-exit-confirm-btn'));
    expect(screen.queryByTestId('editor-exit-dialog')).toBeNull();
    expect(view.onexit).toHaveBeenCalledTimes(1);
    expect(saveTeamMock).not.toHaveBeenCalled();
    view.unmount();
  });

  it('discards a late save response after confirming exit while saving', async () => {
    getTeamMock.mockResolvedValue(makeTeam());
    checkTeamMock.mockResolvedValue(cleanResult());
    const savePending = deferred<void>();
    saveTeamMock.mockReturnValueOnce(savePending.promise);
    const view = renderEditor({ withSnippets: true });
    await waitFor(() => {
      expect(checkButton().dataset.checkState).toBe('ok');
    });

    await fireEvent.click(screen.getByTestId('harness-edit-code'));
    await fireEvent.click(saveButton());
    expect(saveTeamMock).toHaveBeenCalledTimes(1);
    await fireEvent.click(backButton());
    await fireEvent.click(screen.getByTestId('editor-exit-confirm-btn'));
    expect(view.onexit).toHaveBeenCalledTimes(1);

    savePending.resolve();
    await tick();
    await Promise.resolve();

    expect(view.onexit).toHaveBeenCalledTimes(1);
    expect(screen.queryByTestId('editor-error-dialog')).toBeNull();
    expect(saveButton().disabled).toBe(true);
    expect(revertButton().disabled).toBe(true);
    view.unmount();
  });
});


describe('EditorScreen tactical pitch integration', () => {
  beforeEach(() => {
    getTeamMock.mockReset();
    saveTeamMock.mockReset();
    checkTeamMock.mockReset();
    installPitchLayout();
  });

  afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
  });

  it('renders TacticalPitchPane in the left pane by default with selected player 1', async () => {
    const view = await renderLoaded();

    const leftPane = screen.getByTestId('editor-left-pane');
    const pitchPane = within(leftPane).getByTestId('tactical-pitch-pane');
    expect(pitchPane).toBeTruthy();
    expect(leftPane.children).toHaveLength(1);
    expect(
      within(leftPane).getByTestId('tactical-pitch-canvas').getAttribute(
        'data-selected-player',
      ),
    ).toBe('1');
    const centerPane = screen.getByTestId('editor-center-pane');
    expect(centerPane.children).toHaveLength(1);
    expect(within(centerPane).getByTestId('code-editor-pane')).toBeTruthy();
    const rightBody = screen.getByTestId('editor-right-body');
    expect(rightBody.children).toHaveLength(1);
    expect(
      within(rightBody).getByTestId('inspector-skills-title').textContent?.trim(),
    ).toBe(messages.editor.skills.sectionTitle(1));
    view.unmount();
  });

  it.each<[string, CheckTeamResult, string]>([
    ['clean ok', cleanResult(), 'ok'],
    ['compiler errors', errorResult(), 'error'],
  ])(
    'real pitch edits enable save and revert without changing %s check state',
    async (_label, initialResult, expectedState) => {
      const view = await renderLoaded({ initialCheck: initialResult });
      const dotBefore = screen.queryByTestId('editor-check-error-dot') !== null;
      const canvas = screen.getByTestId('tactical-pitch-canvas');

      await dragPitchMarker(canvas, { c: 2, r: 20 }, { c: 7, r: 20 });

      expect(saveButton().disabled).toBe(false);
      expect(revertButton().disabled).toBe(false);
      expect(checkButton().dataset.checkState).toBe(expectedState);
      expect(checkButton().disabled).toBe(true);
      expect(screen.queryByTestId('editor-check-error-dot') !== null).toBe(
        dotBefore,
      );
      expect(canvas.getAttribute('data-selected-player')).toBe('9');
      expect(checkTeamMock).toHaveBeenCalledTimes(1);
      view.unmount();
    },
  );

  it('reverts tactical positions and on_ball assignments without calling checkTeam', async () => {
    const view = await renderLoaded({
      initialCheck: cleanResult(),
      centerPane: createTeamProbe(),
    });
    const canvas = screen.getByTestId('tactical-pitch-canvas');

    await dragPitchMarker(canvas, { c: 2, r: 20 }, { c: 7, r: 20 });
    await fireEvent.click(screen.getByTestId('pitch-mode-kick_off_own'));
    await fireEvent.click(screen.getByTestId('pitch-assign-taker-btn'));
    expect(
      await readProbeValue('probe-p9-basic'),
    ).toBe('G20');
    expect(await readProbeValue('probe-p9-kickoff')).toBe('on_ball');
    expect(await readProbeValue('probe-p1-kickoff')).toBe('D5');
    expect(await readProbeValue('probe-selected')).toBe('9');
    expect(checkTeamMock).toHaveBeenCalledTimes(1);

    await fireEvent.click(revertButton());
    await fireEvent.click(screen.getByTestId('editor-revert-confirm-btn'));

    expect(checkTeamMock).toHaveBeenCalledTimes(1);
    expect(saveButton().disabled).toBe(true);
    expect(revertButton().disabled).toBe(true);
    expect(checkButton().dataset.checkState).toBe('ok');
    expect(await readProbeValue('probe-p9-basic')).toBe('B20');
    expect(await readProbeValue('probe-p1-kickoff')).toBe('on_ball');
    expect(await readProbeValue('probe-p9-kickoff')).toBe('D5');
    expect(canvas.getAttribute('data-taker-player')).toBe('1');
    view.unmount();
  });

  it('saves updated tactical positions and on_ball assignments via saveTeam', async () => {
    const pending = deferred<void>();
    saveTeamMock.mockReturnValueOnce(pending.promise);
    const view = await renderLoaded({
      initialCheck: cleanResult(),
      centerPane: createTeamProbe(),
    });
    const canvas = screen.getByTestId('tactical-pitch-canvas');

    await dragPitchMarker(canvas, { c: 2, r: 20 }, { c: 7, r: 20 });
    await fireEvent.click(screen.getByTestId('pitch-mode-kick_off_own'));
    await fireEvent.click(screen.getByTestId('pitch-assign-taker-btn'));
    await fireEvent.click(saveButton());

    expect(saveTeamMock).toHaveBeenCalledTimes(1);
    expect(saveTeamMock.mock.calls[0][0]).toBe(teamSummary.team_id);
    const savedTeam = saveTeamMock.mock.calls[0][1];
    expect(
      savedTeam.players.find((player) => player.number === 9)!.play_positions
        .basic,
    ).toBe('G20');
    expect(
      savedTeam.players.find((player) => player.number === 9)!
        .set_piece_positions['kick off own'],
    ).toBe('on_ball');
    expect(
      savedTeam.players.find((player) => player.number === 1)!
        .set_piece_positions['kick off own'],
    ).toBe('D5');
    expect(checkTeamMock).toHaveBeenCalledTimes(1);
    expect(saveButton().disabled).toBe(true);
    expect(revertButton().disabled).toBe(true);

    pending.resolve();
    await waitFor(() => {
      expect(saveButton().disabled).toBe(true);
      expect(revertButton().disabled).toBe(true);
    });
    view.unmount();
  });
});

describe('EditorScreen code editor integration', () => {
  beforeEach(() => {
    getTeamMock.mockReset();
    saveTeamMock.mockReset();
    checkTeamMock.mockReset();
  });

  afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
  });

  function diagnosticLabels(): DiagnosticLabels {
    return {
      preamble: messages.editor.code.diagnostic.preamble,
      line: messages.editor.code.diagnostic.line,
      player: messages.editor.code.diagnostic.player,
      handlers: messages.editor.code.handlers,
    };
  }

  it('renders CodeEditorPane in the center pane and SkillsInspectorPane in the right pane by default', async () => {
    const view = await renderLoaded();
    const centerPane = screen.getByTestId('editor-center-pane');
    const rightBody = screen.getByTestId('editor-right-body');

    expect(centerPane.children).toHaveLength(1);
    expect(within(centerPane).getByTestId('code-editor-pane')).toBeTruthy();
    expect(rightBody.children).toHaveLength(1);
    expect(within(rightBody).getByTestId('inspector-accordion')).toBeTruthy();
    expect(
      within(rightBody).getByTestId('inspector-skills-title').textContent?.trim(),
    ).toBe(messages.editor.skills.sectionTitle(1));
    view.unmount();
  });

  it('switches between play, set-piece, and preamble tabs while updating the player pill and set-piece sources', async () => {
    installPitchLayout();
    const team = makeTeam();
    team.players[1].handlers.i_have_set_piece = 'decision: shoot_to_goal';
    const view = await renderLoaded({ team });
    const canvas = screen.getByTestId('tactical-pitch-canvas');

    expect(
      screen.getByTestId('code-tab-play').getAttribute('aria-selected'),
    ).toBe('true');
    expect(screen.getByTestId('code-player-pill').textContent).toBe('#01');
    expect(screen.getByTestId('handler-textarea-i_have_ball')).toBeTruthy();

    await fireEvent.click(screen.getByTestId('code-tab-setpiece'));
    expect(
      screen.getByTestId('code-tab-setpiece').getAttribute('aria-selected'),
    ).toBe('true');
    expect(
      (screen.getByTestId('handler-textarea-i_have_set_piece') as HTMLTextAreaElement)
        .value,
    ).toBe('decision: pass_to teammate 9');
    expect(screen.getByTestId('code-player-pill').textContent).toBe('#01');

    await pitchPointer(canvas, 'pointerDown', { c: 2, r: 20 });
    await pitchPointer(canvas, 'pointerUp', { c: 2, r: 20 });
    expect(canvas.getAttribute('data-selected-player')).toBe('9');
    expect(screen.getByTestId('code-player-pill').textContent).toBe('#09');
    expect(
      (screen.getByTestId('handler-textarea-i_have_set_piece') as HTMLTextAreaElement)
        .value,
    ).toBe('decision: shoot_to_goal');

    await fireEvent.click(screen.getByTestId('code-tab-preamble'));
    expect(screen.queryByTestId('code-player-pill')).toBeNull();
    expect(screen.getByTestId('preamble-textarea')).toBeTruthy();

    await fireEvent.click(screen.getByTestId('code-tab-play'));
    expect(screen.getByTestId('code-player-pill').textContent).toBe('#09');
    expect(screen.getByTestId('handler-textarea-i_have_ball')).toBeTruthy();
    view.unmount();
  });

  it.each<[string, 'handler' | 'preamble']>([
    ['handler', 'handler'],
    ['preamble', 'preamble'],
  ])(
    'editing %s code enables actions and clears the red error dot',
    async (_label, target) => {
      const view = await renderLoaded({ initialCheck: errorResult() });
      expect(checkButton().dataset.checkState).toBe('error');
      expect(screen.getByTestId('editor-check-error-dot')).toBeTruthy();

      if (target === 'handler') {
        await fireEvent.input(
          screen.getByTestId('handler-textarea-i_have_ball'),
          { target: { value: 'decision: stop' } },
        );
      } else {
        await fireEvent.click(screen.getByTestId('code-tab-preamble'));
        await fireEvent.input(screen.getByTestId('preamble-textarea'), {
          target: { value: 'let attack_speed = 3' },
        });
      }

      expect(checkButton().dataset.checkState).toBe('stale');
      expect(checkButton().disabled).toBe(false);
      expect(screen.queryByTestId('editor-check-error-dot')).toBeNull();
      expect(saveButton().disabled).toBe(false);
      expect(revertButton().disabled).toBe(false);
      view.unmount();
    },
  );

  it('manual check updates the errors panel and handler and pitch error badges', async () => {
    const handlerError: CheckTeamResult = {
      errors: [
        {
          location: { scope: 'handler', player: 1, handler: 'i_have_ball' },
          severity: 'error',
          line: 1,
          col: 1,
          message: 'handler error',
        },
      ],
      warnings: [],
    };
    getTeamMock.mockResolvedValue(makeTeam());
    checkTeamMock
      .mockResolvedValueOnce(cleanResult())
      .mockResolvedValueOnce(handlerError);
    const view = renderEditor();
    await waitFor(() => {
      expect(checkButton().dataset.checkState).toBe('ok');
    });
    expect(screen.getByTestId('code-errors-panel').dataset.errorsOpen).toBe(
      'false',
    );
    expect(screen.getByTestId('code-errors-status').textContent).toBe('✓');

    await fireEvent.input(
      screen.getByTestId('handler-textarea-i_have_ball'),
      { target: { value: 'decision: stop' } },
    );
    await fireEvent.click(checkButton());
    await waitFor(() => {
      expect(checkButton().dataset.checkState).toBe('error');
    });

    expect(screen.getByTestId('code-errors-panel').dataset.errorsOpen).toBe(
      'true',
    );
    expect(screen.getByTestId('code-errors-status').textContent).toBe('!');
    const items = screen.getAllByTestId('code-error-item');
    expect(items).toHaveLength(1);
    expect(items[0].textContent).toBe(
      formatDiagnosticText(handlerError.errors[0], diagnosticLabels()),
    );
    expect(screen.getByTestId('handler-error-badge-i_have_ball')).toBeTruthy();

    await fireEvent.click(screen.getByTestId('pitch-mode-kick_off_own'));
    expect(screen.getByTestId('pitch-taker-error-dot')).toBeTruthy();
    view.unmount();
  });

  it('saving edited handler and preamble code persists it without re-checking', async () => {
    getTeamMock.mockResolvedValue(makeTeam());
    checkTeamMock.mockResolvedValue(cleanResult());
    saveTeamMock.mockResolvedValue(undefined);
    const view = renderEditor();
    await waitFor(() => {
      expect(checkButton().dataset.checkState).toBe('ok');
    });

    await fireEvent.input(
      screen.getByTestId('handler-textarea-i_have_ball'),
      { target: { value: 'decision: pass_to teammate 7' } },
    );
    await fireEvent.click(screen.getByTestId('code-tab-preamble'));
    await fireEvent.input(screen.getByTestId('preamble-textarea'), {
      target: { value: 'let attack_speed = 9' },
    });
    await fireEvent.click(saveButton());
    await waitFor(() => {
      expect(saveTeamMock).toHaveBeenCalledTimes(1);
    });

    const savedTeam = saveTeamMock.mock.calls[0][1];
    expect(savedTeam.preamble).toBe('let attack_speed = 9');
    expect(savedTeam.players[0].handlers.i_have_ball).toBe(
      'decision: pass_to teammate 7',
    );
    expect(checkTeamMock).toHaveBeenCalledTimes(1);
    expect(saveButton().disabled).toBe(true);
    expect(revertButton().disabled).toBe(true);
    view.unmount();
  });

  it('confirming revert restores saved handler and preamble code and re-runs checkTeam', async () => {
    getTeamMock.mockResolvedValue(makeTeam());
    checkTeamMock.mockResolvedValue(cleanResult());
    const view = renderEditor();
    await waitFor(() => {
      expect(checkButton().dataset.checkState).toBe('ok');
    });

    await fireEvent.input(
      screen.getByTestId('handler-textarea-i_have_ball'),
      { target: { value: 'decision: stop' } },
    );
    await fireEvent.click(screen.getByTestId('code-tab-preamble'));
    await fireEvent.input(screen.getByTestId('preamble-textarea'), {
      target: { value: 'let attack_speed = 9' },
    });
    expect((screen.getByTestId('preamble-textarea') as HTMLTextAreaElement).value).toBe(
      'let attack_speed = 9',
    );

    await fireEvent.click(revertButton());
    await fireEvent.click(screen.getByTestId('editor-revert-confirm-btn'));
    await waitFor(() => {
      expect(checkTeamMock).toHaveBeenCalledTimes(2);
    });
    expect(checkTeamMock.mock.calls[1][0]).toEqual(
      toCheckTeamRequest(makeTeam()),
    );
    expect((screen.getByTestId('preamble-textarea') as HTMLTextAreaElement).value).toBe(
      'let attack_speed = 2',
    );
    await fireEvent.click(screen.getByTestId('code-tab-play'));
    expect(
      (screen.getByTestId('handler-textarea-i_have_ball') as HTMLTextAreaElement)
        .value,
    ).toBe('decision: shoot_to_goal');
    await fireEvent.click(screen.getByTestId('code-tab-setpiece'));
    expect(
      (screen.getByTestId('handler-textarea-i_have_set_piece') as HTMLTextAreaElement)
        .value,
    ).toBe('decision: pass_to teammate 9');
    await waitFor(() => {
      expect(checkButton().dataset.checkState).toBe('ok');
    });
    expect(screen.getByTestId('code-errors-status').textContent).toBe('✓');
    expect(saveButton().disabled).toBe(true);
    expect(revertButton().disabled).toBe(true);
    view.unmount();
  });
});

describe('EditorScreen tactical pitch error wiring', () => {
  beforeEach(() => {
    getTeamMock.mockReset();
    saveTeamMock.mockReset();
    checkTeamMock.mockReset();
    installPitchLayout();
  });

  afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
  });

  const handlerErrorResult: CheckTeamResult = {
    errors: [
      {
        location: {
          scope: 'handler',
          player: 1,
          handler: 'i_have_ball',
        },
        severity: 'error',
        line: 1,
        col: 1,
        message: 'handler error',
      },
    ],
    warnings: [],
  };

  it.each<[string, CheckTeamResult, boolean]>([
    ['handler error for the taker', handlerErrorResult, true],
    ['preamble-only error', errorResult(), false],
  ])(
    'wires %s into the taker error badge',
    async (_label, initialResult, expectTakerError) => {
      const view = await renderLoaded({ initialCheck: initialResult });

      await fireEvent.click(screen.getByTestId('pitch-mode-kick_off_own'));

      expect(checkButton().dataset.checkState).toBe('error');
      expect(screen.queryByTestId('pitch-taker-error-dot') !== null).toBe(
        expectTakerError,
      );
      view.unmount();
    },
  );
});

describe('EditorScreen skills inspector integration', () => {
  beforeEach(() => {
    getTeamMock.mockReset();
    saveTeamMock.mockReset();
    checkTeamMock.mockReset();
    installPitchLayout();
  });

  afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
  });

  function expectInspectorFor(playerNumber: number) {
    const expected = makeTeam().players.find(
      (player) => player.number === playerNumber,
    )!;
    expect(
      screen.getByTestId('inspector-skills-title').textContent?.trim(),
    ).toBe(messages.editor.skills.sectionTitle(playerNumber));
    for (const skillId of SKILL_IDS) {
      expect(
        screen.getByTestId(`inspector-skill-val-${skillId}`).textContent?.trim(),
      ).toBe(String(expected.static_attributes[skillId]));
    }
  }

  it('mounts SkillsInspectorPane in editor-right-body by default for player #01', async () => {
    const view = await renderLoaded();

    const rightBody = screen.getByTestId('editor-right-body');
    expect(rightBody.children).toHaveLength(1);
    expect(within(rightBody).getByTestId('inspector-accordion')).toBeTruthy();
    expect(screen.getAllByTestId(/^inspector-skill-row-/)).toHaveLength(5);
    expectInspectorFor(1);
    view.unmount();
  });

  it('updates the skills inspector when selecting a pitch player or the on_ball taker', async () => {
    const view = await renderLoaded();
    const canvas = screen.getByTestId('tactical-pitch-canvas');

    expectInspectorFor(1);
    await pitchPointer(canvas, 'pointerDown', { c: 2, r: 20 });
    await pitchPointer(canvas, 'pointerUp', { c: 2, r: 20 });
    expect(canvas.getAttribute('data-selected-player')).toBe('9');
    expectInspectorFor(9);

    await fireEvent.click(screen.getByTestId('pitch-mode-kick_off_own'));
    await fireEvent.click(screen.getByTestId('pitch-taker-badge'));
    expect(canvas.getAttribute('data-selected-player')).toBe('1');
    expectInspectorFor(1);
    view.unmount();
  });

  it('keeps the selected player visible in the skills inspector across save and revert', async () => {
    saveTeamMock.mockResolvedValue(undefined);
    const view = await renderLoaded();
    const canvas = screen.getByTestId('tactical-pitch-canvas');

    await dragPitchMarker(canvas, { c: 2, r: 20 }, { c: 7, r: 20 });
    expect(canvas.getAttribute('data-selected-player')).toBe('9');
    expectInspectorFor(9);

    await fireEvent.click(saveButton());
    await waitFor(() => {
      expect(saveTeamMock).toHaveBeenCalledTimes(1);
    });
    await waitFor(() => {
      expect(saveButton().disabled).toBe(true);
    });
    expectInspectorFor(9);

    await dragPitchMarker(canvas, { c: 7, r: 20 }, { c: 8, r: 20 });
    expect(revertButton().disabled).toBe(false);
    await fireEvent.click(revertButton());
    await fireEvent.click(screen.getByTestId('editor-revert-confirm-btn'));

    expect(screen.getByTestId('inspector-accordion')).toBeTruthy();
    expectInspectorFor(9);
    view.unmount();
  });

  it('hides and restores the skills inspector when collapsing and expanding the right panel', async () => {
    const view = await renderLoaded();
    const canvas = screen.getByTestId('tactical-pitch-canvas');

    await pitchPointer(canvas, 'pointerDown', { c: 2, r: 20 });
    await pitchPointer(canvas, 'pointerUp', { c: 2, r: 20 });
    expectInspectorFor(9);

    await fireEvent.click(screen.getByTestId('editor-collapse-inspector-btn'));
    expect(screen.queryByTestId('inspector-accordion')).toBeNull();
    expect(screen.queryByTestId('inspector-skills-title')).toBeNull();

    await fireEvent.click(screen.getByTestId('editor-expand-inspector-btn'));
    expect(screen.getByTestId('inspector-accordion')).toBeTruthy();
    expectInspectorFor(9);
    expect(screen.getAllByTestId(/^inspector-skill-row-/)).toHaveLength(5);
    view.unmount();
  });

  it('renders skills and both collapsed help sections in order without a toolbar help button', async () => {
    const view = await renderLoaded();

    const rightBody = screen.getByTestId('editor-right-body');
    expect(rightBody.children).toHaveLength(1);
    const accordion = screen.getByTestId('inspector-accordion');
    expect(accordion.parentElement).toBe(rightBody);

    const sections = Array.from(
      accordion.querySelectorAll<HTMLElement>(
        '[data-testid="inspector-skills-section"], [data-testid^="inspector-help-section-"]',
      ),
    );
    expect(sections.map((section) => section.dataset.testid)).toEqual([
      'inspector-skills-section',
      'inspector-help-section-stdlib',
      'inspector-help-section-language',
    ]);
    expect(
      screen.getByTestId('inspector-skills-header').getAttribute('aria-expanded'),
    ).toBe('true');
    expect(
      screen.getByTestId('inspector-skills-title').textContent?.trim(),
    ).toBe(messages.editor.skills.sectionTitle(1));
    expect(
      screen.getByTestId('inspector-help-title-stdlib').textContent?.trim(),
    ).toBe(messages.editor.help[0].title);
    expect(
      screen.getByTestId('inspector-help-title-language').textContent?.trim(),
    ).toBe(messages.editor.help[1].title);
    expect(
      screen.getByTestId('inspector-help-header-stdlib').getAttribute('aria-expanded'),
    ).toBe('false');
    expect(
      screen.getByTestId('inspector-help-header-language').getAttribute('aria-expanded'),
    ).toBe('false');
    expect(screen.queryByTestId('inspector-help-body-stdlib')).toBeNull();
    expect(screen.queryByTestId('inspector-help-body-language')).toBeNull();
    expect(accordion.querySelectorAll('input, textarea, select')).toHaveLength(0);

    const toolbar = screen.getByTestId('editor-toolbar');
    const toolbarButtons = within(toolbar).getAllByRole('button');
    expect(toolbarButtons).toHaveLength(4);
    expect(toolbarButtons.map((button) => button.textContent?.trim())).toEqual([
      messages.editor.check,
      messages.editor.save,
      messages.editor.revert,
      messages.editor.back,
    ]);
    view.unmount();
  });

  it('multi-opens skills and both help sections independently', async () => {
    const view = await renderLoaded();
    const skillsHeader = screen.getByTestId('inspector-skills-header');
    const stdlibHeader = screen.getByTestId('inspector-help-header-stdlib');
    const languageHeader = screen.getByTestId('inspector-help-header-language');

    await fireEvent.click(stdlibHeader);
    await fireEvent.click(languageHeader);
    expect(skillsHeader.getAttribute('aria-expanded')).toBe('true');
    expect(stdlibHeader.getAttribute('aria-expanded')).toBe('true');
    expect(languageHeader.getAttribute('aria-expanded')).toBe('true');
    expect(screen.getByTestId('inspector-team-budget')).toBeTruthy();
    expect(screen.getByTestId('inspector-help-body-stdlib')).toBeTruthy();
    expect(screen.getByTestId('inspector-help-body-language')).toBeTruthy();

    await fireEvent.click(skillsHeader);
    expect(skillsHeader.getAttribute('aria-expanded')).toBe('false');
    expect(screen.queryByTestId('inspector-team-budget')).toBeNull();
    expect(stdlibHeader.getAttribute('aria-expanded')).toBe('true');
    expect(languageHeader.getAttribute('aria-expanded')).toBe('true');
    expect(screen.getByTestId('inspector-help-body-stdlib')).toBeTruthy();
    expect(screen.getByTestId('inspector-help-body-language')).toBeTruthy();

    await fireEvent.click(stdlibHeader);
    expect(stdlibHeader.getAttribute('aria-expanded')).toBe('false');
    expect(screen.queryByTestId('inspector-help-body-stdlib')).toBeNull();
    expect(languageHeader.getAttribute('aria-expanded')).toBe('true');
    expect(screen.getByTestId('inspector-help-body-language')).toBeTruthy();

    await fireEvent.click(languageHeader);
    expect(languageHeader.getAttribute('aria-expanded')).toBe('false');
    expect(screen.queryByTestId('inspector-help-body-language')).toBeNull();
    view.unmount();
  });

  it('updates skills on player switch without closing open help sections', async () => {
    const view = await renderLoaded();
    const stdlibHeader = screen.getByTestId('inspector-help-header-stdlib');
    const languageHeader = screen.getByTestId('inspector-help-header-language');
    await fireEvent.click(stdlibHeader);
    await fireEvent.click(languageHeader);

    const canvas = screen.getByTestId('tactical-pitch-canvas');
    await pitchPointer(canvas, 'pointerDown', { c: 2, r: 20 });
    await pitchPointer(canvas, 'pointerUp', { c: 2, r: 20 });
    expect(canvas.getAttribute('data-selected-player')).toBe('9');
    expectInspectorFor(9);

    expect(stdlibHeader.getAttribute('aria-expanded')).toBe('true');
    expect(languageHeader.getAttribute('aria-expanded')).toBe('true');
    expect(screen.getByTestId('inspector-help-body-stdlib')).toBeTruthy();
    expect(screen.getByTestId('inspector-help-body-language')).toBeTruthy();
    view.unmount();
  });

  it('preserves open help sections across right panel collapse and expand', async () => {
    const view = await renderLoaded();
    await fireEvent.click(screen.getByTestId('inspector-help-header-stdlib'));
    await fireEvent.click(screen.getByTestId('inspector-help-header-language'));

    await fireEvent.click(screen.getByTestId('editor-collapse-inspector-btn'));
    expect(screen.queryByTestId('inspector-accordion')).toBeNull();
    expect(screen.queryByTestId('inspector-help-header-stdlib')).toBeNull();
    expect(screen.queryByTestId('inspector-help-header-language')).toBeNull();

    await fireEvent.click(screen.getByTestId('editor-expand-inspector-btn'));
    expect(
      screen.getByTestId('inspector-help-header-stdlib').getAttribute('aria-expanded'),
    ).toBe('true');
    expect(
      screen.getByTestId('inspector-help-header-language').getAttribute('aria-expanded'),
    ).toBe('true');
    expect(screen.getByTestId('inspector-help-body-stdlib')).toBeTruthy();
    expect(screen.getByTestId('inspector-help-body-language')).toBeTruthy();
    view.unmount();
  });
});

describe('EditorScreen inline skills editing and over-budget handling', () => {
  beforeEach(() => {
    getTeamMock.mockReset();
    saveTeamMock.mockReset();
    getSkillBudgetRulesMock.mockReset();
    checkTeamMock.mockReset();
    installPitchLayout();
  });

  afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
  });

  function overBudgetTeam(): TeamDetails {
    const team = makeFullTeam();
    team.skill_budget = 300;
    return team;
  }

  async function clickSkillCube(skillId: SkillId, tier: number) {
    await fireEvent.click(
      screen.getByTestId(`inspector-skill-cube-${skillId}-${tier}`),
    );
  }

  function expectSaveDisabledWithinBudget() {
    expect(saveButton().disabled).toBe(true);
    expect(saveButton().classList.contains('is-over-budget')).toBe(false);
    expect(saveButton().dataset.overBudget).toBe('false');
    expect(saveButton().getAttribute('title')).toBeNull();
  }

  function expectSaveBlockedByOverflow(overflow: number) {
    expect(saveButton().disabled).toBe(true);
    expect(saveButton().classList.contains('is-over-budget')).toBe(true);
    expect(saveButton().dataset.overBudget).toBe('true');
    expect(saveButton().getAttribute('title')).toBe(
      messages.editor.skills.overBudget(overflow),
    );
  }

  it.each<[string, CheckTeamResult, string, boolean]>([
    ['clean', cleanResult(), 'ok', false],
    ['compiler errors', errorResult(), 'error', true],
  ])(
    'inline skill cube edits mark the editor dirty without changing %s check state',
    async (_label, initialCheck, expectedState, hasDot) => {
      const view = await renderLoaded({
        team: makeFullTeam(),
        initialCheck,
      });
      expect(checkButton().dataset.checkState).toBe(expectedState);

      await clickSkillCube('speed_rate', 100);

      expect(saveButton().disabled).toBe(false);
      expect(revertButton().disabled).toBe(false);
      expect(checkButton().dataset.checkState).toBe(expectedState);
      expect(checkButton().disabled).toBe(true);
      expect(screen.queryByTestId('editor-check-error-dot') !== null).toBe(
        hasDot,
      );
      expect(
        screen.getByTestId('inspector-skill-val-speed_rate').textContent?.trim(),
      ).toBe('100');
      view.unmount();
    },
  );

  it('saves inline skill edits through the unified saveTeam operation without rechecking', async () => {
    const view = await renderLoaded({ team: makeFullTeam() });
    saveTeamMock.mockResolvedValue(undefined);

    await clickSkillCube('speed_rate', 100);
    expect(saveButton().disabled).toBe(false);
    await fireEvent.click(saveButton());

    await waitFor(() => {
      expect(saveTeamMock).toHaveBeenCalledTimes(1);
    });
    const [savedTeamId, savedTeam] = saveTeamMock.mock.calls[0];
    expect(savedTeamId).toBe('arsenal');
    expect(
      savedTeam.players.find((player) => player.number === 1)!
        .static_attributes.speed_rate,
    ).toBe(100);
    expect(checkTeamMock).toHaveBeenCalledTimes(1);
    await waitFor(() => {
      expect(saveButton().disabled).toBe(true);
    });
    expect(revertButton().disabled).toBe(true);
    expect(
      screen.getByTestId('inspector-skill-val-speed_rate').textContent?.trim(),
    ).toBe('100');
    view.unmount();
  });

  it('blocks Save in red with an overflow tooltip during soft-cap overflow and restores Save once back within budget', async () => {
    const view = await renderLoaded({ team: overBudgetTeam() });
    saveTeamMock.mockResolvedValue(undefined);

    expectSaveDisabledWithinBudget();
    await clickSkillCube('speed_rate', 100);

    expectSaveBlockedByOverflow(1);
    expect(
      screen.getByTestId('inspector-team-budget').dataset.overBudget,
    ).toBe('true');
    expect(
      screen.getByTestId('inspector-team-budget-status').textContent?.trim(),
    ).toBe(messages.editor.skills.overBudget(1));
    expect(revertButton().disabled).toBe(false);

    await fireEvent.click(saveButton());
    expect(saveTeamMock).not.toHaveBeenCalled();

    await clickSkillCube('speed_rate', 50);

    expect(
      screen.getByTestId('inspector-team-budget').dataset.overBudget,
    ).toBe('false');
    expect(
      screen.getByTestId('inspector-team-budget-status').textContent?.trim(),
    ).toBe(messages.editor.skills.remaining(25));
    expect(saveButton().disabled).toBe(false);
    expect(saveButton().classList.contains('is-over-budget')).toBe(false);
    expect(saveButton().dataset.overBudget).toBe('false');
    expect(saveButton().getAttribute('title')).toBeNull();
    expect(revertButton().disabled).toBe(false);
    view.unmount();
  });

  it('keeps Check available after a code edit while over-budget Save stays blocked in red', async () => {
    const view = await renderLoaded({ team: overBudgetTeam() });
    checkTeamMock.mockResolvedValue(cleanResult());

    await clickSkillCube('speed_rate', 100);
    expectSaveBlockedByOverflow(1);

    await fireEvent.input(
      screen.getByTestId('handler-textarea-i_have_ball'),
      { target: { value: 'decision: stop' } },
    );

    expect(checkButton().dataset.checkState).toBe('stale');
    expect(checkButton().disabled).toBe(false);
    expectSaveBlockedByOverflow(1);
    expect(revertButton().disabled).toBe(false);

    await fireEvent.click(checkButton());
    await waitFor(() => {
      expect(checkTeamMock).toHaveBeenCalledTimes(2);
    });
    await waitFor(() => {
      expect(checkButton().dataset.checkState).toBe('ok');
    });
    expectSaveBlockedByOverflow(1);
    expect(saveTeamMock).not.toHaveBeenCalled();
    view.unmount();
  });

  it('shows the red over-budget indicator on the collapsed rail if and only if the rail is collapsed and over budget', async () => {
    const view = await renderLoaded({ team: overBudgetTeam() });

    expect(screen.queryByTestId('editor-right-rail-over-budget')).toBeNull();
    await fireEvent.click(screen.getByTestId('editor-collapse-inspector-btn'));
    expect(
      within(screen.getByTestId('editor-right-expand-rail')).queryByTestId(
        'editor-right-rail-over-budget',
      ),
    ).toBeNull();

    await fireEvent.click(screen.getByTestId('editor-expand-inspector-btn'));
    await clickSkillCube('speed_rate', 100);
    expect(screen.queryByTestId('editor-right-rail-over-budget')).toBeNull();

    await fireEvent.click(screen.getByTestId('editor-collapse-inspector-btn'));
    expect(
      within(screen.getByTestId('editor-right-expand-rail')).getByTestId(
        'editor-right-rail-over-budget',
      ),
    ).toBeTruthy();

    await fireEvent.click(screen.getByTestId('editor-expand-inspector-btn'));
    expect(screen.queryByTestId('editor-right-rail-over-budget')).toBeNull();

    await clickSkillCube('speed_rate', 50);
    await fireEvent.click(screen.getByTestId('editor-collapse-inspector-btn'));
    expect(
      within(screen.getByTestId('editor-right-expand-rail')).queryByTestId(
        'editor-right-rail-over-budget',
      ),
    ).toBeNull();
    view.unmount();
  });

  it('preserves overflow on canceled revert and clears it without rechecking on confirmed revert', async () => {
    const view = await renderLoaded({ team: overBudgetTeam() });

    await clickSkillCube('speed_rate', 100);
    await fireEvent.click(screen.getByTestId('editor-collapse-inspector-btn'));
    expect(
      within(screen.getByTestId('editor-right-expand-rail')).getByTestId(
        'editor-right-rail-over-budget',
      ),
    ).toBeTruthy();

    await fireEvent.click(revertButton());
    await fireEvent.click(screen.getByTestId('editor-revert-cancel-btn'));

    expect(
      within(screen.getByTestId('editor-right-expand-rail')).getByTestId(
        'editor-right-rail-over-budget',
      ),
    ).toBeTruthy();
    expectSaveBlockedByOverflow(1);
    expect(revertButton().disabled).toBe(false);

    await fireEvent.click(revertButton());
    await fireEvent.click(screen.getByTestId('editor-revert-confirm-btn'));

    expect(checkTeamMock).toHaveBeenCalledTimes(1);
    expect(saveButton().disabled).toBe(true);
    expect(saveButton().classList.contains('is-over-budget')).toBe(false);
    expect(saveButton().dataset.overBudget).toBe('false');
    expect(saveButton().getAttribute('title')).toBeNull();
    expect(revertButton().disabled).toBe(true);
    expect(
      within(screen.getByTestId('editor-right-expand-rail')).queryByTestId(
        'editor-right-rail-over-budget',
      ),
    ).toBeNull();

    await fireEvent.click(screen.getByTestId('editor-expand-inspector-btn'));
    expect(
      screen.getByTestId('inspector-skill-val-speed_rate').textContent?.trim(),
    ).toBe('50');
    expect(
      screen
        .getByTestId('inspector-team-budget-spent')
        .textContent?.trim(),
    ).toBe('275 / 300');
    view.unmount();
  });

  it('allows an unlimited team to max every skill without blocking Save or showing overflow indicators', async () => {
    const team = makeFullTeam();
    team.skill_budget = null;
    for (const player of team.players) {
      if (player.number === 1) {
        player.static_attributes = {
          reaction_rate: 10,
          speed_rate: 10,
          tackle_rate: 10,
          shot_power: 10,
          shot_accuracy: 10,
        };
      } else {
        player.static_attributes = {
          reaction_rate: 100,
          speed_rate: 100,
          tackle_rate: 100,
          shot_power: 100,
          shot_accuracy: 100,
        };
      }
    }
    const view = await renderLoaded({ team });
    saveTeamMock.mockResolvedValue(undefined);

    for (const skillId of SKILL_IDS) {
      await clickSkillCube(skillId, 100);
    }

    expect(
      screen.getByTestId('inspector-team-budget-label').textContent?.trim(),
    ).toBe(messages.editor.skills.unlimited);
    expect(
      screen
        .getByTestId('inspector-team-budget-spent')
        .textContent?.trim(),
    ).toBe('1705 / 1705');
    expect(
      screen.getByTestId('inspector-team-budget').dataset.overBudget,
    ).toBe('false');
    expect(saveButton().disabled).toBe(false);
    expect(saveButton().classList.contains('is-over-budget')).toBe(false);
    expect(saveButton().dataset.overBudget).toBe('false');
    expect(saveButton().getAttribute('title')).toBeNull();
    await fireEvent.click(screen.getByTestId('editor-collapse-inspector-btn'));
    expect(
      within(screen.getByTestId('editor-right-expand-rail')).queryByTestId(
        'editor-right-rail-over-budget',
      ),
    ).toBeNull();
    await fireEvent.click(screen.getByTestId('editor-expand-inspector-btn'));

    await fireEvent.click(saveButton());
    await waitFor(() => {
      expect(saveTeamMock).toHaveBeenCalledTimes(1);
    });
    const savedTeam = saveTeamMock.mock.calls[0][1];
    for (const player of savedTeam.players) {
      expect(player.static_attributes).toEqual({
        reaction_rate: 100,
        speed_rate: 100,
        tackle_rate: 100,
        shot_power: 100,
        shot_accuracy: 100,
      });
    }
    view.unmount();
  });

  it('prompts on Back when skills are dirty, keeps edits on cancel, and exits without saving on confirm', async () => {
    const view = await renderLoaded({ team: makeFullTeam() });

    await clickSkillCube('speed_rate', 100);
    await fireEvent.click(backButton());
    expect(screen.getByTestId('editor-exit-dialog')).toBeTruthy();

    await fireEvent.click(screen.getByTestId('editor-exit-cancel-btn'));
    expect(screen.queryByTestId('editor-exit-dialog')).toBeNull();
    expect(view.onexit).not.toHaveBeenCalled();
    expect(
      screen.getByTestId('inspector-skill-val-speed_rate').textContent?.trim(),
    ).toBe('100');
    expect(saveButton().disabled).toBe(false);

    await fireEvent.click(backButton());
    await fireEvent.click(screen.getByTestId('editor-exit-confirm-btn'));
    expect(screen.queryByTestId('editor-exit-dialog')).toBeNull();
    expect(view.onexit).toHaveBeenCalledTimes(1);
    expect(saveTeamMock).not.toHaveBeenCalled();
    view.unmount();
  });
});
