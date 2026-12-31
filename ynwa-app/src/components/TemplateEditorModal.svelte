<script lang="ts">
  import type {
    CheckTemplateResult,
    CodeDiagnostic,
    TaskGroup,
    TaskTemplate,
  } from '../api/types';
  import { checkTemplate, saveTemplate } from '../api/templates';
  import { messages } from '../i18n';
  import {
    validateTemplateName,
    type TemplateNameError,
  } from '../editor/tasksModel';
  import FootballScriptEditor from './FootballScriptEditor.svelte';
  import HelpInspectorSections from './HelpInspectorSections.svelte';

  interface Props {
    open: boolean;
    template?: TaskTemplate | null;
    templates: readonly TaskTemplate[];
    onSaved: (template: TaskTemplate) => void;
    onClose: () => void;
    onApiError?: (kind: 'check' | 'save', error: unknown) => void;
  }

  let {
    open,
    template,
    templates,
    onSaved,
    onClose,
    onApiError,
  }: Props = $props();

  const labels = messages.editor.templateModal;

  let name = $state('');
  let group = $state<TaskGroup>('play');
  let description = $state('');
  let code = $state('');
  let nameError = $state<TemplateNameError | null>(null);
  let diagnosticsOpen = $state(false);
  let checkResult = $state.raw<CheckTemplateResult | null>(null);
  let checkState = $state<'idle' | 'checking' | 'ok' | 'error'>('idle');
  let busy = $state(false);
  let initializedKey: string | null = null;
  let requestSeq = 0;

  let title = $derived(template ? labels.editTitle : labels.createTitle);
  let statusSymbol = $derived(
    checkState === 'ok' ? '✓' : checkState === 'error' ? '!' : '•',
  );

  $effect(() => {
    const isOpen = open;
    const key = template ? `edit:${template.id}` : 'create';
    if (!isOpen) {
      initializedKey = null;
      requestSeq += 1;
      busy = false;
      return;
    }
    if (initializedKey === key) {
      return;
    }
    initializedKey = key;
    requestSeq += 1;
    busy = false;
    name = template?.name ?? '';
    group = template?.group ?? 'play';
    description = template?.description ?? '';
    code = template?.code ?? '';
    nameError = null;
    diagnosticsOpen = false;
    checkResult = null;
    checkState = 'idle';
  });

  function invalidateRequests() {
    requestSeq += 1;
    busy = false;
  }

  function invalidateCodeCheck() {
    invalidateRequests();
    checkResult = null;
    checkState = 'idle';
  }

  function handleNameInput(value: string) {
    name = value;
    invalidateRequests();
    if (nameError !== null) {
      nameError = validateTemplateName(value, templates, template?.id);
    }
  }

  function handleDescriptionInput(value: string) {
    description = value;
    invalidateCodeCheck();
  }

  function handleGroupChange(value: TaskGroup) {
    group = value;
    invalidateRequests();
  }

  function handleCodeChange(value: string) {
    code = value;
    invalidateCodeCheck();
  }

  function formatDiagnostic(diagnostic: CodeDiagnostic): string {
    return diagnostic.line > 0
      ? `${labels.diagnosticLine(diagnostic.line)}: ${diagnostic.message}`
      : `${labels.descriptionPrefix}: ${diagnostic.message}`;
  }

  function handleClose() {
    requestSeq += 1;
    busy = false;
    onClose();
  }

  async function handleCheck() {
    const seq = ++requestSeq;
    busy = true;
    checkState = 'checking';
    try {
      const result = await checkTemplate({ description, code });
      if (seq !== requestSeq) {
        return;
      }
      checkResult = result;
      diagnosticsOpen = true;
      checkState = result.errors.length > 0 ? 'error' : 'ok';
      busy = false;
    } catch (error) {
      if (seq !== requestSeq) {
        return;
      }
      checkResult = null;
      checkState = 'idle';
      busy = false;
      onApiError?.('check', error);
    }
  }

  async function handleSave() {
    const validation = validateTemplateName(name, templates, template?.id);
    nameError = validation;
    if (validation) {
      return;
    }
    const seq = ++requestSeq;
    busy = true;
    checkState = 'checking';
    let stage: 'check' | 'save' = 'check';
    try {
      const result = await checkTemplate({ description, code });
      if (seq !== requestSeq) {
        return;
      }
      checkResult = result;
      diagnosticsOpen = true;
      if (result.errors.length > 0) {
        checkState = 'error';
        busy = false;
        return;
      }
      checkState = 'ok';
      stage = 'save';
      const saved = await saveTemplate({
        id: template?.id ?? null,
        name: name.trim(),
        group,
        description: description.trim(),
        code,
      });
      if (seq !== requestSeq) {
        return;
      }
      busy = false;
      onSaved(saved);
      handleClose();
    } catch (error) {
      if (seq !== requestSeq) {
        return;
      }
      checkResult = null;
      checkState = 'idle';
      busy = false;
      onApiError?.(stage, error);
    }
  }
</script>

{#if open}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div
    class="modal-backdrop open"
    data-testid="template-modal-backdrop"
    role="presentation"
    onclick={(event) => {
      if (event.target === event.currentTarget) {
        handleClose();
      }
    }}
  >
    <div
      class="dialog-card modal-surface template-modal-dialog"
      data-testid="template-modal-dialog"
      role="dialog"
      aria-modal="true"
      aria-label={title}
    >
      <header class="template-modal-header" data-testid="template-modal-header">
        <h3 class="modal-title" data-testid="template-modal-title">{title}</h3>
        <button
          class="btn-ghost"
          data-testid="template-modal-close-btn"
          type="button"
          onclick={handleClose}
        >
          {labels.close}
        </button>
      </header>

      <div class="template-modal-body">
        <div class="template-modal-fields" data-testid="template-modal-fields">
          <div class="template-modal-field" data-testid="template-modal-name-field">
            <label
              class="template-modal-label"
              for="template-modal-name-input"
            >
              {labels.name}
            </label>
            <input
              id="template-modal-name-input"
              class="template-modal-input"
              data-testid="template-modal-name-input"
              aria-label={labels.name}
              placeholder={labels.namePlaceholder}
              value={name}
              oninput={(event) =>
                handleNameInput((event.currentTarget as HTMLInputElement).value)}
            />
            {#if nameError}
              <div
                class="template-modal-name-error"
                data-testid="template-modal-name-error"
                role="alert"
              >
                {labels.nameErrors[nameError]}
              </div>
            {/if}
          </div>

          <div
            class="template-modal-field"
            data-testid="template-modal-group-field"
          >
            <span class="template-modal-label">{labels.group}</span>
            <div class="template-modal-group-toggle" role="group">
              <button
                class="task-picker-filter-btn"
                class:active={group === 'play'}
                data-testid="template-modal-group-play"
                type="button"
                aria-pressed={group === 'play'}
                onclick={() => handleGroupChange('play')}
              >
                {labels.groupPlay}
              </button>
              <button
                class="task-picker-filter-btn"
                class:active={group === 'setpiece'}
                data-testid="template-modal-group-setpiece"
                type="button"
                aria-pressed={group === 'setpiece'}
                onclick={() => handleGroupChange('setpiece')}
              >
                {labels.groupSetPiece}
              </button>
            </div>
          </div>

          <div
            class="template-modal-field template-modal-field-full"
            data-testid="template-modal-description-field"
          >
            <label
              class="template-modal-label"
              for="template-modal-description-input"
            >
              {labels.description}
            </label>
            <textarea
              id="template-modal-description-input"
              class="template-modal-input template-modal-description"
              data-testid="template-modal-description-input"
              aria-label={labels.description}
              placeholder={labels.descriptionPlaceholder}
              value={description}
              oninput={(event) =>
                handleDescriptionInput(
                  (event.currentTarget as HTMLTextAreaElement).value,
                )}
            ></textarea>
          </div>
        </div>

        <div class="template-modal-code-columns">
          <div class="template-modal-code-editor-wrap">
            <FootballScriptEditor
              value={code}
              resetKey={`template-modal:${template?.id ?? 'create'}`}
              testId="template-modal-code-editor"
              onChange={handleCodeChange}
            />
          </div>
          <aside class="template-modal-help" data-testid="template-modal-help">
            <HelpInspectorSections />
          </aside>
        </div>
      </div>

      <div
        class="template-modal-diagnostics"
        data-testid="template-modal-diagnostics"
        data-open={diagnosticsOpen ? 'true' : 'false'}
        data-check-state={checkState}
      >
        <button
          class="template-modal-diagnostics-header"
          data-testid="template-modal-diagnostics-header"
          type="button"
          aria-expanded={diagnosticsOpen}
          onclick={() => (diagnosticsOpen = !diagnosticsOpen)}
        >
          <span>{labels.diagnosticsHeader}</span>
          <span
            class="status-badge"
            data-testid="template-modal-diagnostics-status"
          >
            {statusSymbol}
          </span>
        </button>
        {#if diagnosticsOpen}
          <div
            class="template-modal-diagnostics-body"
            data-testid="template-modal-diagnostics-body"
          >
            {#if !checkResult || (checkResult.errors.length === 0 && checkResult.warnings.length === 0)}
              <div
                class="template-modal-clean"
                data-testid="template-modal-diagnostics-clean"
              >
                {labels.cleanStatus}
              </div>
            {/if}
            {#each checkResult?.errors ?? [] as diagnostic}
              <div
                class="task-picker-diagnostic task-picker-diagnostic-error"
                data-testid="template-modal-diagnostic-error"
              >
                {formatDiagnostic(diagnostic)}
              </div>
            {/each}
            {#each checkResult?.warnings ?? [] as diagnostic}
              <div
                class="task-picker-diagnostic task-picker-diagnostic-warning"
                data-testid="template-modal-diagnostic-warning"
              >
                {formatDiagnostic(diagnostic)}
              </div>
            {/each}
          </div>
        {/if}
      </div>

      <div class="template-modal-actions">
        <button
          class="btn-ghost"
          data-testid="template-modal-cancel-btn"
          type="button"
          onclick={handleClose}
        >
          {labels.cancel}
        </button>
        <button
          class="btn-ide-primary"
          data-testid="template-modal-check-btn"
          type="button"
          disabled={busy}
          onclick={handleCheck}
        >
          {labels.check}
        </button>
        <button
          class="btn-ide-primary"
          data-testid="template-modal-save-btn"
          type="button"
          disabled={busy}
          onclick={handleSave}
        >
          {labels.save}
        </button>
      </div>
    </div>
  </div>
{/if}
