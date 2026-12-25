import { HighlightStyle } from '@codemirror/language';
import { EditorView } from '@codemirror/view';
import { tags } from '@lezer/highlight';

export const footballScriptHighlightStyle = HighlightStyle.define([
  { tag: tags.keyword, color: '#86c79a', fontWeight: '600' },
  { tag: tags.typeName, color: '#58b889', fontWeight: '600' },
  { tag: tags.function(tags.variableName), color: '#58b889' },
  { tag: tags.propertyName, color: '#58b889' },
  { tag: tags.atom, color: '#a9c978' },
  { tag: tags.string, color: '#a9c978' },
  { tag: tags.number, color: '#a9c978' },
  { tag: tags.bool, color: '#a9c978' },
  { tag: tags.lineComment, color: '#526b5c', fontStyle: 'italic' },
  { tag: tags.operator, color: '#b3c7ba' },
  { tag: tags.punctuation, color: '#b3c7ba' },
  { tag: tags.bracket, color: '#b3c7ba' },
  { tag: tags.variableName, color: '#b3c7ba' },
]);

export const footballScriptEditorTheme = EditorView.theme(
  {
    '&': {
      height: '100%',
      color: '#b3c7ba',
      backgroundColor: '#080d0b',
      fontSize: '13px',
    },
    '&.cm-focused': {
      outline: 'none',
    },
    '.cm-scroller': {
      fontFamily: 'var(--font-mono)',
      lineHeight: '1.55',
      overflow: 'auto',
      userSelect: 'text',
    },
    '.cm-content': {
      padding: '10px 0',
      caretColor: '#86c79a',
    },
    '.cm-line': {
      padding: '0 14px 0 8px',
    },
    '.cm-gutters': {
      backgroundColor: '#080d0b',
      color: '#526b5c',
      border: 'none',
      borderRight: '1px solid var(--hairline)',
    },
    '.cm-lineNumbers .cm-gutterElement': {
      padding: '0 8px 0 10px',
      minWidth: '32px',
    },
    '.cm-activeLine': {
      backgroundColor: 'rgba(134, 199, 154, 0.045)',
    },
    '.cm-activeLineGutter': {
      backgroundColor: 'rgba(134, 199, 154, 0.055)',
      color: '#86c79a',
    },
    '.cm-cursor, .cm-dropCursor': {
      borderLeftColor: '#86c79a',
    },
    '&.cm-focused .cm-selectionBackground, .cm-selectionBackground, .cm-content ::selection':
      {
        backgroundColor: 'rgba(88, 184, 137, 0.18)',
      },
    '.cm-matchingBracket': {
      backgroundColor: 'var(--ide-accent-soft)',
      outline: '1px solid var(--ide-accent-border)',
      borderRadius: '2px',
    },
    '.cm-nonmatchingBracket': {
      backgroundColor: 'var(--status-err-bg)',
      outline: '1px solid var(--status-err)',
      borderRadius: '2px',
    },
  },
  { dark: true },
);
