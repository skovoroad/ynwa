import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { tick } from 'svelte';
import { EditorView } from '@codemirror/view';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type {
  CheckTaskCodeResult,
  HandlerId,
  Task,
  TaskGroup,
  TaskTemplate,
} from '../api/types';
import { checkTaskCode } from '../api/simulation';
import { messages } from '../i18n';
import TaskPickerModal from './TaskPickerModal.svelte';

vi.mock('../api/simulation', () => ({
  checkTaskCode: vi.fn(),
}));

const checkTaskCodeMock = vi.mocked(checkTaskCode);
const labels = messages.editor.taskPicker;

function template(
  id: string,
  group: TaskTemplate['group'],
  description: string,
  code: string,
): TaskTemplate {
  return { id, name: `Template ${id}`, group, description, code };
}

function templatesFixture(): TaskTemplate[] {
  return [
    template(
      'play_a',
      'play',
      'Играй среди {let press_count = 3} ближайших. Всего {press_count}.',
      'if is_among_closest_to_ball(count = press_count) then\n    decision: chase_ball\nend if\ndecision: run_to attack_position',
    ),
    template('play_b', 'play', 'Run.', 'decision: run_to attack_position'),
    template('set_a', 'setpiece', 'Kick.', 'decision: default_set_piece_kick'),
  ];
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

interface Props {
  open: boolean;
  playerNumber: number;
  handlerId: HandlerId;
  slotGroup: TaskGroup;
  currentTask: Task;
  templates: readonly TaskTemplate[];
  onApply: (task: Task) => void;
  onClose: () => void;
  onCheckError?: (error: unknown) => void;
}

function modalProps(overrides: Partial<Props> = {}): Props {
  return {
    open: true,
    playerNumber: 1,
    handlerId: 'i_have_ball',
    slotGroup: 'play',
    currentTask: {
      kind: 'template',
      template_id: 'play_a',
      params: { press_count: '5' },
    },
    templates: templatesFixture(),
    onApply: vi.fn(),
    onClose: vi.fn(),
    onCheckError: vi.fn(),
    ...overrides,
  };
}

async function renderModal(overrides: Partial<Props> = {}) {
  const props = modalProps(overrides);
  const view = render(TaskPickerModal, props);
  await tick();
  return { ...view, props };
}

function getCodeEditorView(testId: string): EditorView {
  const wrapper = screen.getByTestId(testId);
  const content = wrapper.querySelector<HTMLElement>('.cm-content');
  if (!content) {
    throw new Error('editor content is missing');
  }
  const editorView = EditorView.findFromDOM(content);
  if (!editorView) {
    throw new Error('editor view is missing');
  }
  return editorView;
}

async function setCodeEditorValue(testId: string, value: string) {
  const editor = getCodeEditorView(testId);
  editor.dispatch({
    changes: { from: 0, to: editor.state.doc.length, insert: value },
  });
  await tick();
}

function diagnostic(
  severity: 'error' | 'warning',
  line: number,
  message: string,
) {
  return { severity, line, col: 1, message } as const;
}

describe('TaskPickerModal template picker', () => {
  beforeEach(() => {
    checkTaskCodeMock.mockReset();
  });

  afterEach(() => {
    document.body.innerHTML = '';
  });

  it.each<[TaskGroup, TaskTemplate['group'], TaskTemplate['group']]>([
    ['play', 'play', 'setpiece'],
    ['setpiece', 'setpiece', 'play'],
  ])(
    'defaults the group filter to the slot group %s and keeps the current template visible',
    async (slotGroup, expectedPressed, otherGroup) => {
      const currentTemplateId = otherGroup === 'play' ? 'play_a' : 'set_a';
      const view = await renderModal({
        slotGroup,
        currentTask: {
          kind: 'template',
          template_id: currentTemplateId,
          params: {},
        },
      });

      expect(
        screen
          .getByTestId(`task-picker-filter-${slotGroup}`)
          .getAttribute('aria-pressed'),
      ).toBe('true');
      expect(
        screen
          .getByTestId(`task-picker-current-badge-${currentTemplateId}`)
          .textContent?.trim(),
      ).toBe(labels.currentBadge);
      expect(
        screen.getByTestId(`task-picker-template-${currentTemplateId}`),
      ).toBeTruthy();
      expect(
        screen
          .getByTestId(`task-picker-filter-${slotGroup}`)
          .textContent?.trim(),
      ).toBe(
        slotGroup === 'play' ? labels.filterPlay : labels.filterSetPiece,
      );
      expect(expectedPressed).toBe(slotGroup);
      view.unmount();
    },
  );

  it('sorts filtered and unfiltered template lists alphabetically by name', async () => {
    const templates: TaskTemplate[] = [
      { id: 'z_play', name: 'Альфа', group: 'play', description: '', code: 'decision: stop' },
      { id: 'a_play', name: 'Яблоко', group: 'play', description: '', code: 'decision: stop' },
      { id: 'm_set', name: 'Ёлка', group: 'setpiece', description: '', code: 'decision: stop' },
    ];
    const view = await renderModal({
      templates,
      currentTask: { kind: 'code', code: 'decision: stop' },
    });
    const optionIds = () =>
      within(screen.getByTestId('task-picker-template-list'))
        .getAllByRole('button')
        .map((button) => button.getAttribute('data-testid'));

    await fireEvent.click(screen.getByTestId('task-picker-tab-template'));
    expect(optionIds()).toEqual([
      'task-picker-template-z_play',
      'task-picker-template-a_play',
    ]);

    await fireEvent.click(screen.getByTestId('task-picker-filter-all'));
    expect(optionIds()).toEqual([
      'task-picker-template-z_play',
      'task-picker-template-m_set',
      'task-picker-template-a_play',
    ]);

    await fireEvent.click(screen.getByTestId('task-picker-filter-setpiece'));
    expect(optionIds()).toEqual(['task-picker-template-m_set']);
    view.unmount();

    const visibleCurrent = await renderModal({
      templates,
      slotGroup: 'setpiece',
      currentTask: { kind: 'template', template_id: 'z_play', params: {} },
    });
    expect(
      within(screen.getByTestId('task-picker-template-list'))
        .getAllByRole('button')
        .map((button) => button.getAttribute('data-testid')),
    ).toEqual([
      'task-picker-template-z_play',
      'task-picker-template-m_set',
    ]);
    visibleCurrent.unmount();
  });

  it('switches filters between play, set-piece, and all while keeping the current template visible', async () => {
    const view = await renderModal({
      slotGroup: 'setpiece',
      currentTask: {
        kind: 'template',
        template_id: 'play_a',
        params: {},
      },
    });

    expect(screen.getByTestId('task-picker-template-set_a')).toBeTruthy();
    expect(screen.getByTestId('task-picker-template-play_a')).toBeTruthy();
    expect(screen.queryByTestId('task-picker-template-play_b')).toBeNull();

    await fireEvent.click(screen.getByTestId('task-picker-filter-play'));
    expect(screen.getByTestId('task-picker-template-play_a')).toBeTruthy();
    expect(screen.getByTestId('task-picker-template-play_b')).toBeTruthy();
    expect(screen.queryByTestId('task-picker-template-set_a')).toBeNull();

    await fireEvent.click(screen.getByTestId('task-picker-filter-all'));
    expect(screen.getByTestId('task-picker-template-play_a')).toBeTruthy();
    expect(screen.getByTestId('task-picker-template-play_b')).toBeTruthy();
    expect(screen.getByTestId('task-picker-template-set_a')).toBeTruthy();
    expect(
      screen.getByTestId('task-picker-current-badge-play_a'),
    ).toBeTruthy();
    expect(screen.queryByTestId('task-picker-current-badge-set_a')).toBeNull();
    view.unmount();
  });

  it('toggles collapsible description (open by default) and read-only code preview (closed by default)', async () => {
    const view = await renderModal();
    const descriptionToggle = screen.getByTestId(
      'task-picker-description-toggle',
    );
    expect(descriptionToggle.getAttribute('aria-expanded')).toBe('true');
    expect(screen.getByTestId('task-picker-description-body')).toBeTruthy();
    expect(
      screen
        .getByTestId('task-picker-description-param-press_count')
        .textContent?.trim(),
    ).toContain('press_count = 3');
    expect(
      screen.getByTestId('task-picker-preview-name').textContent?.trim(),
    ).toBe('Template play_a');

    expect(
      screen
        .getByTestId('task-picker-code-toggle')
        .getAttribute('aria-expanded'),
    ).toBe('false');
    expect(screen.queryByTestId('task-picker-code-preview')).toBeNull();

    await fireEvent.click(descriptionToggle);
    expect(descriptionToggle.getAttribute('aria-expanded')).toBe('false');
    expect(screen.queryByTestId('task-picker-description-body')).toBeNull();

    await fireEvent.click(screen.getByTestId('task-picker-code-toggle'));
    expect(screen.getByTestId('task-picker-code-preview')).toBeTruthy();
    await waitFor(() => {
      expect(
        screen
          .getByTestId('task-picker-preview-code-editor')
          .querySelector('.cm-content')
          ?.textContent,
      ).toContain('decision: chase_ball');
    });
    expect(
      screen
        .getByTestId('task-picker-preview-code-editor')
        .querySelector('.cm-content')
        ?.getAttribute('contenteditable'),
    ).toBe('false');
    view.unmount();
  });

  it('preserves params and skips apply when re-selecting the current template', async () => {
    const view = await renderModal();
    await fireEvent.click(screen.getByTestId('task-picker-template-apply-btn'));

    expect(view.props.onApply).not.toHaveBeenCalled();
    expect(view.props.onClose).toHaveBeenCalledTimes(1);
    view.unmount();
  });

  it('resets params when selecting a different template and triggers apply', async () => {
    const view = await renderModal();
    await fireEvent.click(screen.getByTestId('task-picker-template-play_b'));
    await fireEvent.click(screen.getByTestId('task-picker-template-apply-btn'));

    expect(view.props.onApply).toHaveBeenCalledWith({
      kind: 'template',
      template_id: 'play_b',
      params: {},
    });
    expect(view.props.onClose).toHaveBeenCalledTimes(1);
    view.unmount();
  });

  it('switches to template with empty params when current task is direct code', async () => {
    const view = await renderModal({
      currentTask: { kind: 'code', code: 'decision: stop' },
    });
    await fireEvent.click(screen.getByTestId('task-picker-tab-template'));
    await fireEvent.click(screen.getByTestId('task-picker-template-play_b'));
    await fireEvent.click(screen.getByTestId('task-picker-template-apply-btn'));

    expect(view.props.onApply).toHaveBeenCalledWith({
      kind: 'template',
      template_id: 'play_b',
      params: {},
    });
    view.unmount();
  });
});

describe('TaskPickerModal direct code tab', () => {
  beforeEach(() => {
    checkTaskCodeMock.mockReset();
  });

  afterEach(() => {
    document.body.innerHTML = '';
  });

  async function openCodeTab(overrides: Partial<Props> = {}) {
    const result = await renderModal(overrides);
    await fireEvent.click(screen.getByTestId('task-picker-tab-code'));
    await tick();
    return result;
  }

  it('starts on the direct code tab when the current task is code', async () => {
    await renderModal({
      currentTask: { kind: 'code', code: 'decision: stop' },
    });
    expect(screen.getByTestId('task-picker-code-tab')).toBeTruthy();
    expect(
      screen
        .getByTestId('task-picker-tab-code')
        .getAttribute('aria-selected'),
    ).toBe('true');
    await waitFor(() => {
      expect(getCodeEditorView('task-picker-code-editor').state.doc.toString()).toBe(
        'decision: stop',
      );
    });
  });

  it('shows copy button only for resolvable current templates and expands let prefix + code', async () => {
    const current: Task = {
      kind: 'template',
      template_id: 'play_a',
      params: { press_count: '5' },
    };
    const view = await openCodeTab({ currentTask: current });
    const copyButton = screen.getByTestId('task-picker-copy-template-btn');
    expect(copyButton.textContent?.trim()).toBe(labels.copyTemplate);

    await fireEvent.click(copyButton);
    await tick();
    expect(getCodeEditorView('task-picker-code-editor').state.doc.toString()).toBe(
      'let press_count = 5\n' +
        'if is_among_closest_to_ball(count = press_count) then\n    decision: chase_ball\nend if\ndecision: run_to attack_position',
    );
    view.unmount();

    const codeView = await openCodeTab({
      currentTask: { kind: 'code', code: 'decision: stop' },
    });
    expect(screen.queryByTestId('task-picker-copy-template-btn')).toBeNull();
    codeView.unmount();

    const missingView = await openCodeTab({
      currentTask: { kind: 'template', template_id: 'ghost', params: {} },
    });
    expect(screen.queryByTestId('task-picker-copy-template-btn')).toBeNull();
    missingView.unmount();
  });

  it('copies the current template with default params when no overrides exist', async () => {
    const view = await openCodeTab({
      currentTask: {
        kind: 'template',
        template_id: 'play_a',
        params: {},
      },
    });
    await fireEvent.click(screen.getByTestId('task-picker-copy-template-btn'));
    await tick();
    expect(
      getCodeEditorView('task-picker-code-editor').state.doc.toString(),
    ).toContain('let press_count = 3\n');
    view.unmount();
  });

  it('renders side FootballScript help sections collapsed by default and toggles them independently', async () => {
    const view = await openCodeTab();
    const help = screen.getByTestId('task-picker-help');
    const sectionIds = messages.editor.help.map((doc) => doc.id);
    expect(sectionIds.length).toBeGreaterThanOrEqual(2);

    for (const id of sectionIds) {
      expect(
        within(help).getByTestId(`inspector-help-header-${id}`),
      ).toBeTruthy();
      expect(
        within(help).getByTestId(`inspector-help-header-${id}`).getAttribute(
          'aria-expanded',
        ),
      ).toBe('false');
      expect(
        within(help).queryByTestId(`inspector-help-body-${id}`),
      ).toBeNull();
    }

    const first = sectionIds[0];
    const second = sectionIds[1];
    await fireEvent.click(
      within(help).getByTestId(`inspector-help-header-${first}`),
    );
    expect(
      within(help).getByTestId(`inspector-help-body-${first}`),
    ).toBeTruthy();
    expect(
      within(help).queryByTestId(`inspector-help-body-${second}`),
    ).toBeNull();

    await fireEvent.click(
      within(help).getByTestId(`inspector-help-header-${second}`),
    );
    expect(
      within(help).getByTestId(`inspector-help-body-${second}`),
    ).toBeTruthy();
    expect(
      within(help).getByTestId(`inspector-help-body-${first}`),
    ).toBeTruthy();

    await fireEvent.click(
      within(help).getByTestId(`inspector-help-header-${first}`),
    );
    expect(
      within(help).queryByTestId(`inspector-help-body-${first}`),
    ).toBeNull();
    expect(
      within(help).getByTestId(`inspector-help-body-${second}`),
    ).toBeTruthy();
    view.unmount();
  });

  it('checks code with player context and opens the diagnostics drawer with errors and warnings', async () => {
    const result: CheckTaskCodeResult = {
      errors: [diagnostic('error', 2, 'error at 2:5: boom')],
      warnings: [diagnostic('warning', 0, 'warning without line')],
    };
    checkTaskCodeMock.mockResolvedValue(result);
    const view = await openCodeTab({
      currentTask: { kind: 'code', code: 'decision: bogus_action' },
      playerNumber: 3,
    });

    await fireEvent.click(screen.getByTestId('task-picker-check-btn'));
    await waitFor(() => {
      expect(
        screen.getByTestId('task-picker-diagnostics').getAttribute('data-open'),
      ).toBe('true');
    });
    expect(checkTaskCodeMock).toHaveBeenCalledTimes(1);
    expect(checkTaskCodeMock).toHaveBeenCalledWith({
      code: 'decision: bogus_action',
      player_number: 3,
    });
    expect(
      screen.getByTestId('task-picker-diagnostics-status').textContent?.trim(),
    ).toBe('!');
    expect(
      screen.getByTestId('task-picker-diagnostic-error').textContent?.trim(),
    ).toBe(`${labels.diagnosticLine(2)}: error at 2:5: boom`);
    expect(
      screen.getByTestId('task-picker-diagnostic-warning').textContent?.trim(),
    ).toBe('warning without line');
    view.unmount();
  });

  it('blocks apply when errors exist and keeps the modal open', async () => {
    checkTaskCodeMock.mockResolvedValue({
      errors: [diagnostic('error', 1, 'error at 1:1: boom')],
      warnings: [],
    });
    const view = await openCodeTab({
      currentTask: { kind: 'code', code: 'decision: bogus_action' },
    });

    await fireEvent.click(screen.getByTestId('task-picker-apply-btn'));
    await waitFor(() => {
      expect(
        screen.getByTestId('task-picker-diagnostics').getAttribute('data-open'),
      ).toBe('true');
    });

    expect(view.props.onApply).not.toHaveBeenCalled();
    expect(view.props.onClose).not.toHaveBeenCalled();
    expect(
      screen.getByTestId('task-picker-diagnostics-status').textContent?.trim(),
    ).toBe('!');
    view.unmount();
  });

  it.each<[string, CheckTaskCodeResult]>([
    ['clean result', { errors: [], warnings: [] }],
    [
      'warnings only',
      { errors: [], warnings: [diagnostic('warning', 1, 'unused variable')] },
    ],
  ])('allows apply with %s and closes the modal', async (label, result) => {
    checkTaskCodeMock.mockResolvedValue(result);
    const view = await openCodeTab({
      currentTask: { kind: 'code', code: 'decision: stop' },
      playerNumber: 2,
    });

    await fireEvent.click(screen.getByTestId('task-picker-apply-btn'));
    await waitFor(() => {
      expect(view.props.onApply).toHaveBeenCalledWith({
        kind: 'code',
        code: 'decision: stop',
      });
    });
    expect(view.props.onClose).toHaveBeenCalledTimes(1);
    expect(checkTaskCodeMock).toHaveBeenCalledWith({
      code: 'decision: stop',
      player_number: 2,
    });
    if (label === 'clean result') {
      expect(
        screen.getByTestId('task-picker-diagnostics-clean'),
      ).toBeTruthy();
    } else {
      expect(
        screen.getByTestId('task-picker-diagnostic-warning').textContent?.trim(),
      ).toBe(`${labels.diagnosticLine(1)}: unused variable`);
    }
    view.unmount();
  });

  it('applies code after copy-from-template and includes warnings in diagnostics', async () => {
    checkTaskCodeMock.mockResolvedValue({
      errors: [],
      warnings: [diagnostic('warning', 1, 'unused variable')],
    });
    const view = await openCodeTab({
      currentTask: {
        kind: 'template',
        template_id: 'play_a',
        params: { press_count: '4' },
      },
    });
    await fireEvent.click(screen.getByTestId('task-picker-copy-template-btn'));
    await tick();
    const copied = getCodeEditorView('task-picker-code-editor')
      .state.doc.toString();

    await fireEvent.click(screen.getByTestId('task-picker-apply-btn'));
    await waitFor(() => {
      expect(view.props.onApply).toHaveBeenCalledWith({
        kind: 'code',
        code: copied,
      });
    });
    expect(
      screen.getByTestId('task-picker-diagnostic-warning').textContent?.trim(),
    ).toBe(`${labels.diagnosticLine(1)}: unused variable`);
    view.unmount();
  });

  it('surfaces IPC failures through onCheckError without closing the modal', async () => {
    const failure = { code: 'SIMULATION_ERROR', message: 'checker failed' };
    checkTaskCodeMock.mockRejectedValue(failure);
    const view = await openCodeTab({
      currentTask: { kind: 'code', code: 'decision: stop' },
    });

    await fireEvent.click(screen.getByTestId('task-picker-check-btn'));
    await waitFor(() => {
      expect(view.props.onCheckError).toHaveBeenCalledWith(failure);
    });
    expect(view.props.onClose).not.toHaveBeenCalled();
    expect(screen.getByTestId('task-picker-dialog')).toBeTruthy();
    expect(
      screen.getByTestId('task-picker-diagnostics-status').textContent?.trim(),
    ).toBe('•');

    checkTaskCodeMock.mockRejectedValue(failure);
    await fireEvent.click(screen.getByTestId('task-picker-apply-btn'));
    await waitFor(() => {
      expect(view.props.onCheckError).toHaveBeenCalledTimes(2);
    });
    expect(view.props.onApply).not.toHaveBeenCalled();
    view.unmount();
  });

  it('cancels a stale apply/check response when the modal closes or code changes', async () => {
    const pendingApply = deferred<CheckTaskCodeResult>();
    checkTaskCodeMock.mockReturnValueOnce(pendingApply.promise);
    const view = await openCodeTab({
      currentTask: { kind: 'code', code: 'decision: stop' },
    });

    await fireEvent.click(screen.getByTestId('task-picker-apply-btn'));
    await fireEvent.click(screen.getByTestId('task-picker-close-btn'));
    pendingApply.resolve({ errors: [], warnings: [] });
    await tick();
    expect(view.props.onApply).not.toHaveBeenCalled();
    view.unmount();

    const pendingCheck = deferred<CheckTaskCodeResult>();
    checkTaskCodeMock.mockReturnValueOnce(pendingCheck.promise);
    const onCheckError = vi.fn();
    const second = await openCodeTab({
      currentTask: { kind: 'code', code: 'decision: stop' },
      onCheckError,
    });
    await fireEvent.click(screen.getByTestId('task-picker-check-btn'));
    await setCodeEditorValue('task-picker-code-editor', 'decision: changed');
    pendingCheck.resolve({
      errors: [diagnostic('error', 1, 'stale error')],
      warnings: [],
    });
    await tick();
    expect(onCheckError).not.toHaveBeenCalled();
    expect(
      screen
        .getByTestId('task-picker-diagnostics')
        .getAttribute('data-open'),
    ).toBe('false');
    expect(second.props.onApply).not.toHaveBeenCalled();
    second.unmount();
  });
});
