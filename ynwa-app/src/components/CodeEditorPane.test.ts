import { fireEvent, render, screen, within } from '@testing-library/svelte';
import { tick } from 'svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type {
  CheckTeamResult,
  HandlerId,
  PlayerHandlers,
  TeamDetails,
} from '../api/types';
import { messages } from '../i18n';
import { HANDLERS, formatDiagnosticText, type DiagnosticLabels } from '../editor/codeModel';
import {
  CODE_AREA_MIN_HEIGHT,
  ERRORS_PANE_DEFAULT_HEIGHT,
  ERRORS_PANE_MAX_HEIGHT,
  ERRORS_PANE_MIN_HEIGHT,
  HORIZONTAL_SPLITTER_HEIGHT,
} from '../editor/layout';
import type { CheckButtonState } from '../editor/session';
import CodeEditorPane from './CodeEditorPane.svelte';

const HANDLER_IDS: HandlerId[] = HANDLERS.map((handler) => handler.id);

function makeHandlers(overrides: Partial<PlayerHandlers> = {}): PlayerHandlers {
  return {
    i_have_ball: 'decision: shoot_to_goal',
    ball_is_free: 'decision: chase_ball',
    team_has_ball: 'decision: run_to attack_position',
    opponent_has_ball: 'decision: defend',
    i_have_set_piece: 'decision: pass_to teammate 9',
    team_has_set_piece: 'decision: run_to attack_position',
    opponent_has_set_piece: 'decision: defend',
    ...overrides,
  };
}

function makeTeam(): TeamDetails {
  return {
    team_id: 'arsenal',
    display_name: 'Arsenal',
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
        play_positions: { basic: 'K1' },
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
        play_positions: { basic: 'B20' },
        set_piece_positions: { 'kick off opp': 'C15' },
        handlers: makeHandlers({
          i_have_ball: 'decision: pass_to teammate 7',
        }),
      },
    ],
  };
}

function cleanResult(): CheckTeamResult {
  return { errors: [], warnings: [] };
}

function diagnosticLabels(): DiagnosticLabels {
  return {
    preamble: messages.editor.code.diagnostic.preamble,
    line: messages.editor.code.diagnostic.line,
    player: messages.editor.code.diagnostic.player,
    handlers: messages.editor.code.handlers,
  };
}

function makeDiagnostics(): CheckTeamResult {
  return {
    errors: [
      {
        location: { scope: 'preamble' },
        severity: 'error',
        line: 2,
        col: 1,
        message: 'unexpected token',
      },
      {
        location: { scope: 'handler', player: 1, handler: 'i_have_ball' },
        severity: 'error',
        line: 1,
        col: 1,
        message: 'unknown identifier',
      },
    ],
    warnings: [
      {
        location: { scope: 'handler', player: 1, handler: 'ball_is_free' },
        severity: 'warning',
        line: 3,
        col: 2,
        message: 'unused binding',
      },
    ],
  };
}

function installHeightMock(height: number) {
  vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockReturnValue({
    x: 0,
    y: 0,
    width: 600,
    height,
    top: 0,
    left: 0,
    right: 600,
    bottom: height,
    toJSON: () => ({}),
  } as DOMRect);
  vi.spyOn(HTMLElement.prototype, 'clientHeight', 'get').mockReturnValue(height);
}

function renderPane(
  overrides: Partial<{
    team: TeamDetails;
    selectedPlayerNumber: number;
    diagnostics: CheckTeamResult | null;
    checkState: CheckButtonState;
  }> = {},
) {
  const onCodeChange = vi.fn();
  const props = {
    team: makeTeam(),
    selectedPlayerNumber: 1,
    diagnostics: cleanResult(),
    checkState: 'ok' as CheckButtonState,
    onCodeChange,
    ...overrides,
  };
  const view = render(CodeEditorPane, props);
  return { ...view, props, onCodeChange };
}

function textarea(testId: string): HTMLTextAreaElement {
  return screen.getByTestId(testId) as HTMLTextAreaElement;
}

afterEach(() => {
  vi.restoreAllMocks();
});

describe('CodeEditorPane tabs and handlers accordion', () => {
  it('renders two tabs with the active player pill and no extra controls', () => {
    renderPane();

    const pane = screen.getByTestId('code-editor-pane');
    const tabbar = screen.getByTestId('code-tabbar');
    const handlersTab = screen.getByTestId('code-tab-handlers');
    const preambleTab = screen.getByTestId('code-tab-preamble');

    expect(within(tabbar).getAllByRole('tab')).toEqual([
      handlersTab,
      preambleTab,
    ]);
    expect(tabbar.querySelectorAll('button')).toHaveLength(2);
    expect(handlersTab.getAttribute('aria-selected')).toBe('true');
    expect(preambleTab.getAttribute('aria-selected')).toBe('false');
    expect(within(handlersTab).getByTestId('code-player-pill').textContent).toBe(
      '#01',
    );
    expect(
      within(handlersTab).getByText(messages.editor.code.handlersTab),
    ).toBeTruthy();
    expect(preambleTab.textContent?.trim()).toBe(
      messages.editor.code.preambleTab,
    );

    expect(pane.querySelectorAll('button')).toHaveLength(
      2 + HANDLER_IDS.length + 1,
    );
    expect(within(pane).getAllByRole('separator')).toHaveLength(1);
  });

  it('groups 7 handlers into play and set-piece groups with i_have_ball open by default', () => {
    renderPane();

    const accordion = screen.getByTestId('handler-accordion');
    const groupHeader = screen.getByTestId('handler-group-setpiece');
    expect(groupHeader.textContent?.trim()).toBe(
      messages.editor.code.setPieceGroup,
    );

    const ordered = Array.from(
      accordion.querySelectorAll(
        '[data-testid^="handler-header-"],[data-testid="handler-group-setpiece"]',
      ),
    ).map((element) => element.getAttribute('data-testid'));
    expect(ordered).toEqual([
      'handler-header-i_have_ball',
      'handler-header-ball_is_free',
      'handler-header-team_has_ball',
      'handler-header-opponent_has_ball',
      'handler-group-setpiece',
      'handler-header-i_have_set_piece',
      'handler-header-team_has_set_piece',
      'handler-header-opponent_has_set_piece',
    ]);

    expect(screen.getByTestId('handler-textarea-i_have_ball')).toBeTruthy();
    for (const handlerId of HANDLER_IDS.filter((id) => id !== 'i_have_ball')) {
      expect(screen.queryByTestId(`handler-textarea-${handlerId}`)).toBeNull();
    }

    for (const handlerId of HANDLER_IDS) {
      const header = screen.getByTestId(`handler-header-${handlerId}`);
      expect(header.children).toHaveLength(1);
      expect(header.children[0].children).toHaveLength(3);
      expect(
        within(header).getByText(messages.editor.code.handlers[handlerId]),
      ).toBeTruthy();
      expect(screen.getByTestId(`handler-preview-${handlerId}`).textContent).toBe(
        makeHandlers()[handlerId],
      );
    }
  });

  it.each(['', '   \n\t\n  '])(
    'renders the localized empty preview label for blank source %j',
    (blankSource) => {
      const team = makeTeam();
      team.players[0].handlers.i_have_ball = blankSource;
      renderPane({ team });

      expect(screen.getByTestId('handler-preview-i_have_ball').textContent).toBe(
        messages.editor.code.emptyPreview,
      );
    },
  );

  it('supports multi-open handler toggling and switching players updates pill and sources', async () => {
    const { props, rerender } = renderPane({ selectedPlayerNumber: 1 });
    await fireEvent.click(screen.getByTestId('handler-header-opponent_has_ball'));

    expect(screen.getByTestId('handler-textarea-i_have_ball')).toBeTruthy();
    expect(
      screen.getByTestId('handler-textarea-opponent_has_ball'),
    ).toBeTruthy();
    expect(textarea('handler-textarea-i_have_ball').value).toBe(
      'decision: shoot_to_goal',
    );

    await fireEvent.click(screen.getByTestId('handler-header-i_have_ball'));
    expect(screen.queryByTestId('handler-textarea-i_have_ball')).toBeNull();
    expect(
      screen.getByTestId('handler-textarea-opponent_has_ball'),
    ).toBeTruthy();

    await rerender({ ...props, selectedPlayerNumber: 9 });
    expect(screen.getByTestId('code-player-pill').textContent).toBe('#09');
    expect(textarea('handler-textarea-opponent_has_ball').value).toBe(
      'decision: defend',
    );

    await fireEvent.click(screen.getByTestId('handler-header-i_have_ball'));
    expect(textarea('handler-textarea-i_have_ball').value).toBe(
      'decision: pass_to teammate 7',
    );
  });

  it('switches to the preamble tab showing the team preamble textarea', async () => {
    renderPane();

    await fireEvent.click(screen.getByTestId('code-tab-preamble'));
    expect(screen.getByTestId('code-tab-preamble').getAttribute('aria-selected')).toBe(
      'true',
    );
    expect(screen.getByTestId('code-tab-handlers').getAttribute('aria-selected')).toBe(
      'false',
    );
    expect(screen.getByTestId('preamble-title').textContent?.trim()).toBe(
      messages.editor.code.preambleTitle,
    );
    expect(textarea('preamble-textarea').value).toBe('let attack_speed = 2');
    expect(screen.queryByTestId('handler-accordion')).toBeNull();

    await fireEvent.click(screen.getByTestId('code-tab-handlers'));
    expect(screen.getByTestId('handler-accordion')).toBeTruthy();
    expect(screen.queryByTestId('preamble-textarea')).toBeNull();
  });
});

describe('CodeEditorPane editing callbacks', () => {
  it.each<[HandlerId]>(HANDLER_IDS.map((handlerId) => [handlerId]))(
    'emits an immutable %s handler update and reflects the new first-line preview',
    async (handlerId) => {
      const team = makeTeam();
      const originalSource = team.players[0].handlers[handlerId];
      const nextSource = `\n  decision: updated ${handlerId}\nmore`;
      const { props, rerender, onCodeChange } = renderPane({ team });
      if (handlerId !== 'i_have_ball') {
        await fireEvent.click(
          screen.getByTestId(`handler-header-${handlerId}`),
        );
      }

      await fireEvent.input(
        screen.getByTestId(`handler-textarea-${handlerId}`),
        { target: { value: nextSource } },
      );
      expect(onCodeChange).toHaveBeenCalledTimes(1);
      const emitted = onCodeChange.mock.calls[0][0] as TeamDetails;
      expect(emitted.players[0].handlers[handlerId]).toBe(nextSource);
      expect(emitted).not.toBe(team);
      expect(team.players[0].handlers[handlerId]).toBe(originalSource);

      await rerender({ ...props, team: emitted });
      expect(
        screen.getByTestId(`handler-preview-${handlerId}`).textContent,
      ).toBe(`decision: updated ${handlerId}`);
    },
  );

  it('emits a preamble update when typing in the preamble textarea', async () => {
    const team = makeTeam();
    const { onCodeChange } = renderPane({ team });
    await fireEvent.click(screen.getByTestId('code-tab-preamble'));

    await fireEvent.input(screen.getByTestId('preamble-textarea'), {
      target: { value: 'let press_distance = 10' },
    });

    expect(onCodeChange).toHaveBeenCalledTimes(1);
    const emitted = onCodeChange.mock.calls[0][0] as TeamDetails;
    expect(emitted.preamble).toBe('let press_distance = 10');
    expect(emitted.players).toEqual(team.players);
    expect(emitted).not.toBe(team);
    expect(team.preamble).toBe('let attack_speed = 2');
  });
});

describe('CodeEditorPane diagnostics and errors panel', () => {
  it('keeps the errors panel collapsed by default and shows the clean status when opened', async () => {
    renderPane({ diagnostics: cleanResult(), checkState: 'ok' });

    expect(screen.getByTestId('code-errors-panel').dataset.errorsOpen).toBe(
      'false',
    );
    expect(screen.queryByTestId('code-errors-body')).toBeNull();
    expect(screen.getByTestId('code-errors-status').textContent).toBe('✓');

    await fireEvent.click(screen.getByTestId('code-errors-header'));
    expect(screen.getByTestId('code-errors-panel').dataset.errorsOpen).toBe(
      'true',
    );
    expect(screen.getByTestId('code-errors-body')).toBeTruthy();
    expect(screen.getByTestId('code-errors-clean').textContent).toBe(
      messages.editor.code.cleanStatus,
    );
    expect(screen.queryAllByTestId('code-error-item')).toHaveLength(0);
    expect(screen.queryAllByTestId('code-warning-item')).toHaveLength(0);
  });

  it.each<CheckButtonState>(['idle', 'checking', 'stale'])(
    'shows a pending status badge for %s check state',
    (checkState) => {
      renderPane({ diagnostics: cleanResult(), checkState });

      expect(screen.getByTestId('code-errors-status').textContent).toBe('•');
    },
  );

  it('auto-expands when mounted with failing diagnostics', async () => {
    renderPane({ diagnostics: makeDiagnostics(), checkState: 'error' });
    await tick();

    expect(screen.getByTestId('code-errors-panel').dataset.errorsOpen).toBe(
      'true',
    );
    expect(screen.getAllByTestId('code-error-item')).toHaveLength(2);
  });

  it('keeps the panel collapsed for warnings-only results and shows warnings when opened', async () => {
    const warningsOnly: CheckTeamResult = {
      errors: [],
      warnings: [makeDiagnostics().warnings[0]],
    };
    renderPane({ diagnostics: warningsOnly, checkState: 'ok' });

    expect(screen.getByTestId('code-errors-panel').dataset.errorsOpen).toBe(
      'false',
    );
    await fireEvent.click(screen.getByTestId('code-errors-header'));
    expect(screen.getByTestId('code-errors-clean').textContent).toBe(
      messages.editor.code.cleanStatus,
    );
    expect(screen.getAllByTestId('code-warning-item')).toHaveLength(1);
  });

  it('auto-expands on new failing diagnostics, formats errors, and marks affected handlers', async () => {
    const clean = cleanResult();
    const { props, rerender } = renderPane({
      diagnostics: clean,
      checkState: 'ok',
    });
    const labels = diagnosticLabels();
    const failing = makeDiagnostics();

    await rerender({ ...props, diagnostics: failing, checkState: 'error' });
    await tick();

    expect(screen.getByTestId('code-errors-panel').dataset.errorsOpen).toBe(
      'true',
    );
    expect(screen.getByTestId('code-errors-status').textContent).toBe('!');
    const errorItems = screen.getAllByTestId('code-error-item');
    expect(errorItems).toHaveLength(2);
    expect(errorItems.map((item) => item.textContent)).toEqual(
      failing.errors.map((diagnostic) => formatDiagnosticText(diagnostic, labels)),
    );
    for (const item of errorItems) {
      expect(item.tagName).toBe('DIV');
    }
    const warningItems = screen.getAllByTestId('code-warning-item');
    expect(warningItems).toHaveLength(1);
    expect(warningItems[0].textContent).toBe(
      formatDiagnosticText(failing.warnings[0], labels),
    );
    expect(warningItems[0].tagName).toBe('DIV');
    expect(
      within(screen.getByTestId('code-errors-body')).queryAllByRole('button'),
    ).toHaveLength(0);

    expect(screen.getByTestId('handler-error-badge-i_have_ball').textContent).toBe(
      '!',
    );
    for (const handlerId of HANDLER_IDS.filter((id) => id !== 'i_have_ball')) {
      expect(
        screen.queryByTestId(`handler-error-badge-${handlerId}`),
      ).toBeNull();
    }

    await rerender({
      ...props,
      selectedPlayerNumber: 9,
      diagnostics: failing,
      checkState: 'error',
    });
    await tick();
    expect(screen.queryByTestId('handler-error-badge-i_have_ball')).toBeNull();
  });

  it('keeps manual collapse until a subsequent failing check arrives', async () => {
    const clean = cleanResult();
    const { props, rerender } = renderPane({
      diagnostics: clean,
      checkState: 'ok',
    });
    const failing = makeDiagnostics();

    await rerender({ ...props, diagnostics: failing, checkState: 'error' });
    await tick();
    expect(screen.getByTestId('code-errors-body')).toBeTruthy();

    await fireEvent.click(screen.getByTestId('code-errors-header'));
    expect(screen.getByTestId('code-errors-panel').dataset.errorsOpen).toBe(
      'false',
    );

    await rerender({ ...props, diagnostics: failing, checkState: 'error' });
    await tick();
    expect(screen.getByTestId('code-errors-panel').dataset.errorsOpen).toBe(
      'false',
    );

    await rerender({ ...props, diagnostics: failing, checkState: 'checking' });
    await tick();
    expect(screen.getByTestId('code-errors-panel').dataset.errorsOpen).toBe(
      'false',
    );

    await rerender({
      ...props,
      diagnostics: makeDiagnostics(),
      checkState: 'error',
    });
    await tick();
    expect(screen.getByTestId('code-errors-panel').dataset.errorsOpen).toBe(
      'true',
    );
  });
});

describe('CodeEditorPane errors splitter', () => {
  it('resizes the errors panel within clamped vertical bounds when open', async () => {
    installHeightMock(500);
    renderPane({ diagnostics: makeDiagnostics(), checkState: 'error' });
    await tick();

    const panel = screen.getByTestId('code-errors-panel');
    expect(Number.parseFloat(panel.style.height)).toBe(ERRORS_PANE_DEFAULT_HEIGHT);
    expect(screen.getByTestId('code-errors-splitter').getAttribute('role')).toBe(
      'separator',
    );
    expect(
      screen.getByTestId('code-errors-splitter').getAttribute('aria-orientation'),
    ).toBe('horizontal');

    const splitter = screen.getByTestId('code-errors-splitter');
    await fireEvent.pointerDown(splitter, { clientY: 300, pointerId: 1 });
    await fireEvent.pointerMove(window, { clientY: 50, pointerId: 1 });
    await tick();
    expect(Number.parseFloat(panel.style.height)).toBe(ERRORS_PANE_MAX_HEIGHT);
    await fireEvent.pointerUp(window, { clientY: 50, pointerId: 1 });
    await fireEvent.pointerMove(window, { clientY: 900, pointerId: 1 });
    await tick();
    expect(Number.parseFloat(panel.style.height)).toBe(ERRORS_PANE_MAX_HEIGHT);

    await fireEvent.pointerDown(splitter, { clientY: 100, pointerId: 1 });
    await fireEvent.pointerMove(window, { clientY: 900, pointerId: 1 });
    await tick();
    expect(Number.parseFloat(panel.style.height)).toBe(ERRORS_PANE_MIN_HEIGHT);
    await fireEvent.pointerCancel(window, { clientY: 900, pointerId: 1 });
    await fireEvent.pointerMove(window, { clientY: 50, pointerId: 1 });
    await tick();
    expect(Number.parseFloat(panel.style.height)).toBe(ERRORS_PANE_MIN_HEIGHT);

    await fireEvent.pointerDown(splitter, { clientY: 150, pointerId: 1 });
    await fireEvent.pointerMove(window, { clientY: 100, pointerId: 1 });
    await tick();
    expect(Number.parseFloat(panel.style.height)).toBe(
      ERRORS_PANE_MIN_HEIGHT + 50,
    );
    await fireEvent.pointerUp(window, { clientY: 100, pointerId: 1 });
  });

  it('respects the code area minimum on shorter containers', async () => {
    const centerHeight = 250;
    installHeightMock(centerHeight);
    renderPane({ diagnostics: makeDiagnostics(), checkState: 'error' });
    await tick();

    const splitter = screen.getByTestId('code-errors-splitter');
    await fireEvent.pointerDown(splitter, { clientY: 100, pointerId: 1 });
    await fireEvent.pointerMove(window, { clientY: 0, pointerId: 1 });
    await tick();

    const expectedMax =
      centerHeight - HORIZONTAL_SPLITTER_HEIGHT - CODE_AREA_MIN_HEIGHT;
    expect(Number.parseFloat(screen.getByTestId('code-errors-panel').style.height)).toBe(
      expectedMax,
    );
    await fireEvent.pointerUp(window, { clientY: 0, pointerId: 1 });
  });

  it('treats splitter dragging as a no-op while collapsed', async () => {
    installHeightMock(500);
    renderPane({ diagnostics: cleanResult(), checkState: 'ok' });

    const splitter = screen.getByTestId('code-errors-splitter');
    await fireEvent.pointerDown(splitter, { clientY: 300, pointerId: 1 });
    await fireEvent.pointerMove(window, { clientY: 0, pointerId: 1 });
    await tick();
    await fireEvent.pointerUp(window, { clientY: 0, pointerId: 1 });

    await fireEvent.click(screen.getByTestId('code-errors-header'));
    expect(
      Number.parseFloat(screen.getByTestId('code-errors-panel').style.height),
    ).toBe(ERRORS_PANE_DEFAULT_HEIGHT);
  });
});
