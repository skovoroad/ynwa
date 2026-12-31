<script lang="ts">
  import type {
    CheckTaskCodeResult,
    CodeDiagnostic,
    HandlerId,
    Task,
    TaskGroup,
    TaskTemplate,
  } from '../api/types';
  import { checkTaskCode } from '../api/simulation';
  import { messages } from '../i18n';
  import {
    applyTemplateSelection,
    expandTemplateSource,
    filterTemplatesForModal,
    findTemplate,
    parseDescription,
  } from '../editor/tasksModel';
  import FootballScriptEditor from './FootballScriptEditor.svelte';
  import HelpInspectorSections from './HelpInspectorSections.svelte';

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

  let {
    open,
    playerNumber,
    handlerId,
    slotGroup,
    currentTask,
    templates,
    onApply,
    onClose,
    onCheckError,
  }: Props = $props();

  const labels = messages.editor.taskPicker;
  const FILTERS: Array<[TaskGroup | 'all', string]> = [
    ['play', labels.filterPlay],
    ['setpiece', labels.filterSetPiece],
    ['all', labels.filterAll],
  ];

  let activeTab = $state<'template' | 'code'>('template');
  let filter = $state<TaskGroup | 'all'>('play');
  let selectedTemplateId = $state<string | null>(null);
  let descriptionOpen = $state(true);
  let codePreviewOpen = $state(false);
  let codeDraft = $state('');
  let diagnosticsOpen = $state(false);
  let checkResult = $state.raw<CheckTaskCodeResult | null>(null);
  let checkState = $state<'idle' | 'checking' | 'ok' | 'error'>('idle');
  let initializedKey: string | null = null;
  let checkSeq = 0;

  let currentTemplateId = $derived(
    currentTask.kind === 'template' ? currentTask.template_id : null,
  );
  let visibleTemplates = $derived(
    filterTemplatesForModal(templates, filter, currentTemplateId),
  );
  let selectedTemplate = $derived(
    selectedTemplateId === null
      ? undefined
      : findTemplate(templates, selectedTemplateId),
  );
  let currentTemplate = $derived(
    currentTask.kind === 'template'
      ? findTemplate(templates, currentTask.template_id)
      : undefined,
  );
  let canCopyCurrentTemplate = $derived(
    currentTask.kind === 'template' && currentTemplate !== undefined,
  );
  let descriptionParts = $derived(
    selectedTemplate ? parseDescription(selectedTemplate.description) : [],
  );
  let checkStatusSymbol = $derived(
    checkState === 'ok' ? '✓' : checkState === 'error' ? '!' : '•',
  );
  let checking = $derived(checkState === 'checking');

  $effect(() => {
    const isOpen = open;
    const slotKey = `${playerNumber}:${handlerId}`;
    if (!isOpen) {
      initializedKey = null;
      checkSeq += 1;
      return;
    }
    if (initializedKey === slotKey) {
      return;
    }
    initializedKey = slotKey;
    checkSeq += 1;
    activeTab = currentTask.kind === 'code' ? 'code' : 'template';
    filter = slotGroup;
    selectedTemplateId =
      currentTask.kind === 'template' ? currentTask.template_id : null;
    descriptionOpen = true;
    codePreviewOpen = false;
    codeDraft = currentTask.kind === 'code' ? currentTask.code : '';
    diagnosticsOpen = false;
    checkResult = null;
    checkState = 'idle';
  });

  function isCurrentTemplate(templateId: string): boolean {
    return currentTemplateId === templateId;
  }

  function setTab(tab: 'template' | 'code') {
    activeTab = tab;
    checkSeq += 1;
    checkState = 'idle';
    checkResult = null;
  }

  function handleCopyTemplate() {
    if (currentTask.kind !== 'template' || !currentTemplate) {
      return;
    }
    checkSeq += 1;
    codeDraft = expandTemplateSource(currentTemplate, currentTask.params);
    checkResult = null;
    checkState = 'idle';
  }

  function handleTemplateConfirm() {
    if (selectedTemplateId === null) {
      return;
    }
    const next = applyTemplateSelection(currentTask, selectedTemplateId);
    if (next !== currentTask) {
      onApply(next);
    }
    handleClose();
  }

  function handleClose() {
    checkSeq += 1;
    onClose();
  }

  function handleCodeChange(value: string) {
    codeDraft = value;
    checkSeq += 1;
    checkResult = null;
    checkState = 'idle';
  }

  function formatDiagnostic(diagnostic: CodeDiagnostic): string {
    return diagnostic.line > 0
      ? `${labels.diagnosticLine(diagnostic.line)}: ${diagnostic.message}`
      : diagnostic.message;
  }

  async function handleCheck() {
    const seq = ++checkSeq;
    checkState = 'checking';
    try {
      const result = await checkTaskCode({
        code: codeDraft,
        player_number: playerNumber,
      });
      if (seq !== checkSeq) {
        return;
      }
      checkResult = result;
      diagnosticsOpen = true;
      checkState = result.errors.length > 0 ? 'error' : 'ok';
    } catch (error) {
      if (seq !== checkSeq) {
        return;
      }
      checkResult = null;
      checkState = 'idle';
      onCheckError?.(error);
    }
  }

  async function handleApply() {
    const seq = ++checkSeq;
    checkState = 'checking';
    try {
      const result = await checkTaskCode({
        code: codeDraft,
        player_number: playerNumber,
      });
      if (seq !== checkSeq) {
        return;
      }
      checkResult = result;
      diagnosticsOpen = true;
      if (result.errors.length > 0) {
        checkState = 'error';
        return;
      }
      checkState = 'ok';
      onApply({ kind: 'code', code: codeDraft });
      handleClose();
    } catch (error) {
      if (seq !== checkSeq) {
        return;
      }
      checkResult = null;
      checkState = 'idle';
      onCheckError?.(error);
    }
  }
</script>

{#if open}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div
    class="modal-backdrop open"
    data-testid="task-picker-backdrop"
    role="presentation"
    onclick={(event) => {
      if (event.target === event.currentTarget) {
        handleClose();
      }
    }}
  >
    <div
      class="dialog-card modal-surface task-picker-dialog"
      data-testid="task-picker-dialog"
      role="dialog"
      aria-modal="true"
      aria-label={labels.title}
    >
      <header class="task-picker-header" data-testid="task-picker-header">
        <h3 class="modal-title">{labels.title}</h3>
        <button
          class="btn-ghost"
          data-testid="task-picker-close-btn"
          type="button"
          onclick={handleClose}
        >
          {labels.close}
        </button>
      </header>

      <div class="task-picker-tabs" role="tablist">
        <button
          class="task-picker-tab-btn"
          class:active={activeTab === 'template'}
          data-testid="task-picker-tab-template"
          type="button"
          role="tab"
          aria-selected={activeTab === 'template'}
          onclick={() => setTab('template')}
        >
          {labels.templateTab}
        </button>
        <button
          class="task-picker-tab-btn"
          class:active={activeTab === 'code'}
          data-testid="task-picker-tab-code"
          type="button"
          role="tab"
          aria-selected={activeTab === 'code'}
          onclick={() => setTab('code')}
        >
          {labels.codeTab}
        </button>
      </div>

      {#if activeTab === 'template'}
        <div
          class="task-picker-template-tab"
          data-testid="task-picker-template-tab"
        >
          <div
            class="task-picker-filter-bar"
            data-testid="task-picker-filter-bar"
            role="group"
          >
            {#each FILTERS as [value, label] (value)}
              <button
                class="task-picker-filter-btn"
                class:active={filter === value}
                data-testid={`task-picker-filter-${value}`}
                type="button"
                aria-pressed={filter === value}
                onclick={() => (filter = value)}
              >
                {label}
              </button>
            {/each}
          </div>

          <div class="task-picker-template-columns">
            <div
              class="task-picker-template-list"
              data-testid="task-picker-template-list"
            >
              {#each visibleTemplates as template (template.id)}
                <button
                  class="task-picker-template-option"
                  class:selected={selectedTemplateId === template.id}
                  data-testid={`task-picker-template-${template.id}`}
                  type="button"
                  aria-pressed={selectedTemplateId === template.id}
                  onclick={() => (selectedTemplateId = template.id)}
                >
                  <span>{template.name}</span>
                  {#if isCurrentTemplate(template.id)}
                    <span
                      class="task-picker-current-badge"
                      data-testid={`task-picker-current-badge-${template.id}`}
                    >
                      {labels.currentBadge}
                    </span>
                  {/if}
                </button>
              {/each}
            </div>

            <div class="task-picker-preview" data-testid="task-picker-preview">
              {#if selectedTemplate}
                <h4
                  class="task-picker-preview-name"
                  data-testid="task-picker-preview-name"
                >
                  {selectedTemplate.name}
                </h4>
                <section
                  class="task-picker-preview-section task-picker-description-section"
                  class:open={descriptionOpen}
                  data-testid="task-picker-description-section"
                >
                  <button
                    class="task-picker-section-toggle"
                    data-testid="task-picker-description-toggle"
                    type="button"
                    aria-expanded={descriptionOpen}
                    onclick={() => (descriptionOpen = !descriptionOpen)}
                  >
                    {descriptionOpen ? '▾' : '▸'} {labels.description}
                  </button>
                  {#if descriptionOpen}
                    <div
                      class="task-picker-description-body"
                      data-testid="task-picker-description-body"
                    >
                      {#each descriptionParts as part, index (index)}
                        {#if part.kind === 'text'}
                          <span>{part.text}</span>
                        {:else if part.kind === 'param'}
                          <code
                            class="task-desc-param"
                            data-testid={`task-picker-description-param-${part.name}`}
                          >{part.name} = {part.defaultValue}</code>
                        {:else}
                          <code class="task-desc-ref">{part.name}</code>
                        {/if}
                      {/each}
                    </div>
                  {/if}
                </section>
                <section
                  class="task-picker-preview-section task-picker-code-section"
                  class:open={codePreviewOpen}
                  data-testid="task-picker-code-section"
                >
                  <button
                    class="task-picker-section-toggle"
                    data-testid="task-picker-code-toggle"
                    type="button"
                    aria-expanded={codePreviewOpen}
                    onclick={() => (codePreviewOpen = !codePreviewOpen)}
                  >
                    {codePreviewOpen ? '▾' : '▸'} {labels.codePreview}
                  </button>
                  {#if codePreviewOpen}
                    <div
                      class="task-picker-code-preview"
                      data-testid="task-picker-code-preview"
                    >
                      <FootballScriptEditor
                        value={selectedTemplate.code}
                        resetKey={`picker-preview:${selectedTemplate.id}`}
                        testId="task-picker-preview-code-editor"
                        readOnly
                        onChange={() => {}}
                      />
                    </div>
                  {/if}
                </section>
              {/if}
            </div>
          </div>

          <div class="task-picker-actions">
            <button
              class="btn-ide-primary"
              data-testid="task-picker-template-apply-btn"
              type="button"
              disabled={selectedTemplateId === null}
              onclick={handleTemplateConfirm}
            >
              {labels.confirmTemplate}
            </button>
            <button
              class="btn-ghost"
              data-testid="task-picker-cancel-btn"
              type="button"
              onclick={handleClose}
            >
              {messages.editor.exitCancel}
            </button>
          </div>
        </div>
      {:else}
        <div class="task-picker-code-tab" data-testid="task-picker-code-tab">
          {#if canCopyCurrentTemplate}
            <div class="task-picker-code-subbar">
              <button
                class="btn-ghost"
                data-testid="task-picker-copy-template-btn"
                type="button"
                onclick={handleCopyTemplate}
              >
                {labels.copyTemplate}
              </button>
            </div>
          {/if}
          <div class="task-picker-code-columns">
            <div class="task-picker-code-editor-wrap" data-testid="task-picker-code-editor-wrap">
              <FootballScriptEditor
                value={codeDraft}
                resetKey={`picker-code:${playerNumber}:${handlerId}`}
                testId="task-picker-code-editor"
                onChange={handleCodeChange}
              />
            </div>
            <aside
              class="task-picker-help"
              data-testid="task-picker-help"
            >
              <HelpInspectorSections />
            </aside>
          </div>

          <div
            class="task-picker-diagnostics"
            data-testid="task-picker-diagnostics"
            data-open={diagnosticsOpen ? 'true' : 'false'}
            data-check-state={checkState}
          >
            <button
              class="task-picker-diagnostics-header"
              data-testid="task-picker-diagnostics-header"
              type="button"
              aria-expanded={diagnosticsOpen}
              onclick={() => (diagnosticsOpen = !diagnosticsOpen)}
            >
              <span>{labels.errorsHeader}</span>
              <span
                class="status-badge"
                data-testid="task-picker-diagnostics-status"
              >
                {checkStatusSymbol}
              </span>
            </button>
            {#if diagnosticsOpen}
              <div
                class="task-picker-diagnostics-body"
                data-testid="task-picker-diagnostics-body"
              >
                {#if !checkResult || (checkResult.errors.length === 0 && checkResult.warnings.length === 0)}
                  <div
                    class="task-picker-clean"
                    data-testid="task-picker-diagnostics-clean"
                  >
                    {labels.cleanStatus}
                  </div>
                {/if}
                {#each checkResult?.errors ?? [] as diagnostic}
                  <div
                    class="task-picker-diagnostic task-picker-diagnostic-error"
                    data-testid="task-picker-diagnostic-error"
                  >
                    {formatDiagnostic(diagnostic)}
                  </div>
                {/each}
                {#each checkResult?.warnings ?? [] as diagnostic}
                  <div
                    class="task-picker-diagnostic task-picker-diagnostic-warning"
                    data-testid="task-picker-diagnostic-warning"
                  >
                    {formatDiagnostic(diagnostic)}
                  </div>
                {/each}
              </div>
            {/if}
          </div>

          <div class="task-picker-actions">
            <button
              class="btn-ide-primary"
              data-testid="task-picker-check-btn"
              type="button"
              disabled={checking}
              onclick={handleCheck}
            >
              {labels.check}
            </button>
            <button
              class="btn-ide-primary"
              data-testid="task-picker-apply-btn"
              type="button"
              disabled={checking}
              onclick={handleApply}
            >
              {labels.apply}
            </button>
          </div>
        </div>
      {/if}
    </div>
  </div>
{/if}
