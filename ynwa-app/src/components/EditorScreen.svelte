<script lang="ts">
  import { onMount, type Snippet } from 'svelte';
  import {
    getSkillBudgetRules,
    getTeam,
    saveTeam,
  } from '../api/teams';
  import { listTemplates } from '../api/templates';
  import type {
    HandlerId,
    SkillBudgetRules,
    Task,
    TaskGroup,
    TaskTemplate,
    TeamDetails,
    TeamSummary,
  } from '../api/types';
  import { messages } from '../i18n';
  import { formatApiError } from '../i18n/errors';
  import {
    COLLAPSED_RAIL_WIDTH,
    LEFT_PANE_DEFAULT_WIDTH,
    RIGHT_PANE_DEFAULT_WIDTH,
    clampLeftPaneWidth,
    clampPaneWidthsForViewport,
    clampRightPaneWidth,
  } from '../editor/layout';
  import { cloneTeam, type EditorPaneContext } from '../editor/session';
  import {
    createAutoSaveController,
    type AutoSaveController,
  } from '../editor/autoSave';
  import { updatePlayerSkill, type SkillId } from '../editor/skillsModel';
  import { updatePlayerTask, upsertTemplate } from '../editor/tasksModel';
  import EditorConfirmModal from './EditorConfirmModal.svelte';
  import EditorErrorModal from './EditorErrorModal.svelte';
  import SkillsInspectorPane from './SkillsInspectorPane.svelte';
  import TacticalPitchPane from './TacticalPitchPane.svelte';
  import TaskPickerModal from './TaskPickerModal.svelte';
  import TasksEditorPane from './TasksEditorPane.svelte';
  import TemplateEditorModal from './TemplateEditorModal.svelte';

  interface Props {
    team: TeamSummary;
    onexit?: () => void;
    leftPane?: Snippet<[EditorPaneContext]>;
    centerPane?: Snippet<[EditorPaneContext]>;
    rightPane?: Snippet<[EditorPaneContext]>;
  }

  interface TaskPickerState {
    playerNumber: number;
    handlerId: HandlerId;
    slotGroup: TaskGroup;
    currentTask: Task;
  }

  type TemplateModalState =
    | { mode: 'create' }
    | { mode: 'edit'; template: TaskTemplate };

  let { team, onexit, leftPane, centerPane, rightPane }: Props = $props();

  let draftTeam = $state.raw<TeamDetails | null>(null);
  let budgetRules = $state<SkillBudgetRules | null>(null);
  let templates = $state<TaskTemplate[]>([]);
  let selectedPlayerNumber = $state(1);
  let leftWidth = $state(LEFT_PANE_DEFAULT_WIDTH);
  let rightWidth = $state(RIGHT_PANE_DEFAULT_WIDTH);
  let rightPanelOpen = $state(true);
  let workspaceWidth = $state(0);
  let dragging = $state<'left' | 'right' | null>(null);
  let errorModal = $state<{
    kind: 'load' | 'check' | 'save' | 'templateCheck' | 'templateSave';
    message: string;
  } | null>(null);
  let exitConfirmOpen = $state(false);
  let taskPicker = $state<TaskPickerState | null>(null);
  let templateModal = $state<TemplateModalState | null>(null);
  let workspaceEl = $state<HTMLElement | undefined>(undefined);

  let loadSeq = 0;
  let active = true;
  let resizeObserver: ResizeObserver | null = null;
  let autoSave: AutoSaveController | null = null;
  let flushPendingParamEdits: (() => void) | undefined;
  let dragState: {
    kind: 'left' | 'right';
    startX: number;
    startLeft: number;
    startRight: number;
    workspace: number;
  } | null = null;

  let teamName = $derived(draftTeam?.display_name ?? team.display_name);
  let paneContext = $derived<EditorPaneContext | null>(
    draftTeam
      ? {
          team: draftTeam,
          selectedPlayerNumber,
          onSelectPlayer: handleSelectPlayer,
          onPositionsPreview: handlePositionsPreview,
          onPositionsCommit: handlePositionsCommit,
          onTaskChange: handleTaskChange,
        }
      : null,
  );

  function registerFlush(flush: () => void) {
    flushPendingParamEdits = flush;
  }

  function loadTeam() {
    const seq = ++loadSeq;
    Promise.all([getTeam(team.team_id), getSkillBudgetRules(), listTemplates()])
      .then(([loaded, rules, loadedTemplates]) => {
        if (!active || seq !== loadSeq) {
          return;
        }
        selectedPlayerNumber = 1;
        draftTeam = cloneTeam(loaded);
        budgetRules = rules;
        templates = loadedTemplates;
        attachAutoSave(loaded.team_id);
      })
      .catch((error) => {
        if (!active || seq !== loadSeq) {
          return;
        }
        errorModal = {
          kind: 'load',
          message: formatApiError(error, messages.editor.loadErrors),
        };
      });
  }

  function attachAutoSave(teamId: string) {
    autoSave = createAutoSaveController(teamId, {
      save: saveTeam,
      onSaveFailed: (error) => {
        if (!active) {
          return;
        }
        errorModal = {
          kind: 'save',
          message: formatApiError(error, messages.editor.saveErrors),
        };
      },
      onSaveSucceeded: () => {},
    });
  }

  function enqueueSave(next: TeamDetails) {
    if (!active) {
      return;
    }
    draftTeam = cloneTeam(next);
    autoSave?.enqueue(draftTeam);
  }

  function handleSelectPlayer(playerNumber: number) {
    selectedPlayerNumber = playerNumber;
  }

  function handlePositionsPreview(next: TeamDetails) {
    if (!active || !draftTeam) {
      return;
    }
    draftTeam = cloneTeam(next);
  }

  function handlePositionsCommit(next: TeamDetails) {
    if (!active || !draftTeam) {
      return;
    }
    enqueueSave(next);
  }

  function handleTaskChange(
    playerNumber: number,
    handlerId: HandlerId,
    task: Task,
  ) {
    if (!active || !draftTeam) {
      return;
    }
    const next = updatePlayerTask(draftTeam, playerNumber, handlerId, task);
    if (next === draftTeam) {
      return;
    }
    enqueueSave(next);
  }

  function handleSkillChange(
    playerNumber: number,
    skillId: SkillId,
    value: number,
  ) {
    if (!active || !draftTeam) {
      return;
    }
    const next = updatePlayerSkill(draftTeam, playerNumber, skillId, value);
    if (next === draftTeam) {
      return;
    }
    enqueueSave(next);
  }

  function handleOpenTaskPicker(
    playerNumber: number,
    handlerId: HandlerId,
    slotGroup: TaskGroup,
    currentTask: Task,
  ) {
    taskPicker = { playerNumber, handlerId, slotGroup, currentTask };
  }

  function handleTaskPickerApply(task: Task) {
    if (!taskPicker) {
      return;
    }
    const { playerNumber, handlerId } = taskPicker;
    taskPicker = null;
    handleTaskChange(playerNumber, handlerId, task);
  }

  function handleTaskCheckError(error: unknown) {
    errorModal = {
      kind: 'check',
      message: formatApiError(error, messages.editor.checkErrors),
    };
  }

  function handleOpenCreateTemplate() {
    templateModal = { mode: 'create' };
  }

  function handleOpenEditTemplate(template: TaskTemplate) {
    templateModal = { mode: 'edit', template };
  }

  function handleTemplateSaved(saved: TaskTemplate) {
    templates = upsertTemplate(templates, saved);
  }

  function handleTemplateApiError(kind: 'check' | 'save', error: unknown) {
    errorModal =
      kind === 'check'
        ? {
            kind: 'templateCheck',
            message: formatApiError(
              error,
              messages.editor.templateCheckErrors,
            ),
          }
        : {
            kind: 'templateSave',
            message: formatApiError(error, messages.editor.templateSaveErrors),
          };
  }

  function requestExit() {
    flushPendingParamEdits?.();
    const controller = autoSave;
    if (controller && (controller.inFlight || controller.hasPending)) {
      void waitForExitAfterSave(controller);
      return;
    }
    if (controller?.lastSaveFailed) {
      exitConfirmOpen = true;
      return;
    }
    exitEditor();
  }

  async function waitForExitAfterSave(controller: AutoSaveController) {
    await controller.waitForIdle();
    if (!active) {
      return;
    }
    if (controller.lastSaveFailed) {
      return;
    }
    exitEditor();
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
    errorModal = null;
    exitConfirmOpen = false;
    taskPicker = null;
    templateModal = null;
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
    if (errorModal) {
      event.preventDefault();
      closeErrorModal();
      return;
    }
    if (templateModal) {
      event.preventDefault();
      templateModal = null;
      return;
    }
    if (taskPicker) {
      event.preventDefault();
      taskPicker = null;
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
          onSelectPlayer={paneContext.onSelectPlayer}
          onPositionsPreview={paneContext.onPositionsPreview}
          onPositionsCommit={paneContext.onPositionsCommit}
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
      {:else if paneContext && budgetRules}
        <TasksEditorPane
          team={paneContext.team}
          selectedPlayerNumber={paneContext.selectedPlayerNumber}
          {templates}
          onTaskChange={paneContext.onTaskChange}
          onOpenTaskPicker={handleOpenTaskPicker}
          registerFlush={registerFlush}
          onCreateTemplate={handleOpenCreateTemplate}
          onEditTemplate={handleOpenEditTemplate}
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
          </span>
        </button>
      </aside>
    {/if}
  </div>

  {#if taskPicker && draftTeam}
    <TaskPickerModal
      open={true}
      playerNumber={taskPicker.playerNumber}
      handlerId={taskPicker.handlerId}
      slotGroup={taskPicker.slotGroup}
      currentTask={taskPicker.currentTask}
      {templates}
      onApply={handleTaskPickerApply}
      onClose={() => (taskPicker = null)}
      onCheckError={handleTaskCheckError}
    />
  {/if}

  {#if templateModal}
    <TemplateEditorModal
      open={true}
      template={templateModal.mode === 'edit'
        ? templateModal.template
        : null}
      {templates}
      onSaved={handleTemplateSaved}
      onClose={() => (templateModal = null)}
      onApiError={handleTemplateApiError}
    />
  {/if}

  <EditorErrorModal
    open={errorModal !== null}
    message={errorModal?.message ?? ''}
    onclose={closeErrorModal}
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
