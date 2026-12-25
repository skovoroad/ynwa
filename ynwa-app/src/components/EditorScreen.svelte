<script lang="ts">
  import { onMount, type Snippet } from 'svelte';
  import {
    getSkillBudgetRules,
    getTeam,
    saveTeam,
  } from '../api/teams';
  import { checkTeam } from '../api/simulation';
  import type {
    CheckTeamResult,
    SkillBudgetRules,
    TeamDetails,
    TeamSummary,
  } from '../api/types';
  import { messages } from '../i18n';
  import { formatApiError } from '../i18n/errors';
  import {
    COLLAPSED_RAIL_WIDTH,
    LEFT_PANE_DEFAULT_WIDTH,
    RIGHT_PANE_DEFAULT_WIDTH,
    SPLITTER_WIDTH,
    clampLeftPaneWidth,
    clampPaneWidthsForViewport,
    clampRightPaneWidth,
  } from '../editor/layout';
  import {
    applyCheckFailure,
    applyCheckResult,
    applyRevert,
    applySaveSuccess,
    cloneTeam,
    getErrorPlayerNumbers,
    markCodeEdited,
    markPositionsEdited,
    markSkillsEdited,
    toCheckTeamRequest,
    type CheckButtonState,
    type EditorPaneContext,
    type EditorSessionState,
  } from '../editor/session';
  import {
    getTeamSkillCost,
    updatePlayerSkill,
    type SkillId,
  } from '../editor/skillsModel';
  import type { HelpSectionId } from '../i18n/docs/types';
  import CodeEditorPane from './CodeEditorPane.svelte';
  import EditorConfirmModal from './EditorConfirmModal.svelte';
  import EditorErrorModal from './EditorErrorModal.svelte';
  import HelpInspectorSections from './HelpInspectorSections.svelte';
  import SkillsInspectorPane from './SkillsInspectorPane.svelte';
  import TacticalPitchPane from './TacticalPitchPane.svelte';

  interface Props {
    team: TeamSummary;
    onexit?: () => void;
    leftPane?: Snippet<[EditorPaneContext]>;
    centerPane?: Snippet<[EditorPaneContext]>;
    rightPane?: Snippet<[EditorPaneContext]>;
  }

  let { team, onexit, leftPane, centerPane, rightPane }: Props = $props();

  let loading = $state(true);
  let saving = $state(false);
  let session = $state.raw<EditorSessionState | null>(null);
  let budgetRules = $state<SkillBudgetRules | null>(null);
  let selectedPlayerNumber = $state(1);
  let leftWidth = $state(LEFT_PANE_DEFAULT_WIDTH);
  let rightWidth = $state(RIGHT_PANE_DEFAULT_WIDTH);
  let rightPanelOpen = $state(true);
  let openHelpIds = $state<HelpSectionId[]>([]);
  let workspaceWidth = $state(0);
  let dragging = $state<'left' | 'right' | null>(null);
  let errorModal = $state<{
    kind: 'load' | 'check' | 'save';
    message: string;
  } | null>(null);
  let revertConfirmOpen = $state(false);
  let exitConfirmOpen = $state(false);
  let workspaceEl = $state<HTMLElement | undefined>(undefined);

  let loadSeq = 0;
  let checkSeq = 0;
  let saveSeq = 0;
  let active = true;
  let resizeObserver: ResizeObserver | null = null;
  let dragState: {
    kind: 'left' | 'right';
    startX: number;
    startLeft: number;
    startRight: number;
    workspace: number;
  } | null = null;

  let teamName = $derived(session?.draftTeam.display_name ?? team.display_name);
  let actionsRightInset = $derived(rightWidth + SPLITTER_WIDTH);
  let checkState = $derived<CheckButtonState>(session?.checkState ?? 'idle');
  let checkDisabled = $derived(
    loading ||
      !session ||
      session.checkState === 'checking' ||
      session.checkState === 'ok' ||
      session.checkState === 'error',
  );
  let skillBudget = $derived(session?.draftTeam.skill_budget ?? null);
  let teamSkillCost = $derived(
    session && budgetRules
      ? getTeamSkillCost(session.draftTeam.players, budgetRules)
      : 0,
  );
  let overBudget = $derived(
    session !== null &&
      budgetRules !== null &&
      skillBudget !== null &&
      teamSkillCost > skillBudget,
  );
  let overflow = $derived(
    overBudget && skillBudget !== null ? teamSkillCost - skillBudget : 0,
  );
  let saveDisabled = $derived(
    loading || !session || saving || !session.isDirty || overBudget,
  );
  let revertDisabled = $derived(
    loading || !session || saving || !session.isDirty,
  );
  let errorPlayerNumbers = $derived<ReadonlySet<number>>(
    getErrorPlayerNumbers(session?.diagnostics ?? null),
  );
  let paneContext = $derived<EditorPaneContext | null>(
    session
      ? {
          team: session.draftTeam,
          selectedPlayerNumber,
          errorPlayerNumbers,
          diagnostics: session.diagnostics,
          checkState: session.checkState,
          onSelectPlayer: handleSelectPlayer,
          onPositionsChange: handlePositionsChange,
          onCodeChange: handleCodeChange,
        }
      : null,
  );

  function loadTeam() {
    const seq = ++loadSeq;
    loading = true;
    Promise.all([getTeam(team.team_id), getSkillBudgetRules()])
      .then(([loaded, rules]) => {
        if (!active || seq !== loadSeq) {
          return;
        }
        selectedPlayerNumber = 1;
        budgetRules = rules ?? null;
        session = {
          savedTeam: cloneTeam(loaded),
          draftTeam: cloneTeam(loaded),
          isDirty: false,
          checkState: 'idle',
          diagnostics: null,
        };
        loading = false;
        void runCheck();
      })
      .catch((error) => {
        if (!active || seq !== loadSeq) {
          return;
        }
        loading = false;
        errorModal = {
          kind: 'load',
          message: formatApiError(error, messages.editor.loadErrors),
        };
      });
  }

  async function runCheck() {
    if (!active || !session) {
      return;
    }
    const seq = ++checkSeq;
    session = { ...session, checkState: 'checking' };
    const request = toCheckTeamRequest(session.draftTeam);
    try {
      const result: CheckTeamResult = await checkTeam(request);
      if (!active || seq !== checkSeq || !session) {
        return;
      }
      session = applyCheckResult(session, result);
    } catch (error) {
      if (!active || seq !== checkSeq || !session) {
        return;
      }
      session = applyCheckFailure(session);
      errorModal = {
        kind: 'check',
        message: formatApiError(error, messages.editor.checkErrors),
      };
    }
  }

  function handleCheck() {
    if (checkDisabled) {
      return;
    }
    void runCheck();
  }

  function handleSelectPlayer(playerNumber: number) {
    selectedPlayerNumber = playerNumber;
  }

  function handlePositionsChange(next: TeamDetails) {
    if (!active || !session) {
      return;
    }
    session = markPositionsEdited({
      ...session,
      draftTeam: cloneTeam(next),
    });
  }

  function handleCodeChange(next: TeamDetails) {
    if (!active || !session) {
      return;
    }
    checkSeq += 1;
    session = markCodeEdited({
      ...session,
      draftTeam: cloneTeam(next),
    });
  }

  function handleSkillChange(
    playerNumber: number,
    skillId: SkillId,
    value: number,
  ) {
    if (!active || !session) {
      return;
    }
    const draftTeam = updatePlayerSkill(
      session.draftTeam,
      playerNumber,
      skillId,
      value,
    );
    if (draftTeam === session.draftTeam) {
      return;
    }
    session = markSkillsEdited({
      ...session,
      draftTeam,
    });
  }

  async function handleSave() {
    if (saveDisabled || !session) {
      return;
    }
    const seq = ++saveSeq;
    saving = true;
    const draft = cloneTeam(session.draftTeam);
    try {
      await saveTeam(draft.team_id, cloneTeam(draft));
      if (!active || seq !== saveSeq || !session) {
        return;
      }
      session = applySaveSuccess(session);
      saving = false;
    } catch (error) {
      if (!active || seq !== saveSeq) {
        return;
      }
      saving = false;
      errorModal = {
        kind: 'save',
        message: formatApiError(error, messages.editor.saveErrors),
      };
    }
  }

  function openRevertConfirm() {
    if (revertDisabled) {
      return;
    }
    revertConfirmOpen = true;
  }

  function cancelRevert() {
    revertConfirmOpen = false;
  }

  function confirmRevert() {
    revertConfirmOpen = false;
    if (!session) {
      return;
    }
    const result = applyRevert(session);
    session = result.state;
    if (result.shouldRecheck) {
      void runCheck();
    }
  }

  function requestExit() {
    if (!session?.isDirty) {
      exitEditor();
      return;
    }
    exitConfirmOpen = true;
  }

  function cancelExit() {
    exitConfirmOpen = false;
  }

  function confirmExit() {
    exitConfirmOpen = false;
    exitEditor();
  }

  function exitEditor() {
    active = false;
    loadSeq += 1;
    checkSeq += 1;
    saveSeq += 1;
    errorModal = null;
    revertConfirmOpen = false;
    exitConfirmOpen = false;
    onexit?.();
  }

  function closeErrorModal() {
    const kind = errorModal?.kind;
    errorModal = null;
    if (kind === 'load') {
      exitEditor();
    }
  }

  function handleKeydown(event: KeyboardEvent) {
    if (event.key !== 'Escape') {
      return;
    }
    if (exitConfirmOpen) {
      event.preventDefault();
      cancelExit();
      return;
    }
    if (revertConfirmOpen) {
      event.preventDefault();
      cancelRevert();
      return;
    }
    if (errorModal) {
      event.preventDefault();
      closeErrorModal();
    }
  }

  function measureWorkspaceWidth() {
    if (!workspaceEl) {
      workspaceWidth = window.innerWidth;
      return;
    }
    const rect = workspaceEl.getBoundingClientRect();
    workspaceWidth = workspaceEl.clientWidth || rect.width || window.innerWidth;
  }

  function clampToViewport() {
    const clamped = clampPaneWidthsForViewport(
      workspaceWidth,
      leftWidth,
      rightWidth,
      rightPanelOpen,
    );
    leftWidth = clamped.leftWidth;
    rightWidth = clamped.rightWidth;
  }

  function handleResize() {
    measureWorkspaceWidth();
    clampToViewport();
  }

  function handlePointerMove(event: PointerEvent) {
    if (!dragState) {
      return;
    }
    const delta = event.clientX - dragState.startX;
    if (dragState.kind === 'left') {
      leftWidth = clampLeftPaneWidth(
        dragState.workspace,
        dragState.startLeft + delta,
        dragState.startRight,
        rightPanelOpen,
      );
    } else {
      rightWidth = clampRightPaneWidth(
        dragState.workspace,
        dragState.startRight - delta,
        dragState.startLeft,
      );
    }
  }

  function stopDrag() {
    window.removeEventListener('pointermove', handlePointerMove);
    window.removeEventListener('pointerup', stopDrag);
    window.removeEventListener('pointercancel', stopDrag);
    dragState = null;
    dragging = null;
  }

  function beginDrag(kind: 'left' | 'right', event: PointerEvent) {
    event.preventDefault();
    measureWorkspaceWidth();
    dragState = {
      kind,
      startX: event.clientX,
      startLeft: leftWidth,
      startRight: rightWidth,
      workspace: workspaceWidth,
    };
    dragging = kind;
    window.addEventListener('pointermove', handlePointerMove);
    window.addEventListener('pointerup', stopDrag);
    window.addEventListener('pointercancel', stopDrag);
  }

  function toggleHelpSection(id: HelpSectionId) {
    openHelpIds = openHelpIds.includes(id)
      ? openHelpIds.filter((existing) => existing !== id)
      : [...openHelpIds, id];
  }

  function collapseInspector() {
    rightPanelOpen = false;
  }

  function expandInspector() {
    rightPanelOpen = true;
    measureWorkspaceWidth();
    clampToViewport();
  }

  onMount(() => {
    handleResize();
    if (typeof ResizeObserver !== 'undefined' && workspaceEl) {
      resizeObserver = new ResizeObserver(handleResize);
      resizeObserver.observe(workspaceEl);
    }
    window.addEventListener('resize', handleResize);
    loadTeam();

    return () => {
      active = false;
      loadSeq += 1;
      checkSeq += 1;
      saveSeq += 1;
      stopDrag();
      resizeObserver?.disconnect();
      window.removeEventListener('resize', handleResize);
    };
  });
</script>

<svelte:window onkeydown={handleKeydown} />

<div class="editor-screen" data-testid="editor-screen">
  <header class="editor-toolbar" data-testid="editor-toolbar">
    <div
      class="toolbar-group toolbar-group-left"
      data-testid="editor-toolbar-left"
    >
      <span class="editor-team-name" data-testid="editor-team-name">
        {teamName}
      </span>
    </div>
    <div
      class="toolbar-group toolbar-group-right"
      data-testid="editor-toolbar-right"
    >
      <div
        class="editor-toolbar-actions"
        data-testid="editor-toolbar-actions"
        style={`right: ${actionsRightInset}px`}
      >
        <button
          class={`btn-ide-primary editor-action-btn editor-check-btn check-state-${checkState}`}
          data-testid="editor-check-btn"
          data-check-state={checkState}
          disabled={checkDisabled}
          onclick={handleCheck}
        >
          <span class="editor-check-label">{messages.editor.check}</span>
          {#if checkState === 'error'}
            <span
              class="editor-check-error-dot"
              data-testid="editor-check-error-dot"
              aria-hidden="true"
            ></span>
          {/if}
        </button>
        <button
          class={`btn-ide-primary editor-action-btn editor-save-btn${overBudget ? ' is-over-budget' : ''}`}
          data-testid="editor-save-btn"
          data-over-budget={overBudget ? 'true' : 'false'}
          title={overBudget
            ? messages.editor.skills.overBudget(overflow)
            : undefined}
          disabled={saveDisabled}
          onclick={handleSave}
        >
          {messages.editor.save}
        </button>
        <button
          class="btn-ghost editor-action-btn editor-revert-btn"
          data-testid="editor-revert-btn"
          disabled={revertDisabled}
          onclick={openRevertConfirm}
        >
          {messages.editor.revert}
        </button>
      </div>
      <button
        class="btn-ghost editor-action-btn editor-back-btn"
        data-testid="editor-back-btn"
        onclick={requestExit}
      >
        {messages.editor.back}
      </button>
    </div>
  </header>

  <div
    class="editor-workspace"
    data-testid="editor-workspace"
    bind:this={workspaceEl}
  >
    <div
      class="editor-pane editor-pane-left"
      data-testid="editor-left-pane"
      style={`width: ${leftWidth}px`}
    >
      {#if leftPane && paneContext}
        {@render leftPane(paneContext)}
      {:else if paneContext}
        <TacticalPitchPane
          team={paneContext.team}
          selectedPlayerNumber={paneContext.selectedPlayerNumber}
          errorPlayerNumbers={paneContext.errorPlayerNumbers}
          onSelectPlayer={paneContext.onSelectPlayer}
          onPositionsChange={paneContext.onPositionsChange}
        />
      {/if}
    </div>
    <div
      class={`pane-splitter editor-splitter${dragging === 'left' ? ' dragging' : ''}`}
      data-testid="editor-left-splitter"
      role="separator"
      aria-orientation="vertical"
      onpointerdown={(event) => beginDrag('left', event)}
    ></div>
    <div
      class="editor-pane editor-pane-center"
      data-testid="editor-center-pane"
    >
      {#if centerPane && paneContext}
        {@render centerPane(paneContext)}
      {:else if paneContext}
        <CodeEditorPane
          team={paneContext.team}
          selectedPlayerNumber={paneContext.selectedPlayerNumber}
          diagnostics={paneContext.diagnostics}
          checkState={paneContext.checkState}
          onCodeChange={paneContext.onCodeChange}
        />
      {/if}
    </div>
    {#if rightPanelOpen}
      <div
        class={`pane-splitter editor-splitter${dragging === 'right' ? ' dragging' : ''}`}
        data-testid="editor-right-splitter"
        role="separator"
        aria-orientation="vertical"
        onpointerdown={(event) => beginDrag('right', event)}
      ></div>
      <aside
        class="editor-pane editor-pane-right"
        data-testid="editor-right-pane"
        style={`width: ${rightWidth}px`}
      >
        <div class="inspector-top-bar">
          <button
            class="btn-ghost ai-collapse-btn"
            data-testid="editor-collapse-inspector-btn"
            type="button"
            aria-label={messages.editor.collapseInspector}
            onclick={collapseInspector}
          >
            »
          </button>
        </div>
        <div class="editor-right-body" data-testid="editor-right-body">
          {#if rightPane && paneContext}
            {@render rightPane(paneContext)}
          {:else if paneContext && budgetRules}
            <div class="inspector-accordion" data-testid="inspector-accordion">
              <SkillsInspectorPane
                team={paneContext.team}
                selectedPlayerNumber={paneContext.selectedPlayerNumber}
                rules={budgetRules}
                onSkillChange={handleSkillChange}
              />
              <HelpInspectorSections
                openIds={openHelpIds}
                onToggle={toggleHelpSection}
              />
            </div>
          {/if}
        </div>
      </aside>
    {:else}
      <aside
        class="editor-pane editor-pane-right collapsed"
        data-testid="editor-right-pane"
        style={`width: ${COLLAPSED_RAIL_WIDTH}px`}
      >
        <button
          class="ai-collapsed-rail"
          data-testid="editor-expand-inspector-btn"
          type="button"
          aria-label={messages.editor.expandInspector}
          onclick={expandInspector}
        >
          <span
            class="editor-right-expand-rail"
            data-testid="editor-right-expand-rail"
          >
            <span class="ai-rail-chevron">«</span>
            {#if overBudget}
              <span
                class="editor-right-rail-over-budget"
                data-testid="editor-right-rail-over-budget"
                aria-hidden="true"
              ></span>
            {/if}
          </span>
        </button>
      </aside>
    {/if}
  </div>

  <EditorErrorModal
    open={errorModal !== null}
    message={errorModal?.message ?? ''}
    onclose={closeErrorModal}
  />
  <EditorConfirmModal
    open={revertConfirmOpen}
    title={messages.editor.revertConfirmTitle}
    message={messages.editor.revertConfirmMessage}
    confirmLabel={messages.editor.revertConfirm}
    cancelLabel={messages.editor.revertCancel}
    testIdPrefix="editor-revert"
    onconfirm={confirmRevert}
    oncancel={cancelRevert}
  />
  <EditorConfirmModal
    open={exitConfirmOpen}
    title={messages.editor.exitConfirmTitle}
    message={messages.editor.exitConfirmMessage}
    confirmLabel={messages.editor.exitConfirm}
    cancelLabel={messages.editor.exitCancel}
    testIdPrefix="editor-exit"
    onconfirm={confirmExit}
    oncancel={cancelExit}
  />
</div>
