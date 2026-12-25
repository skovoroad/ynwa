<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { EditorState } from '@codemirror/state';
  import {
    EditorView,
    highlightActiveLine,
    highlightActiveLineGutter,
    keymap,
    lineNumbers,
  } from '@codemirror/view';
  import {
    defaultKeymap,
    history,
    historyKeymap,
    indentWithTab,
  } from '@codemirror/commands';
  import {
    bracketMatching,
    indentUnit,
    syntaxHighlighting,
  } from '@codemirror/language';
  import { footballScriptLanguage } from '../editor/footballScriptLanguage';
  import {
    footballScriptEditorTheme,
    footballScriptHighlightStyle,
  } from '../editor/footballScriptTheme';

  interface Props {
    value: string;
    resetKey: string;
    testId: string;
    variant: 'handler' | 'preamble';
    onChange: (value: string) => void;
  }

  let { value, resetKey, testId, variant, onChange }: Props = $props();

  let hostEl = $state<HTMLDivElement | undefined>(undefined);
  let view = $state.raw<EditorView | null>(null);
  let activeResetKey = '';
  let syncingExternal = false;

  function createExtensions() {
    return [
      lineNumbers(),
      history(),
      keymap.of([...defaultKeymap, ...historyKeymap, indentWithTab]),
      indentUnit.of('    '),
      bracketMatching(),
      highlightActiveLine(),
      highlightActiveLineGutter(),
      footballScriptLanguage,
      syntaxHighlighting(footballScriptHighlightStyle),
      footballScriptEditorTheme,
      EditorView.updateListener.of((update) => {
        if (update.docChanged && !syncingExternal) {
          onChange(update.state.doc.toString());
        }
      }),
    ];
  }

  function createState(doc: string): EditorState {
    return EditorState.create({
      doc,
      extensions: createExtensions(),
    });
  }

  function synchronizeExternalValue(nextValue: string) {
    if (!view) {
      return;
    }
    syncingExternal = true;
    try {
      view.dispatch({
        changes: {
          from: 0,
          to: view.state.doc.length,
          insert: nextValue,
        },
      });
    } finally {
      syncingExternal = false;
    }
  }

  onMount(() => {
    if (!hostEl) {
      return;
    }
    activeResetKey = resetKey;
    view = new EditorView({
      state: createState(value),
      parent: hostEl,
    });
  });

  $effect(() => {
    const nextValue = value;
    const nextResetKey = resetKey;
    const currentView = view;
    if (!currentView) {
      return;
    }
    if (nextResetKey !== activeResetKey) {
      activeResetKey = nextResetKey;
      // TODO: cache EditorState per (playerNumber, handlerId) to preserve undo history across player switches.
      syncingExternal = true;
      try {
        currentView.setState(createState(nextValue));
      } finally {
        syncingExternal = false;
      }
      return;
    }
    if (nextValue !== currentView.state.doc.toString()) {
      synchronizeExternalValue(nextValue);
    }
  });

  onDestroy(() => {
    view?.destroy();
    view = null;
  });
</script>

<div
  class="football-script-editor"
  class:football-script-editor-handler={variant === 'handler'}
  class:football-script-editor-preamble={variant === 'preamble'}
  data-testid={testId}
  bind:this={hostEl}
></div>
