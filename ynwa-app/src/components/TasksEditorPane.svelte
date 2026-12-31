<script lang="ts">
  import { onMount } from 'svelte';
  import type {
    HandlerId,
    Task,
    TaskGroup,
    TaskTemplate,
    TeamDetails,
  } from '../api/types';
  import { messages } from '../i18n';
  import {
    HANDLERS,
    countTemplateUsages,
    findTemplate,
    getTaskPreview,
    handlersForGroup,
    parseDescription,
    parseDescriptionLines,
    resolveParamValue,
    sortTemplatesByName,
    updateTaskParam,
  } from '../editor/tasksModel';
  import FootballScriptEditor from './FootballScriptEditor.svelte';

  interface Props {
    team: TeamDetails;
    selectedPlayerNumber: number;
    templates: readonly TaskTemplate[];
    onTaskChange: (
      playerNumber: number,
      handlerId: HandlerId,
      task: Task,
    ) => void;
    onOpenTaskPicker: (
      playerNumber: number,
      handlerId: HandlerId,
      group: TaskGroup,
      currentTask: Task,
    ) => void;
    registerFlush?: (flush: () => void) => void;
    onCreateTemplate: () => void;
    onEditTemplate: (template: TaskTemplate) => void;
  }

  let {
    team,
    selectedPlayerNumber,
    templates,
    onTaskChange,
    onOpenTaskPicker,
    registerFlush,
    onCreateTemplate,
    onEditTemplate,
  }: Props = $props();

  const labels = messages.editor.tasks;

  let activeTab = $state<TaskGroup | 'templates'>('play');
  let openHandlers = $state<HandlerId[]>(
    HANDLERS.map((handler) => handler.id),
  );
  let drafts = $state<Record<string, string>>({});
  let expandedTemplateIds = $state<string[]>([]);

  let player = $derived(
    team.players.find(
      (candidate) => candidate.number === selectedPlayerNumber,
    ),
  );
  let visibleHandlers = $derived(
    activeTab === 'templates' ? [] : handlersForGroup(activeTab),
  );
  let sortedTemplates = $derived(sortTemplatesByName(templates));
  let previewLabels = $derived({
    missingTemplate: labels.missingTemplate,
    codePrefix: labels.codePrefix,
    empty: labels.emptyPreview,
  });

  function draftKey(
    playerNumber: number,
    handlerId: HandlerId,
    paramName: string,
  ): string {
    return `${playerNumber}:${handlerId}:${paramName}`;
  }

  function liveParamValue(
    task: Extract<Task, { kind: 'template' }>,
    handlerId: HandlerId,
    name: string,
    defaultValue: string,
  ): string {
    const key = draftKey(selectedPlayerNumber, handlerId, name);
    if (Object.prototype.hasOwnProperty.call(drafts, key)) {
      return drafts[key];
    }
    return resolveParamValue(task.params, name, defaultValue);
  }

  function liveRefValue(
    task: Extract<Task, { kind: 'template' }>,
    handlerId: HandlerId,
    name: string,
    parts: ReturnType<typeof parseDescription>,
  ): string {
    const key = draftKey(selectedPlayerNumber, handlerId, name);
    if (Object.prototype.hasOwnProperty.call(drafts, key)) {
      return drafts[key];
    }
    const declaration = parts.find(
      (part): part is Extract<typeof part, { kind: 'param' }> =>
        part.kind === 'param' && part.name === name,
    );
    const defaultValue = declaration ? declaration.defaultValue : '';
    return resolveParamValue(task.params, name, defaultValue);
  }

  function handleParamInput(
    handlerId: HandlerId,
    paramName: string,
    event: Event,
  ) {
    const value = (event.currentTarget as HTMLInputElement).value;
    drafts = {
      ...drafts,
      [draftKey(selectedPlayerNumber, handlerId, paramName)]: value,
    };
  }

  function commitParam(
    handlerId: HandlerId,
    paramName: string,
    defaultValue: string,
    task: Extract<Task, { kind: 'template' }>,
    value: string,
  ) {
    const current = resolveParamValue(task.params, paramName, defaultValue);
    if (value === current) {
      return;
    }
    onTaskChange(
      selectedPlayerNumber,
      handlerId,
      updateTaskParam(task, paramName, value),
    );
  }

  function removeDraft(key: string) {
    const next = { ...drafts };
    delete next[key];
    drafts = next;
  }

  function handleParamBlur(
    handlerId: HandlerId,
    paramName: string,
    defaultValue: string,
    task: Extract<Task, { kind: 'template' }>,
  ) {
    const key = draftKey(selectedPlayerNumber, handlerId, paramName);
    if (!Object.prototype.hasOwnProperty.call(drafts, key)) {
      return;
    }
    const value = drafts[key];
    removeDraft(key);
    commitParam(handlerId, paramName, defaultValue, task, value);
  }

  function flushPendingEdits() {
    const keys = Object.keys(drafts);
    if (keys.length === 0) {
      return;
    }
    const grouped = new Map<
      string,
      {
        playerNumber: number;
        handlerId: HandlerId;
        values: Array<[string, string]>;
      }
    >();
    for (const key of keys) {
      const [playerText, handlerId, ...nameParts] = key.split(':');
      const playerNumber = Number(playerText);
      const handlerIdValue = handlerId as HandlerId;
      const paramName = nameParts.join(':');
      const groupKey = `${playerText}:${handlerId}`;
      let entry = grouped.get(groupKey);
      if (!entry) {
        entry = {
          playerNumber,
          handlerId: handlerIdValue,
          values: [],
        };
        grouped.set(groupKey, entry);
      }
      entry.values.push([paramName, drafts[key]]);
    }
    drafts = {};

    const tasksToCommit: Array<{
      playerNumber: number;
      handlerId: HandlerId;
      task: Task;
    }> = [];
    for (const group of grouped.values()) {
      const targetPlayer = team.players.find(
        (candidate) => candidate.number === group.playerNumber,
      );
      const baseTask = targetPlayer?.tasks[group.handlerId];
      if (!baseTask || baseTask.kind !== 'template') {
        continue;
      }
      const template = findTemplate(templates, baseTask.template_id);
      const parts = template ? parseDescription(template.description) : [];
      let nextTask: Task = baseTask;
      for (const [paramName, value] of group.values) {
        const declaration = parts.find(
          (part): part is Extract<typeof part, { kind: 'param' }> =>
            part.kind === 'param' && part.name === paramName,
        );
        const defaultValue = declaration ? declaration.defaultValue : '';
        const current = resolveParamValue(
          baseTask.params,
          paramName,
          defaultValue,
        );
        if (value !== current) {
          nextTask = updateTaskParam(nextTask, paramName, value);
        }
      }
      if (nextTask !== baseTask) {
        tasksToCommit.push({
          playerNumber: group.playerNumber,
          handlerId: group.handlerId,
          task: nextTask,
        });
      }
    }
    for (const item of tasksToCommit) {
      onTaskChange(item.playerNumber, item.handlerId, item.task);
    }
  }

  function toggleTemplate(templateId: string) {
    expandedTemplateIds = expandedTemplateIds.includes(templateId)
      ? expandedTemplateIds.filter((id) => id !== templateId)
      : [...expandedTemplateIds, templateId];
  }

  function toggleHandler(handlerId: HandlerId) {
    openHandlers = openHandlers.includes(handlerId)
      ? openHandlers.filter((id) => id !== handlerId)
      : [...openHandlers, handlerId];
  }

  function handleOpenPicker(
    handlerId: HandlerId,
    group: TaskGroup,
    task: Task,
  ) {
    onOpenTaskPicker(selectedPlayerNumber, handlerId, group, task);
  }

  onMount(() => {
    registerFlush?.(flushPendingEdits);
  });
</script>

<div class="tasks-editor-pane" data-testid="tasks-editor-pane">
  <div class="tasks-tabbar" data-testid="tasks-tabbar" role="tablist">
    <button
      class="tasks-tab-btn"
      class:active={activeTab === 'play'}
      data-testid="tasks-tab-play"
      type="button"
      role="tab"
      aria-selected={activeTab === 'play'}
      onclick={() => (activeTab = 'play')}
    >
      {labels.playTabTitle(selectedPlayerNumber)}
    </button>
    <button
      class="tasks-tab-btn"
      class:active={activeTab === 'setpiece'}
      data-testid="tasks-tab-setpiece"
      type="button"
      role="tab"
      aria-selected={activeTab === 'setpiece'}
      onclick={() => (activeTab = 'setpiece')}
    >
      {labels.setpieceTabTitle(selectedPlayerNumber)}
    </button>
    <button
      class="tasks-tab-btn"
      class:active={activeTab === 'templates'}
      data-testid="tasks-tab-templates"
      type="button"
      role="tab"
      aria-selected={activeTab === 'templates'}
      onclick={() => (activeTab = 'templates')}
    >
      {labels.templatesTabTitle}
    </button>
  </div>

  {#if activeTab === 'templates'}
    <div class="templates-pane" data-testid="templates-pane" role="tabpanel">
      <div class="templates-toolbar">
        <span class="templates-count" data-testid="templates-count">
          {labels.templatesCount(templates.length)}
        </span>
        <button
          class="btn-ide-primary templates-create-btn"
          data-testid="templates-create-btn"
          type="button"
          onclick={onCreateTemplate}
        >
          {labels.createTemplate}
        </button>
      </div>
      <div class="templates-list" data-testid="templates-list">
        {#each sortedTemplates as template (template.id)}
          {@const expanded = expandedTemplateIds.includes(template.id)}
          {@const usages = countTemplateUsages(team, template.id)}
          {@const descriptionLines = parseDescriptionLines(template.description)}
          <div
            class="template-row"
            class:open={expanded}
            data-testid={`template-row-${template.id}`}
          >
            <div
              class="template-row-head"
              data-testid={`template-row-head-${template.id}`}
            >
              <button
                class="template-row-header"
                data-testid={`template-row-header-${template.id}`}
                type="button"
                aria-expanded={expanded}
                onclick={() => toggleTemplate(template.id)}
              >
                <span class="template-row-chevron" aria-hidden="true">
                  {expanded ? '▾' : '▸'}
                </span>
                <span
                  class="template-group-badge"
                  data-testid={`template-group-badge-${template.id}`}
                >
                  {template.group === 'play'
                    ? labels.templateGroupPlay
                    : labels.templateGroupSetPiece}
                </span>
                <span
                  class="template-row-name"
                  data-testid={`template-name-${template.id}`}
                >
                  {template.name}
                </span>
                {#if usages > 0}
                  <span
                    class="template-usage"
                    data-testid={`template-usage-${template.id}`}
                  >
                    {labels.templateUsageCount(usages)}
                  </span>
                {/if}
              </button>
              <button
                class="btn-ghost template-edit-btn"
                data-testid={`template-edit-btn-${template.id}`}
                type="button"
                aria-label={labels.editTemplate}
                onclick={(event) => {
                  event.stopPropagation();
                  onEditTemplate(template);
                }}
              >
                {labels.editTemplate}
              </button>
            </div>
            {#if expanded}
              <div
                class="template-row-description"
                data-testid={`template-description-${template.id}`}
              >
                {#if descriptionLines.length === 0}
                  <div
                    class="template-description-empty"
                    data-testid={`template-description-empty-${template.id}`}
                  >
                    {labels.emptyPreview}
                  </div>
                {:else}
                  {#each descriptionLines as line, lineIndex (lineIndex)}
                    <div
                      class="template-description-line"
                      data-testid={`template-description-line-${template.id}-${lineIndex}`}
                    >
                      {#each line as part, partIndex (partIndex)}
                        {#if part.kind === 'text'}
                          <span>{part.text}</span>
                        {:else if part.kind === 'param'}
                          <code
                            class="task-desc-param"
                            data-testid={`template-description-param-${template.id}-${part.name}`}
                          >{part.name} = {part.defaultValue}</code>
                        {:else}
                          <code
                            class="task-desc-ref"
                            data-testid={`template-description-ref-${template.id}-${part.name}`}
                          >{part.name}</code>
                        {/if}
                      {/each}
                    </div>
                  {/each}
                {/if}
              </div>
            {/if}
          </div>
        {/each}
      </div>
    </div>
  {:else}
  <div class="tasks-accordion" data-testid="tasks-accordion" role="tabpanel">
    {#if player}
      {#each visibleHandlers as handler (handler.id)}
        {@const task = player.tasks[handler.id]}
        {@const template =
          task.kind === 'template'
            ? findTemplate(templates, task.template_id)
            : undefined}
        {@const parts =
          template && task.kind === 'template'
            ? parseDescription(template.description.trim())
            : []}
        {@const descriptionLines =
          template && task.kind === 'template'
            ? parseDescriptionLines(template.description)
            : []}
        <div
          class="task-card"
          class:open={openHandlers.includes(handler.id)}
          data-testid={`task-card-${handler.id}`}
        >
          <button
            class="task-card-header"
            data-testid={`task-card-header-${handler.id}`}
            type="button"
            aria-expanded={openHandlers.includes(handler.id)}
            onclick={() => toggleHandler(handler.id)}
          >
            <span class="task-card-head-left">
              <span class="task-card-chevron" aria-hidden="true">
                {openHandlers.includes(handler.id) ? '▾' : '▸'}
              </span>
              <span class="task-card-title">
                {labels.handlers[handler.id]}
              </span>
              <span
                class="task-card-preview"
                data-testid={`task-card-preview-${handler.id}`}
              >
                {getTaskPreview(task, templates, previewLabels)}
              </span>
            </span>
          </button>
          <button
            class="btn-ghost task-change-btn"
            data-testid={`task-change-btn-${handler.id}`}
            type="button"
            onclick={(event) => {
              event.stopPropagation();
              handleOpenPicker(handler.id, handler.group, task);
            }}
          >
            {labels.changeTask}
          </button>
          {#if openHandlers.includes(handler.id)}
            <div
              class="task-card-body"
              data-testid={`task-card-body-${handler.id}`}
            >
              {#if task.kind === 'template'}
                {#if template}
                  <div class="task-template-meta">
                    <span class="task-badge">{labels.templateBadge}</span>
                    <span
                      class="task-template-name"
                      data-testid={`task-template-name-${handler.id}`}
                    >
                      {template.name}
                    </span>
                  </div>
                  <div
                    class="task-description"
                    data-testid={`task-description-${handler.id}`}
                  >
                    {#each descriptionLines as line, lineIndex (lineIndex)}
                      <div
                        class="task-description-line"
                        data-testid={`task-description-line-${handler.id}-${lineIndex}`}
                      >
                        {#each line as part, partIndex (partIndex)}{#if part.kind === 'text'}<span>{part.text}</span>{:else if part.kind === 'param'}<input
                              type="text"
                              class="task-param-input"
                              data-testid={`task-param-input-${handler.id}-${part.name}`}
                              aria-label={part.name}
                              value={liveParamValue(task, handler.id, part.name, part.defaultValue)}
                              style={`width: ${Math.max(4, liveParamValue(task, handler.id, part.name, part.defaultValue).length + 1)}ch`}
                              oninput={(event) => handleParamInput(handler.id, part.name, event)}
                              onblur={() => handleParamBlur(handler.id, part.name, part.defaultValue, task)}
                            />{:else}<span
                              class="task-param-ref"
                              data-testid={`task-param-ref-${handler.id}-${part.name}`}
                            >{liveRefValue(task, handler.id, part.name, parts)}</span>{/if}{/each}
                      </div>
                    {/each}
                  </div>
                {:else}
                  <div
                    class="task-missing-template"
                    data-testid={`task-missing-template-${handler.id}`}
                  >
                    {labels.missingTemplate(task.template_id)}
                  </div>
                {/if}
              {:else}
                <div class="task-template-meta">
                  <span class="task-badge">{labels.codeBadge}</span>
                </div>
                <div class="task-code-preview">
                  <FootballScriptEditor
                    value={task.code}
                    resetKey={`${team.team_id}:${selectedPlayerNumber}:${handler.id}:code`}
                    testId={`task-code-preview-${handler.id}`}
                    readOnly
                    onChange={() => {}}
                  />
                </div>
              {/if}
            </div>
          {/if}
        </div>
      {/each}
    {/if}
  </div>
  {/if}
</div>
