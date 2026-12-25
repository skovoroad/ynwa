import { render, screen } from '@testing-library/svelte';
import { tick } from 'svelte';
import { describe, expect, it, vi } from 'vitest';
import { EditorView } from '@codemirror/view';
import { undo } from '@codemirror/commands';
import FootballScriptEditor from './FootballScriptEditor.svelte';

interface EditorProps {
  value: string;
  resetKey: string;
  testId: string;
  variant: 'handler' | 'preamble';
  onChange: (value: string) => void;
}

function renderEditor(
  overrides: Partial<EditorProps> = {},
): {
  wrapper: HTMLElement;
  props: EditorProps;
  onChange: ReturnType<typeof vi.fn>;
  rerender: (props: EditorProps) => Promise<void>;
  unmount: () => void;
} {
  const onChange = vi.fn();
  const props: EditorProps = {
    value: 'decision: stop',
    resetKey: 'arsenal:1:i_have_ball',
    testId: 'test-editor',
    variant: 'handler',
    onChange,
    ...overrides,
  };
  const view = render(FootballScriptEditor, props);
  return {
    wrapper: screen.getByTestId(props.testId),
    props,
    onChange,
    rerender: (next: EditorProps) => view.rerender(next),
    unmount: () => view.unmount(),
  };
}

function getView(wrapper: HTMLElement): EditorView {
  const content = wrapper.querySelector<HTMLElement>('.cm-content');
  if (!content) {
    throw new Error('editor content is missing');
  }
  const view = EditorView.findFromDOM(content);
  if (!view) {
    throw new Error('editor view is missing');
  }
  return view;
}

function moveCursorToEnd(view: EditorView) {
  view.dispatch({ selection: { anchor: view.state.doc.length } });
}

function typeText(view: EditorView, text: string) {
  const { from, to } = view.state.selection.main;
  const insert = () =>
    view.state.update({
      changes: { from, to, insert: text },
      selection: { anchor: from + text.length },
      userEvent: 'input.type',
    });
  for (const handler of view.state.facet(EditorView.inputHandler)) {
    if (handler(view, from, to, text, insert)) {
      return;
    }
  }
  view.dispatch(insert());
}

function pressTab(view: EditorView) {
  const event = new KeyboardEvent('keydown', {
    key: 'Tab',
    code: 'Tab',
    keyCode: 9,
    which: 9,
    bubbles: true,
    cancelable: true,
  });
  view.contentDOM.dispatchEvent(event);
}

function lineTexts(wrapper: HTMLElement): string[] {
  return Array.from(wrapper.querySelectorAll('.cm-line')).map(
    (line) => line.textContent ?? '',
  );
}

describe('FootballScriptEditor', () => {
  it('renders initial text, line numbers, and syntax-highlighted token spans', async () => {
    const { wrapper } = renderEditor({
      value: 'let x = 1\nx = A1 # comment',
    });
    await tick();

    const view = getView(wrapper);
    expect(view.state.doc.toString()).toBe('let x = 1\nx = A1 # comment');
    expect(lineTexts(wrapper)).toEqual(['let x = 1', 'x = A1 # comment']);
    expect(wrapper.querySelector('.cm-lineNumbers')).not.toBeNull();
    expect(wrapper.querySelector('.cm-lineNumbers')?.textContent).toContain(
      '1',
    );
    expect(wrapper.querySelector('.cm-lineNumbers')?.textContent).toContain(
      '2',
    );

    const spans = Array.from(
      wrapper.querySelectorAll<HTMLElement>('.cm-line span'),
    );
    const keyword = spans.find((span) => span.textContent === 'let');
    const identifier = spans.find((span) => span.textContent === 'x');
    const gridCell = spans.find((span) => span.textContent === 'A1');
    const comment = spans.find(
      (span) => span.textContent === '# comment',
    );
    expect(keyword).toBeDefined();
    expect(identifier).toBeDefined();
    expect(gridCell).toBeDefined();
    expect(comment).toBeDefined();
    expect(keyword!.className).not.toBe(identifier!.className);
    expect(gridCell!.className).not.toBe(identifier!.className);
    expect(comment!.className).not.toBe(keyword!.className);
  });

  it('highlights the active line and moves the highlight with the cursor', async () => {
    const { wrapper } = renderEditor({
      value: 'first line\nsecond line',
    });
    await tick();
    const view = getView(wrapper);
    view.focus();
    view.dispatch({ selection: { anchor: 0 } });
    await tick();

    const activeLines = () =>
      Array.from(wrapper.querySelectorAll('.cm-line')).map((line) =>
        line.classList.contains('cm-activeLine'),
      );
    const activeGutterNumbers = () =>
      Array.from(
        wrapper.querySelectorAll('.cm-lineNumbers .cm-activeLineGutter'),
      ).map((element) => element.textContent);

    expect(activeLines()).toEqual([true, false]);
    expect(activeGutterNumbers()).toEqual(['1']);

    view.dispatch({ selection: { anchor: view.state.doc.toString().indexOf('second') } });
    await tick();

    expect(activeLines()).toEqual([false, true]);
    expect(activeGutterNumbers()).toEqual(['2']);
  });

  it.each([
    ['()', ['(', ')']],
    ['[]', ['[', ']']],
  ] as const)(
    'highlights matching brackets for %j',
    async (source, expectedBrackets) => {
      const { wrapper } = renderEditor({ value: source });
      await tick();
      const view = getView(wrapper);
      view.focus();
      view.dispatch({ selection: { anchor: 1 } });
      await tick();

      const matches = Array.from(
        wrapper.querySelectorAll<HTMLElement>('.cm-matchingBracket'),
      ).map((element) => element.textContent);
      expect(matches).toEqual(expectedBrackets);
    },
  );

  it('does not emit Unknown highlighting tag warnings for unrecognized characters', async () => {
    const warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
    try {
      renderEditor({ value: '! ; @ /' });
      await tick();
      const unknownTagWarnings = warn.mock.calls.filter((args) =>
        args.some((arg) => String(arg).includes('Unknown highlighting tag')),
      );
      expect(unknownTagWarnings).toEqual([]);
    } finally {
      warn.mockRestore();
    }
  });

  it('emits onChange on user document edits and syncs external value updates without spurious onChange', async () => {
    const { props, wrapper, onChange, rerender } = renderEditor({
      value: 'decision: stop',
    });
    await tick();
    const view = getView(wrapper);
    moveCursorToEnd(view);
    typeText(view, ' now');
    expect(onChange).toHaveBeenCalledTimes(1);
    expect(onChange).toHaveBeenLastCalledWith('decision: stop now');

    await rerender({ ...props, value: 'decision: shoot_to_goal' });
    await tick();
    expect(onChange).toHaveBeenCalledTimes(1);
    expect(view.state.doc.toString()).toBe('decision: shoot_to_goal');
    expect(lineTexts(wrapper)).toEqual(['decision: shoot_to_goal']);
  });

  it('updates the document and DOM when external value changes while keeping onChange silent', async () => {
    const { props, wrapper, onChange, rerender } = renderEditor({
      value: 'let attack_speed = 2',
      variant: 'preamble',
      resetKey: 'arsenal:preamble',
    });
    await tick();
    const view = getView(wrapper);

    await rerender({ ...props, value: 'let attack_speed = 3\nlet y = 4' });
    await tick();

    expect(onChange).not.toHaveBeenCalled();
    expect(view.state.doc.toString()).toBe(
      'let attack_speed = 3\nlet y = 4',
    );
    expect(lineTexts(wrapper)).toEqual([
      'let attack_speed = 3',
      'let y = 4',
    ]);
  });

  it('inserts four spaces when Tab is pressed', async () => {
    const { wrapper, onChange } = renderEditor({ value: '' });
    await tick();
    const view = getView(wrapper);
    view.focus();

    pressTab(view);

    expect(view.state.doc.toString()).toBe('    ');
    expect(onChange).toHaveBeenCalledWith('    ');
  });

  it.each(['(', '[', '"'])(
    'does not auto-insert a closing character when typing %s',
    async (char) => {
      const { wrapper, onChange } = renderEditor({ value: '' });
      await tick();
      const view = getView(wrapper);

      typeText(view, char);

      expect(view.state.doc.toString()).toBe(char);
      expect(onChange).toHaveBeenLastCalledWith(char);
    },
  );

  it('supports undo within the same editor state', async () => {
    const { wrapper } = renderEditor({ value: 'decision: stop' });
    await tick();
    const view = getView(wrapper);
    moveCursorToEnd(view);
    typeText(view, '!');
    expect(view.state.doc.toString()).toBe('decision: stop!');

    expect(undo(view)).toBe(true);
    expect(view.state.doc.toString()).toBe('decision: stop');
  });

  it('resets undo history even when resetKey changes with identical source text', async () => {
    const { props, wrapper, rerender } = renderEditor({
      value: 'decision: stop',
      resetKey: 'arsenal:1:i_have_ball',
    });
    await tick();
    const view = getView(wrapper);
    moveCursorToEnd(view);
    typeText(view, '!');

    await rerender({
      ...props,
      value: 'decision: stop!',
      resetKey: 'arsenal:9:i_have_ball',
    });
    await tick();

    expect(view.state.doc.toString()).toBe('decision: stop!');
    expect(undo(view)).toBe(false);
    expect(view.state.doc.toString()).toBe('decision: stop!');
  });

  it('resets undo history when resetKey changes without leaking edits across keys', async () => {
    const { props, wrapper, onChange, rerender } = renderEditor({
      value: 'decision: stop',
      resetKey: 'arsenal:1:i_have_ball',
    });
    await tick();
    const view = getView(wrapper);
    moveCursorToEnd(view);
    typeText(view, '!');
    expect(view.state.doc.toString()).toBe('decision: stop!');
    expect(onChange).toHaveBeenCalledTimes(1);

    await rerender({
      ...props,
      value: 'decision: defend',
      resetKey: 'arsenal:9:i_have_ball',
    });
    await tick();

    expect(view.state.doc.toString()).toBe('decision: defend');
    expect(onChange).toHaveBeenCalledTimes(1);
    expect(undo(view)).toBe(false);
    expect(view.state.doc.toString()).toBe('decision: defend');
  });

  it('tears down the CodeMirror view cleanly on unmount', async () => {
    const { wrapper, unmount } = renderEditor();
    await tick();
    const view = getView(wrapper);
    expect(view.dom.isConnected).toBe(true);

    unmount();

    expect(screen.queryByTestId('test-editor')).toBeNull();
    expect(view.dom.isConnected).toBe(false);
  });
});
