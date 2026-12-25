import { screen } from '@testing-library/svelte';
import { EditorView } from '@codemirror/view';

export function isCodeMirrorMounted(testId: string): boolean {
  const wrapper = screen.getByTestId(testId);
  return (
    wrapper.querySelector('.cm-editor') !== null &&
    wrapper.querySelector('.cm-content[contenteditable="true"]') !== null &&
    wrapper.querySelector('.cm-lineNumbers') !== null
  );
}

export function getCodeEditorView(testId: string): EditorView {
  const wrapper = screen.getByTestId(testId);
  const content = wrapper.querySelector<HTMLElement>('.cm-content');
  if (!content) {
    throw new Error(`CodeMirror content is missing for ${testId}`);
  }
  const view = EditorView.findFromDOM(content);
  if (!view) {
    throw new Error(`CodeMirror view is missing for ${testId}`);
  }
  return view;
}

export function getCodeEditorValue(testId: string): string {
  return getCodeEditorView(testId).state.doc.toString();
}

export function setCodeEditorValue(testId: string, value: string): void {
  const view = getCodeEditorView(testId);
  view.dispatch({
    changes: { from: 0, to: view.state.doc.length, insert: value },
    userEvent: 'input.type',
  });
}
