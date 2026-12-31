import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { tick } from 'svelte';
import { EditorView } from '@codemirror/view';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type {
  CheckTemplateResult,
  CodeDiagnostic,
  TaskTemplate,
} from '../api/types';
import { checkTemplate, saveTemplate } from '../api/templates';
import { messages } from '../i18n';
import TemplateEditorModal from './TemplateEditorModal.svelte';

vi.mock('../api/templates', () => ({
  checkTemplate: vi.fn(),
  saveTemplate: vi.fn(),
}));

const checkTemplateMock = vi.mocked(checkTemplate);
const saveTemplateMock = vi.mocked(saveTemplate);
const labels = messages.editor.templateModal;

function makeTemplate(overrides: Partial<TaskTemplate> = {}): TaskTemplate {
  return {
    id: 'press',
    name: 'Press',
    group: 'play',
    description: 'Press within {let press_count = 3} nearest.',
    code: 'decision: chase_ball',
    ...overrides,
  };
}

function templatesFixture(): TaskTemplate[] {
  return [
    makeTemplate(),
    makeTemplate({
      id: 'beta',
      name: 'Бета',
      group: 'setpiece',
      description: 'Set piece.',
      code: 'decision: stop',
    }),
    makeTemplate({
      id: 'alpha',
      name: 'Alpha',
      group: 'play',
      description: 'Run.',
      code: 'decision: run_to attack_position',
    }),
  ];
}

function diagnostic(
  severity: 'error' | 'warning',
  line: number,
  message: string,
  col = 1,
): CodeDiagnostic {
  return { severity, line, col, message };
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
  template?: TaskTemplate | null;
  templates: readonly TaskTemplate[];
  onSaved: (template: TaskTemplate) => void;
  onClose: () => void;
  onApiError?: (kind: 'check' | 'save', error: unknown) => void;
}

function modalProps(overrides: Partial<Props> = {}): Props {
  return {
    open: true,
    template: null,
    templates: templatesFixture(),
    onSaved: vi.fn(),
    onClose: vi.fn(),
    onApiError: vi.fn(),
    ...overrides,
  };
}

async function renderModal(overrides: Partial<Props> = {}) {
  const props = modalProps(overrides);
  const view = render(TemplateEditorModal, props);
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

function nameInput(): HTMLInputElement {
  return screen.getByTestId('template-modal-name-input') as HTMLInputElement;
}

function descriptionInput(): HTMLTextAreaElement {
  return screen.getByTestId(
    'template-modal-description-input',
  ) as HTMLTextAreaElement;
}

async function setName(value: string) {
  await fireEvent.input(nameInput(), { target: { value } });
}

async function setDescription(value: string) {
  await fireEvent.input(descriptionInput(), { target: { value } });
}

function cleanResult(): CheckTemplateResult {
  return { errors: [], warnings: [] };
}

describe('TemplateEditorModal', () => {
  beforeEach(() => {
    checkTemplateMock.mockReset();
    saveTemplateMock.mockReset();
  });

  afterEach(() => {
    document.body.innerHTML = '';
  });

  it('initializes create mode with empty fields, default play group, and side help', async () => {
    const view = await renderModal();
    expect(screen.getByTestId('template-modal-dialog')).toBeTruthy();
    expect(
      screen.getByTestId('template-modal-title').textContent?.trim(),
    ).toBe(labels.createTitle);
    expect(nameInput().value).toBe('');
    expect(descriptionInput().value).toBe('');
    expect(
      screen
        .getByTestId('template-modal-group-play')
        .getAttribute('aria-pressed'),
    ).toBe('true');
    expect(
      screen
        .getByTestId('template-modal-group-setpiece')
        .getAttribute('aria-pressed'),
    ).toBe('false');
    expect(getCodeEditorView('template-modal-code-editor').state.doc.toString()).toBe('');
    expect(
      screen
        .getByTestId('template-modal-diagnostics')
        .getAttribute('data-open'),
    ).toBe('false');

    const help = screen.getByTestId('template-modal-help');
    for (const doc of messages.editor.help) {
      expect(
        within(help).getByTestId(`inspector-help-header-${doc.id}`),
      ).toBeTruthy();
    }
    expect(checkTemplateMock).not.toHaveBeenCalled();
    expect(saveTemplateMock).not.toHaveBeenCalled();
    view.unmount();
  });

  it('initializes edit mode from the selected template including set-piece group', async () => {
    const template = makeTemplate({
      id: 'beta',
      name: 'Бета',
      group: 'setpiece',
      description: 'Kick from {let zone = region A1:B2}.',
      code: 'if true then\n    decision: stop\nend if',
    });
    const view = await renderModal({ template });

    expect(
      screen.getByTestId('template-modal-title').textContent?.trim(),
    ).toBe(labels.editTitle);
    expect(nameInput().value).toBe('Бета');
    expect(descriptionInput().value).toBe('Kick from {let zone = region A1:B2}.');
    expect(
      screen
        .getByTestId('template-modal-group-setpiece')
        .getAttribute('aria-pressed'),
    ).toBe('true');
    expect(
      screen
        .getByTestId('template-modal-group-play')
        .getAttribute('aria-pressed'),
    ).toBe('false');
    await waitFor(() => {
      expect(
        getCodeEditorView('template-modal-code-editor').state.doc.toString(),
      ).toBe('if true then\n    decision: stop\nend if');
    });
    view.unmount();
  });

  it.each(['', '   ', '\t\n'])(
    'shows a blank name error and blocks save without backend calls for %j',
    async (name) => {
      checkTemplateMock.mockResolvedValue(cleanResult());
      const view = await renderModal();
      await setName(name);
      await setCodeEditorValue('template-modal-code-editor', 'decision: stop');

      await fireEvent.click(screen.getByTestId('template-modal-save-btn'));

      expect(
        screen.getByTestId('template-modal-name-error').textContent?.trim(),
      ).toBe(labels.nameErrors.blank);
      expect(checkTemplateMock).not.toHaveBeenCalled();
      expect(saveTemplateMock).not.toHaveBeenCalled();
      expect(view.props.onSaved).not.toHaveBeenCalled();
      expect(view.props.onClose).not.toHaveBeenCalled();
      expect(screen.getByTestId('template-modal-dialog')).toBeTruthy();

      await setName('Valid Name');
      expect(screen.queryByTestId('template-modal-name-error')).toBeNull();
      view.unmount();
    },
  );

  it.each(['press', 'PRESS', '  Бета  ', 'бета', 'БЕТА'])(
    'shows a duplicate name error and blocks save without backend calls for %j',
    async (name) => {
      checkTemplateMock.mockResolvedValue(cleanResult());
      const view = await renderModal();
      await setName(name);
      await setCodeEditorValue('template-modal-code-editor', 'decision: stop');

      await fireEvent.click(screen.getByTestId('template-modal-save-btn'));

      expect(
        screen.getByTestId('template-modal-name-error').textContent?.trim(),
      ).toBe(labels.nameErrors.duplicate);
      expect(checkTemplateMock).not.toHaveBeenCalled();
      expect(saveTemplateMock).not.toHaveBeenCalled();
      expect(view.props.onClose).not.toHaveBeenCalled();

      await setName('Unique Name');
      expect(screen.queryByTestId('template-modal-name-error')).toBeNull();
      view.unmount();
    },
  );

  it('allows a case-only self-rename on edit and saves with the preserved id', async () => {
    const original = makeTemplate();
    const saved = { ...original, name: 'PRESS' };
    checkTemplateMock.mockResolvedValue(cleanResult());
    saveTemplateMock.mockResolvedValue(saved);
    const view = await renderModal({ template: original });
    await setName('PRESS');
    await setCodeEditorValue('template-modal-code-editor', 'decision: stop');

    await fireEvent.click(screen.getByTestId('template-modal-save-btn'));

    await waitFor(() => {
      expect(view.props.onSaved).toHaveBeenCalledWith(saved);
    });
    expect(saveTemplateMock).toHaveBeenCalledWith({
      id: 'press',
      name: 'PRESS',
      group: 'play',
      description: original.description.trim(),
      code: 'decision: stop',
    });
    expect(view.props.onClose).toHaveBeenCalledTimes(1);
    view.unmount();
  });

  it('toggles the editable Игра/Стандарт category in create and edit modes', async () => {
    checkTemplateMock.mockResolvedValue(cleanResult());
    const createdSaved = makeTemplate({
      id: 'generated',
      name: 'New',
      group: 'setpiece',
    });
    saveTemplateMock.mockResolvedValueOnce(createdSaved);
    const createView = await renderModal();
    await setName('New');
    await fireEvent.click(screen.getByTestId('template-modal-group-setpiece'));
    expect(
      screen
        .getByTestId('template-modal-group-setpiece')
        .getAttribute('aria-pressed'),
    ).toBe('true');
    await fireEvent.click(screen.getByTestId('template-modal-save-btn'));
    await waitFor(() => {
      expect(saveTemplateMock).toHaveBeenCalledWith(
        expect.objectContaining({ group: 'setpiece' }),
      );
    });
    createView.unmount();

    saveTemplateMock.mockReset();
    const editTemplate = makeTemplate({ group: 'setpiece' });
    const editedSaved = { ...editTemplate, group: 'play' as const };
    saveTemplateMock.mockResolvedValueOnce(editedSaved);
    const editView = await renderModal({ template: editTemplate });
    await fireEvent.click(screen.getByTestId('template-modal-group-play'));
    expect(
      screen
        .getByTestId('template-modal-group-play')
        .getAttribute('aria-pressed'),
    ).toBe('true');
    await fireEvent.click(screen.getByTestId('template-modal-save-btn'));
    await waitFor(() => {
      expect(saveTemplateMock).toHaveBeenCalledWith(
        expect.objectContaining({ id: 'press', group: 'play' }),
      );
    });
    editView.unmount();
  });

  it.each(['', 'press'])(
    'checks description and code regardless of name validity %j',
    async (name) => {
      checkTemplateMock.mockResolvedValue(cleanResult());
      const view = await renderModal();
      await setName(name);
      await setDescription('  Press within {let press_count = 3}.  ');
      await setCodeEditorValue(
        'template-modal-code-editor',
        'let unused = 5\ndecision: stop',
      );

      await fireEvent.click(screen.getByTestId('template-modal-check-btn'));

      await waitFor(() => {
        expect(checkTemplateMock).toHaveBeenCalledTimes(1);
      });
      expect(checkTemplateMock).toHaveBeenCalledWith({
        description: '  Press within {let press_count = 3}.  ',
        code: 'let unused = 5\ndecision: stop',
      });
      expect(screen.queryByTestId('template-modal-name-error')).toBeNull();
      expect(
        screen
          .getByTestId('template-modal-diagnostics')
          .getAttribute('data-open'),
      ).toBe('true');
      expect(
        screen
          .getByTestId('template-modal-diagnostics-clean')
          .textContent?.trim(),
      ).toBe(labels.cleanStatus);
      expect(saveTemplateMock).not.toHaveBeenCalled();
      view.unmount();
    },
  );

  it('formats diagnostics by description prefix and code line and toggles the drawer', async () => {
    checkTemplateMock.mockResolvedValue({
      errors: [
        diagnostic('error', 0, 'error at 0:0: bad prefix', 0),
        diagnostic('error', 3, 'error at 3:2: bad code', 2),
      ],
      warnings: [diagnostic('warning', 2, 'warning at 2:1: unused')],
    });
    const view = await renderModal();
    await setCodeEditorValue('template-modal-code-editor', 'decision: bogus');
    await fireEvent.click(screen.getByTestId('template-modal-check-btn'));

    await waitFor(() => {
      expect(
        screen
          .getByTestId('template-modal-diagnostics')
          .getAttribute('data-open'),
      ).toBe('true');
    });
    expect(
      screen
        .getAllByTestId('template-modal-diagnostic-error')
        .map((item) => item.textContent?.trim()),
    ).toEqual([
      'описание: error at 0:0: bad prefix',
      'стр. 3: error at 3:2: bad code',
    ]);
    expect(
      screen
        .getByTestId('template-modal-diagnostic-warning')
        .textContent?.trim(),
    ).toBe('стр. 2: warning at 2:1: unused');
    expect(
      screen
        .getByTestId('template-modal-diagnostics-status')
        .textContent?.trim(),
    ).toBe('!');

    const header = screen.getByTestId('template-modal-diagnostics-header');
    expect(header.getAttribute('aria-expanded')).toBe('true');
    await fireEvent.click(header);
    expect(
      screen
        .getByTestId('template-modal-diagnostics')
        .getAttribute('data-open'),
    ).toBe('false');
    expect(screen.queryByTestId('template-modal-diagnostic-error')).toBeNull();
    view.unmount();
  });

  it('blocks save on compiler errors while keeping the modal and draft open', async () => {
    checkTemplateMock.mockResolvedValue({
      errors: [diagnostic('error', 1, 'error at 1:1: boom')],
      warnings: [],
    });
    const view = await renderModal();
    await setName('New Template');
    await setDescription('Draft description');
    await setCodeEditorValue('template-modal-code-editor', 'decision: bogus');

    await fireEvent.click(screen.getByTestId('template-modal-save-btn'));

    await waitFor(() => {
      expect(checkTemplateMock).toHaveBeenCalledTimes(1);
    });
    expect(saveTemplateMock).not.toHaveBeenCalled();
    expect(view.props.onSaved).not.toHaveBeenCalled();
    expect(view.props.onClose).not.toHaveBeenCalled();
    expect(screen.getByTestId('template-modal-dialog')).toBeTruthy();
    expect(
      screen
        .getByTestId('template-modal-diagnostics')
        .getAttribute('data-open'),
    ).toBe('true');
    expect(
      screen
        .getByTestId('template-modal-diagnostic-error')
        .textContent?.trim(),
    ).toBe('стр. 1: error at 1:1: boom');
    expect(nameInput().value).toBe('New Template');
    expect(descriptionInput().value).toBe('Draft description');
    view.unmount();
  });

  it('saves with non-blocking warnings and trims name and description', async () => {
    checkTemplateMock.mockResolvedValue({
      errors: [],
      warnings: [diagnostic('warning', 1, 'warning at 1:1: unused')],
    });
    const saved = makeTemplate({
      id: 'generated-id',
      name: 'New Template',
      group: 'setpiece',
      description: 'Trimmed description',
      code: 'let unused = 5\ndecision: stop',
    });
    saveTemplateMock.mockResolvedValue(saved);
    const view = await renderModal();
    await setName('  New Template  ');
    await setDescription('  Trimmed description  ');
    await fireEvent.click(screen.getByTestId('template-modal-group-setpiece'));
    await setCodeEditorValue(
      'template-modal-code-editor',
      'let unused = 5\ndecision: stop',
    );

    await fireEvent.click(screen.getByTestId('template-modal-save-btn'));

    await waitFor(() => {
      expect(view.props.onSaved).toHaveBeenCalledWith(saved);
    });
    expect(checkTemplateMock).toHaveBeenCalledWith({
      description: '  Trimmed description  ',
      code: 'let unused = 5\ndecision: stop',
    });
    expect(saveTemplateMock).toHaveBeenCalledWith({
      id: null,
      name: 'New Template',
      group: 'setpiece',
      description: 'Trimmed description',
      code: 'let unused = 5\ndecision: stop',
    });
    expect(
      screen
        .getByTestId('template-modal-diagnostic-warning')
        .textContent?.trim(),
    ).toBe('стр. 1: warning at 1:1: unused');
    expect(view.props.onClose).toHaveBeenCalledTimes(1);
    view.unmount();
  });

  it('saves edits with trimmed fields and the existing id', async () => {
    const template = makeTemplate();
    const saved: TaskTemplate = {
      id: 'press',
      name: 'Renamed',
      group: 'setpiece',
      description: 'Updated description',
      code: 'decision: pass_to teammate 9',
    };
    checkTemplateMock.mockResolvedValue(cleanResult());
    saveTemplateMock.mockResolvedValue(saved);
    const view = await renderModal({ template });
    await setName('  Renamed  ');
    await setDescription('  Updated description  ');
    await fireEvent.click(screen.getByTestId('template-modal-group-setpiece'));
    await setCodeEditorValue(
      'template-modal-code-editor',
      'decision: pass_to teammate 9',
    );

    await fireEvent.click(screen.getByTestId('template-modal-save-btn'));

    await waitFor(() => {
      expect(view.props.onSaved).toHaveBeenCalledWith(saved);
    });
    expect(saveTemplateMock).toHaveBeenCalledWith({
      id: 'press',
      name: 'Renamed',
      group: 'setpiece',
      description: 'Updated description',
      code: 'decision: pass_to teammate 9',
    });
    view.unmount();
  });

  it('cancels stale check responses when the draft changes', async () => {
    const pendingCheck = deferred<CheckTemplateResult>();
    checkTemplateMock.mockReturnValueOnce(pendingCheck.promise);
    const onApiError = vi.fn();
    const view = await renderModal({ onApiError });
    await setName('New');
    await setCodeEditorValue('template-modal-code-editor', 'decision: stop');

    await fireEvent.click(screen.getByTestId('template-modal-check-btn'));
    expect(
      (screen.getByTestId('template-modal-check-btn') as HTMLButtonElement)
        .disabled,
    ).toBe(true);

    await setDescription('changed while checking');
    expect(
      (screen.getByTestId('template-modal-check-btn') as HTMLButtonElement)
        .disabled,
    ).toBe(false);
    pendingCheck.resolve({
      errors: [diagnostic('error', 1, 'stale error')],
      warnings: [],
    });
    await tick();

    expect(
      screen
        .getByTestId('template-modal-diagnostics')
        .getAttribute('data-open'),
    ).toBe('false');
    expect(screen.queryByTestId('template-modal-diagnostic-error')).toBeNull();
    expect(onApiError).not.toHaveBeenCalled();
    view.unmount();

    const pendingFailure = deferred<CheckTemplateResult>();
    checkTemplateMock.mockReturnValueOnce(pendingFailure.promise);
    const errorView = await renderModal({ onApiError });
    await setName('New');
    await fireEvent.click(screen.getByTestId('template-modal-check-btn'));
    await setDescription('changed again');
    pendingFailure.reject(new Error('stale failure'));
    await tick();
    expect(onApiError).not.toHaveBeenCalled();
    expect(
      (screen.getByTestId('template-modal-check-btn') as HTMLButtonElement)
        .disabled,
    ).toBe(false);
    errorView.unmount();
  });

  it('cancels stale save responses when the draft changes or the modal closes', async () => {
    const pendingCheck = deferred<CheckTemplateResult>();
    checkTemplateMock.mockReturnValueOnce(pendingCheck.promise);
    const view = await renderModal();
    await setName('New');
    await fireEvent.click(screen.getByTestId('template-modal-save-btn'));
    await setDescription('changed before check resolves');
    pendingCheck.resolve(cleanResult());
    await tick();
    expect(saveTemplateMock).not.toHaveBeenCalled();
    expect(view.props.onSaved).not.toHaveBeenCalled();
    expect(view.props.onClose).not.toHaveBeenCalled();
    view.unmount();

    checkTemplateMock.mockReset();
    saveTemplateMock.mockReset();
    checkTemplateMock.mockResolvedValue(cleanResult());
    const pendingSave = deferred<TaskTemplate>();
    saveTemplateMock.mockReturnValueOnce(pendingSave.promise);
    const closeView = await renderModal();
    await setName('New');
    await fireEvent.click(screen.getByTestId('template-modal-save-btn'));
    await waitFor(() => {
      expect(saveTemplateMock).toHaveBeenCalledTimes(1);
    });
    await fireEvent.click(screen.getByTestId('template-modal-close-btn'));
    pendingSave.resolve(makeTemplate({ id: 'generated' }));
    await tick();
    expect(closeView.props.onSaved).not.toHaveBeenCalled();
    expect(closeView.props.onClose).toHaveBeenCalledTimes(1);
    closeView.unmount();
  });

  it('routes check transport failures to onApiError and preserves the open draft', async () => {
    const failure = { code: 'SIMULATION_ERROR', message: 'checker failed' };
    checkTemplateMock.mockRejectedValue(failure);
    const view = await renderModal();
    await setName('Draft Name');
    await setDescription('Draft description');
    await setCodeEditorValue('template-modal-code-editor', 'decision: stop');

    await fireEvent.click(screen.getByTestId('template-modal-check-btn'));

    await waitFor(() => {
      expect(view.props.onApiError).toHaveBeenCalledWith('check', failure);
    });
    expect(screen.getByTestId('template-modal-dialog')).toBeTruthy();
    expect(screen.queryByTestId('template-modal-name-error')).toBeNull();
    expect(nameInput().value).toBe('Draft Name');
    expect(descriptionInput().value).toBe('Draft description');
    expect(getCodeEditorView('template-modal-code-editor').state.doc.toString()).toBe(
      'decision: stop',
    );
    expect(view.props.onClose).not.toHaveBeenCalled();
    expect(
      (screen.getByTestId('template-modal-check-btn') as HTMLButtonElement)
        .disabled,
    ).toBe(false);
    view.unmount();
  });

  it('routes save check failures to onApiError without calling saveTemplate', async () => {
    const failure = { code: 'INVALID_INPUT', message: 'bad' };
    checkTemplateMock.mockRejectedValue(failure);
    const view = await renderModal();
    await setName('Draft Name');
    await setDescription('Draft description');
    await setCodeEditorValue('template-modal-code-editor', 'decision: stop');

    await fireEvent.click(screen.getByTestId('template-modal-save-btn'));

    await waitFor(() => {
      expect(view.props.onApiError).toHaveBeenCalledWith('check', failure);
    });
    expect(saveTemplateMock).not.toHaveBeenCalled();
    expect(view.props.onSaved).not.toHaveBeenCalled();
    expect(view.props.onClose).not.toHaveBeenCalled();
    expect(screen.getByTestId('template-modal-dialog')).toBeTruthy();
    expect(nameInput().value).toBe('Draft Name');
    expect(descriptionInput().value).toBe('Draft description');
    view.unmount();
  });

  it('routes saveTemplate transport failures to onApiError and preserves the open draft', async () => {
    const failure = new Error('ipc transport failed');
    checkTemplateMock.mockResolvedValue(cleanResult());
    saveTemplateMock.mockRejectedValue(failure);
    const view = await renderModal();
    await setName('Draft Name');
    await setDescription('Draft description');
    await setCodeEditorValue('template-modal-code-editor', 'decision: stop');

    await fireEvent.click(screen.getByTestId('template-modal-save-btn'));

    await waitFor(() => {
      expect(view.props.onApiError).toHaveBeenCalledWith('save', failure);
    });
    expect(view.props.onSaved).not.toHaveBeenCalled();
    expect(view.props.onClose).not.toHaveBeenCalled();
    expect(screen.getByTestId('template-modal-dialog')).toBeTruthy();
    expect(nameInput().value).toBe('Draft Name');
    expect(descriptionInput().value).toBe('Draft description');
    expect(getCodeEditorView('template-modal-code-editor').state.doc.toString()).toBe(
      'decision: stop',
    );
    expect(
      (screen.getByTestId('template-modal-save-btn') as HTMLButtonElement)
        .disabled,
    ).toBe(false);
    view.unmount();
  });

  it('keeps the name error inside the name field wrapper', async () => {
    checkTemplateMock.mockResolvedValue(cleanResult());
    const view = await renderModal();
    await setName('PRESS');
    await fireEvent.click(screen.getByTestId('template-modal-save-btn'));

    const nameField = screen.getByTestId('template-modal-name-field');
    expect(
      within(nameField).getByTestId('template-modal-name-input'),
    ).toBeTruthy();
    expect(
      within(nameField).getByTestId('template-modal-name-error').textContent?.trim(),
    ).toBe(labels.nameErrors.duplicate);
    const groupField = screen.getByTestId('template-modal-group-field');
    expect(
      within(groupField).getByTestId('template-modal-group-play'),
    ).toBeTruthy();
    const descriptionField = screen.getByTestId(
      'template-modal-description-field',
    );
    expect(
      within(descriptionField).getByTestId(
        'template-modal-description-input',
      ),
    ).toBeTruthy();
    expect(screen.getByTestId('template-modal-fields')).toBeTruthy();
    view.unmount();
  });

  it('keeps the diagnostics drawer open and clears stale results when code or description changes', async () => {
    const errorResult: CheckTemplateResult = {
      errors: [diagnostic('error', 1, 'error at 1:1: boom')],
      warnings: [],
    };
    checkTemplateMock.mockResolvedValue(errorResult);
    const view = await renderModal();
    await setName('New Template');
    await setCodeEditorValue('template-modal-code-editor', 'decision: bogus');
    await fireEvent.click(screen.getByTestId('template-modal-check-btn'));
    await waitFor(() => {
      expect(
        screen
          .getByTestId('template-modal-diagnostics')
          .getAttribute('data-open'),
      ).toBe('true');
    });
    expect(
      screen.getByTestId('template-modal-diagnostic-error').textContent?.trim(),
    ).toBe('стр. 1: error at 1:1: boom');

    await setDescription('changed description');
    expect(
      screen
        .getByTestId('template-modal-diagnostics')
        .getAttribute('data-open'),
    ).toBe('true');
    expect(
      screen.queryByTestId('template-modal-diagnostic-error'),
    ).toBeNull();

    await fireEvent.click(screen.getByTestId('template-modal-check-btn'));
    await waitFor(() => {
      expect(
        screen.getByTestId('template-modal-diagnostic-error').textContent?.trim(),
      ).toBe('стр. 1: error at 1:1: boom');
    });
    await setCodeEditorValue(
      'template-modal-code-editor',
      'decision: changed',
    );
    expect(
      screen
        .getByTestId('template-modal-diagnostics')
        .getAttribute('data-open'),
    ).toBe('true');
    expect(
      screen.queryByTestId('template-modal-diagnostic-error'),
    ).toBeNull();
    view.unmount();
  });

  it('preserves the code check result when name or group changes', async () => {
    checkTemplateMock.mockResolvedValue({
      errors: [diagnostic('error', 0, 'error at 0:0: bad prefix', 0)],
      warnings: [],
    });
    const view = await renderModal();
    await setName('New Template');
    await setCodeEditorValue('template-modal-code-editor', 'decision: stop');
    await fireEvent.click(screen.getByTestId('template-modal-check-btn'));
    await waitFor(() => {
      expect(
        screen
          .getByTestId('template-modal-diagnostics')
          .getAttribute('data-open'),
      ).toBe('true');
    });

    await setName('Renamed Template');
    expect(
      screen
        .getByTestId('template-modal-diagnostics')
        .getAttribute('data-open'),
    ).toBe('true');
    expect(
      screen.getByTestId('template-modal-diagnostic-error').textContent?.trim(),
    ).toBe('описание: error at 0:0: bad prefix');

    await fireEvent.click(screen.getByTestId('template-modal-group-setpiece'));
    expect(
      screen
        .getByTestId('template-modal-diagnostics')
        .getAttribute('data-open'),
    ).toBe('true');
    expect(
      screen.getByTestId('template-modal-diagnostic-error').textContent?.trim(),
    ).toBe('описание: error at 0:0: bad prefix');
    view.unmount();
  });
});
