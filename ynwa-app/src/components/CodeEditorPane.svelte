<script lang="ts">
  import { onDestroy } from 'svelte';
  import type { CheckTeamResult, HandlerId, TeamDetails } from '../api/types';
  import { messages } from '../i18n';
  import {
    HANDLERS,
    formatDiagnosticText,
    getErrorHandlersForPlayer,
    getHandlerPreview,
    updatePlayerHandler,
    updateTeamPreamble,
    type DiagnosticLabels,
  } from '../editor/codeModel';
  import {
    ERRORS_PANE_DEFAULT_HEIGHT,
    clampErrorsPaneHeight,
  } from '../editor/layout';
  import type { CheckButtonState } from '../editor/session';

  interface Props {
    team: TeamDetails;
    selectedPlayerNumber: number;
    diagnostics: CheckTeamResult | null;
    checkState: CheckButtonState;
    onCodeChange: (team: TeamDetails) => void;
  }

  let {
    team,
    selectedPlayerNumber,
    diagnostics,
    checkState,
    onCodeChange,
  }: Props = $props();

  const labels = messages.editor.code;
  const diagnosticLabels: DiagnosticLabels = {
    preamble: labels.diagnostic.preamble,
    line: labels.diagnostic.line,
    player: labels.diagnostic.player,
    handlers: labels.handlers,
  };

  let activeTab = $state<'play' | 'setpiece' | 'preamble'>('play');
  let openHandlers = $state<HandlerId[]>(
    HANDLERS.map((handler) => handler.id),
  );
  let errorsOpen = $state(false);
  let errorsHeight = $state(ERRORS_PANE_DEFAULT_HEIGHT);
  let paneEl = $state<HTMLElement | undefined>(undefined);
  let lastDiagnostics: CheckTeamResult | null = null;
  let errorsDrag: {
    startY: number;
    startHeight: number;
    centerHeight: number;
  } | null = null;

  let player = $derived(
    team.players.find((candidate) => candidate.number === selectedPlayerNumber),
  );
  let visibleHandlers = $derived(
    activeTab === 'preamble'
      ? []
      : HANDLERS.filter((handler) => handler.group === activeTab),
  );
  let errorHandlers = $derived(
    getErrorHandlersForPlayer(diagnostics, selectedPlayerNumber),
  );
  let playerPill = $derived(
    `#${String(selectedPlayerNumber).padStart(2, '0')}`,
  );
  let errorsStatus = $derived(
    checkState === 'ok' ? '✓' : checkState === 'error' ? '!' : '•',
  );

  $effect(() => {
    const current = diagnostics;
    if (current === lastDiagnostics) {
      return;
    }
    lastDiagnostics = current;
    if (current && current.errors.length > 0) {
      errorsOpen = true;
    }
  });

  function handlerSource(handlerId: HandlerId): string {
    return player?.handlers[handlerId] ?? '';
  }

  function toggleHandler(handlerId: HandlerId) {
    openHandlers = openHandlers.includes(handlerId)
      ? openHandlers.filter((id) => id !== handlerId)
      : [...openHandlers, handlerId];
  }

  function handleHandlerInput(handlerId: HandlerId, event: Event) {
    const target = event.currentTarget as HTMLTextAreaElement;
    onCodeChange(
      updatePlayerHandler(
        team,
        selectedPlayerNumber,
        handlerId,
        target.value,
      ),
    );
  }

  function handlePreambleInput(event: Event) {
    const target = event.currentTarget as HTMLTextAreaElement;
    onCodeChange(updateTeamPreamble(team, target.value));
  }

  function toggleErrors() {
    errorsOpen = !errorsOpen;
  }

  function handleErrorsPointerMove(event: PointerEvent) {
    if (!errorsDrag) {
      return;
    }
    const delta = event.clientY - errorsDrag.startY;
    errorsHeight = clampErrorsPaneHeight(
      errorsDrag.centerHeight,
      errorsDrag.startHeight - delta,
    );
  }

  function stopErrorsDrag() {
    window.removeEventListener('pointermove', handleErrorsPointerMove);
    window.removeEventListener('pointerup', stopErrorsDrag);
    window.removeEventListener('pointercancel', stopErrorsDrag);
    errorsDrag = null;
  }

  function beginErrorsDrag(event: PointerEvent) {
    if (!errorsOpen) {
      return;
    }
    event.preventDefault();
    const centerHeight = paneEl?.getBoundingClientRect().height ?? 0;
    errorsDrag = {
      startY: event.clientY,
      startHeight: errorsHeight,
      centerHeight,
    };
    window.addEventListener('pointermove', handleErrorsPointerMove);
    window.addEventListener('pointerup', stopErrorsDrag);
    window.addEventListener('pointercancel', stopErrorsDrag);
  }

  onDestroy(stopErrorsDrag);
</script>

<div class="code-editor-pane" data-testid="code-editor-pane" bind:this={paneEl}>
  <div class="right-tabbar" data-testid="code-tabbar">
    <div class="right-tablist" role="tablist">
      <button
        class="right-tab-btn"
        class:active={activeTab === 'play'}
        data-testid="code-tab-play"
        type="button"
        role="tab"
        aria-selected={activeTab === 'play'}
        onclick={() => (activeTab = 'play')}
      >
        {labels.playTab}
      </button>
      <button
        class="right-tab-btn"
        class:active={activeTab === 'setpiece'}
        data-testid="code-tab-setpiece"
        type="button"
        role="tab"
        aria-selected={activeTab === 'setpiece'}
        onclick={() => (activeTab = 'setpiece')}
      >
        {labels.setPiecesTab}
      </button>
      <button
        class="right-tab-btn"
        class:active={activeTab === 'preamble'}
        data-testid="code-tab-preamble"
        type="button"
        role="tab"
        aria-selected={activeTab === 'preamble'}
        onclick={() => (activeTab = 'preamble')}
      >
        {labels.preambleTab}
      </button>
    </div>
    {#if activeTab !== 'preamble'}
      <span class="tab-player-pill" data-testid="code-player-pill">
        {playerPill}
      </span>
    {/if}
  </div>

  {#if activeTab !== 'preamble'}
    <div
      class="handler-accordion"
      data-testid="handler-accordion"
      role="tabpanel"
    >
      {#each visibleHandlers as handler (handler.id)}
        <div
          class="handler-acc-item"
          class:open={openHandlers.includes(handler.id)}
          class:has-error={errorHandlers.has(handler.id)}
          data-testid={`handler-item-${handler.id}`}
        >
          <button
            class="handler-acc-header"
            data-testid={`handler-header-${handler.id}`}
            type="button"
            aria-expanded={openHandlers.includes(handler.id)}
            onclick={() => toggleHandler(handler.id)}
          >
            <span class="handler-acc-head-left">
              <span class="handler-acc-chevron" aria-hidden="true">
                {openHandlers.includes(handler.id) ? '▾' : '▸'}
              </span>
              <span class="handler-acc-title">
                {labels.handlers[handler.id]}
              </span>
              <span
                class="handler-acc-preview"
                data-testid={`handler-preview-${handler.id}`}
              >
                {getHandlerPreview(
                  handlerSource(handler.id),
                  labels.emptyPreview,
                )}
              </span>
            </span>
            {#if errorHandlers.has(handler.id)}
              <span
                class="handler-acc-err-badge"
                data-testid={`handler-error-badge-${handler.id}`}
              >
                !
              </span>
            {/if}
          </button>
          {#if openHandlers.includes(handler.id)}
            <div class="handler-acc-body">
              <textarea
                class="handler-acc-textarea"
                data-testid={`handler-textarea-${handler.id}`}
                spellcheck="false"
                value={handlerSource(handler.id)}
                oninput={(event) => handleHandlerInput(handler.id, event)}
              ></textarea>
            </div>
          {/if}
        </div>
      {/each}
    </div>
  {:else}
    <div
      class="code-panel-box sec-preamble"
      data-testid="code-preamble-panel"
      role="tabpanel"
    >
      <div class="code-panel-header">
        <span data-testid="preamble-title">{labels.preambleTitle}</span>
      </div>
      <div class="code-panel-body">
        <textarea
          class="code-textarea"
          data-testid="preamble-textarea"
          spellcheck="false"
          value={team.preamble}
          oninput={handlePreambleInput}
        ></textarea>
      </div>
    </div>
  {/if}

  <div
    class="row-splitter"
    data-testid="code-errors-splitter"
    role="separator"
    aria-orientation="horizontal"
    onpointerdown={beginErrorsDrag}
  ></div>

  <div
    class="accordion-section sec-errors errors-section"
    class:open={errorsOpen}
    data-testid="code-errors-panel"
    data-errors-open={errorsOpen ? 'true' : 'false'}
    style={errorsOpen ? `height: ${errorsHeight}px` : undefined}
  >
    <button
      class="accordion-header code-errors-header"
      data-testid="code-errors-header"
      type="button"
      aria-expanded={errorsOpen}
      onclick={toggleErrors}
    >
      <span class="accordion-chevron" aria-hidden="true">
        {errorsOpen ? '▾' : '▸'}
      </span>
      <span>{labels.errorsHeader}</span>
      <span class="status-badge" data-testid="code-errors-status">
        {errorsStatus}
      </span>
    </button>
    {#if errorsOpen}
      <div class="errors-list" data-testid="code-errors-body">
        {#if !diagnostics || diagnostics.errors.length === 0}
          <div class="error-empty" data-testid="code-errors-clean">
            {labels.cleanStatus}
          </div>
        {/if}
        {#each diagnostics?.errors ?? [] as diagnostic}
          <div class="error-item" data-testid="code-error-item">
            {formatDiagnosticText(diagnostic, diagnosticLabels)}
          </div>
        {/each}
        {#each diagnostics?.warnings ?? [] as diagnostic}
          <div
            class="error-item code-warning-item"
            data-testid="code-warning-item"
          >
            {formatDiagnosticText(diagnostic, diagnosticLabels)}
          </div>
        {/each}
      </div>
    {/if}
  </div>
</div>
