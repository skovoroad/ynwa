<script lang="ts">
  import type {
    PlayerSkillsUpdate,
    PlayerStaticAttributes,
    SkillBudgetRules,
    TeamDetails,
  } from '../api/types';
  import { messages } from '../i18n';
  import { formatApiError } from '../i18n/errors';
  import {
    SKILL_IDS,
    SKILL_LEVEL_COLORS,
    SKILL_TIERS,
    getMaxTeamCost,
    getPlayerSkillCost,
    getSkillCumulativeCost,
    getSkillStepCost,
    type SkillId,
  } from '../editor/skillsModel';

  interface Props {
    team: TeamDetails;
    activePlayerNumber: number;
    rules: SkillBudgetRules;
    onsave: (players: PlayerSkillsUpdate[]) => Promise<void>;
    oncancel: () => void;
  }

  let {
    team,
    activePlayerNumber: activePlayerNumberProp,
    rules,
    onsave,
    oncancel,
  }: Props = $props();

  type ViewMode = 'by_player' | 'by_skill';

  function buildDraft(): Record<number, PlayerStaticAttributes> {
    return Object.fromEntries(
      team.players.map((player) => [
        player.number,
        { ...player.static_attributes },
      ]),
    );
  }

  let draft = $state<Record<number, PlayerStaticAttributes>>(buildDraft());
  let mode = $state<ViewMode>('by_player');
  let selectedPlayerNumber = $state<number | null>(null);
  let selectedSkillId = $state<SkillId>(SKILL_IDS[0]);
  let saving = $state(false);
  let saveError = $state('');

  let players = $derived(
    [...team.players].sort((left, right) => left.number - right.number),
  );
  let activePlayerNumber = $derived(
    selectedPlayerNumber ?? activePlayerNumberProp,
  );
  let selectedPlayer = $derived(
    players.find((player) => player.number === activePlayerNumber) ??
      players[0],
  );
  let spent = $derived(
    players.reduce(
      (total, player) =>
        total + getPlayerSkillCost(attributesFor(player.number), rules),
      0,
    ),
  );
  let limit = $derived(team.skill_budget ?? null);
  let maxTotal = $derived(getMaxTeamCost(players.length, rules));
  let overBudget = $derived(limit !== null && spent > limit);
  let warnBudget = $derived(
    limit !== null && !overBudget && limit > 0 && spent / limit >= 0.9,
  );
  let overflow = $derived(overBudget && limit !== null ? spent - limit : 0);
  let budgetMax = $derived(limit ?? maxTotal);
  let fillPercent = $derived(
    budgetMax > 0 ? Math.min(100, (spent / budgetMax) * 100) : 0,
  );
  let budgetStatus = $derived(
    limit === null
      ? ''
      : overBudget
        ? messages.editor.skills.overBudget(overflow)
        : messages.editor.skills.remaining(limit - spent),
  );
  let validationMessage = $derived(
    saveError ||
      (overBudget ? messages.editor.skills.overBudget(overflow) : ''),
  );
  let detailTitle = $derived(
    mode === 'by_player'
      ? selectedPlayer
        ? messages.editor.skills.playerTitle(
            selectedPlayer.number,
            selectedPlayer.name,
          )
        : ''
      : messages.editor.skills.items[selectedSkillId].name,
  );

  function attributesFor(number: number): PlayerStaticAttributes {
    return (
      draft[number] ??
      players.find((player) => player.number === number)?.static_attributes ??
      ({
        speed_rate: 10,
        reaction_rate: 10,
        tackle_rate: 10,
        shot_power: 10,
        shot_accuracy: 10,
      } satisfies PlayerStaticAttributes)
    );
  }

  function skillTeamCost(skillId: SkillId): number {
    return players.reduce(
      (total, player) =>
        total + getSkillCumulativeCost(rules, attributesFor(player.number)[skillId]),
      0,
    );
  }

  function selectPlayer(number: number) {
    selectedPlayerNumber = number;
  }

  function selectSkill(skillId: SkillId) {
    selectedSkillId = skillId;
  }

  function setSkill(number: number, skillId: SkillId, value: number) {
    draft = {
      ...draft,
      [number]: { ...attributesFor(number), [skillId]: value },
    };
    saveError = '';
  }

  async function handleSave() {
    if (overBudget || saving) {
      return;
    }
    saving = true;
    saveError = '';
    const updates: PlayerSkillsUpdate[] = players.map((player) => ({
      number: player.number,
      static_attributes: { ...attributesFor(player.number) },
    }));
    try {
      await onsave(updates);
      saving = false;
    } catch (error) {
      saveError = formatApiError(error, messages.editor.skills.saveErrors);
      saving = false;
    }
  }

  function requestCancel() {
    if (!saving) {
      oncancel();
    }
  }

  function handleBackdropClick(event: MouseEvent) {
    if (event.target === event.currentTarget) {
      requestCancel();
    }
  }

  function handleKeydown(event: KeyboardEvent) {
    if (event.key !== 'Escape') {
      return;
    }
    if (!saving) {
      event.preventDefault();
    }
    requestCancel();
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<!-- svelte-ignore a11y_click_events_have_key_events -->
<div
  class="modal-backdrop open skills-modal-backdrop"
  role="presentation"
  data-testid="skills-modal-backdrop"
  onclick={handleBackdropClick}
>
  <div
    class="dialog-card modal-surface skills-modal"
    data-testid="skills-modal"
    role="dialog"
    aria-modal="true"
    aria-label={team.display_name}
  >
    <div class="modal-top skills-modal-top" data-testid="skills-modal-header">
      <h3 class="modal-title" data-testid="skills-modal-title">
        {team.display_name}
      </h3>
      <div class="skills-modal-top-right">
        <div class="skills-axis-toggle" data-testid="skills-mode-toggle">
          <button
            type="button"
            class="skills-axis-btn"
            class:active={mode === 'by_player'}
            data-testid="skills-mode-by-player"
            aria-pressed={mode === 'by_player'}
            onclick={() => (mode = 'by_player')}
          >
            {messages.editor.skills.byPlayer}
          </button>
          <button
            type="button"
            class="skills-axis-btn"
            class:active={mode === 'by_skill'}
            data-testid="skills-mode-by-skill"
            aria-pressed={mode === 'by_skill'}
            onclick={() => (mode = 'by_skill')}
          >
            {messages.editor.skills.bySkill}
          </button>
        </div>
        <button
          type="button"
          class="btn-ghost modal-close-btn"
          data-testid="skills-modal-close"
          aria-label={messages.editor.skills.closeLabel}
          disabled={saving}
          onclick={requestCancel}
        >
          ✕
        </button>
      </div>
    </div>

    <div
      class="skills-team-budget-bar"
      data-testid="skills-team-budget"
      data-over-budget={overBudget ? 'true' : 'false'}
    >
      <div class="budget-bar-head">
        <span class="budget-bar-label" data-testid="skills-team-budget-label">
          {limit === null
            ? messages.editor.skills.unlimited
            : messages.editor.skills.teamBudget}
        </span>
        <div class="budget-bar-numbers">
          <span class="budget-bar-val" data-testid="skills-team-budget-spent">
            {spent} / {limit ?? maxTotal}
          </span>
          {#if limit !== null}
            <span
              class={`budget-bar-rem${overBudget ? ' is-over' : warnBudget ? ' is-warn' : ''}`}
              data-testid="skills-team-budget-status"
            >
              {budgetStatus}
            </span>
          {/if}
        </div>
      </div>
      <div class="budget-track">
        <div
          class={`budget-fill${overBudget ? ' is-over' : warnBudget ? ' is-warn' : ''}`}
          data-testid="skills-team-budget-fill"
          style={`width: ${fillPercent}%`}
        ></div>
      </div>
    </div>

    <div class="skills-modal-body">
      <aside class="skills-roster-col">
        <div class="skills-roster-list" data-testid="skills-roster-list">
          {#if mode === 'by_player'}
            {#each players as player (player.number)}
              {@const isSelected = selectedPlayer?.number === player.number}
              <button
                type="button"
                class="skills-roster-row"
                class:is-selected={isSelected}
                data-testid={`skills-player-row-${player.number}`}
                aria-pressed={isSelected}
                onclick={() => selectPlayer(player.number)}
              >
                <span class="skills-roster-name">
                  {messages.editor.skills.playerRowTitle(
                    player.number,
                    player.name,
                  )}
                </span>
                <span
                  class="skills-roster-cost"
                  data-testid={`skills-player-cost-${player.number}`}
                >
                  {getPlayerSkillCost(attributesFor(player.number), rules)}
                </span>
              </button>
            {/each}
          {:else}
            {#each SKILL_IDS as skillId (skillId)}
              {@const isSelected = selectedSkillId === skillId}
              <button
                type="button"
                class="skills-roster-row"
                class:is-selected={isSelected}
                data-testid={`skills-skill-row-${skillId}`}
                aria-pressed={isSelected}
                onclick={() => selectSkill(skillId)}
              >
                <span class="skills-roster-name">
                  <span class="skills-roster-short">
                    {messages.editor.skills.items[skillId].short}
                  </span>
                  {messages.editor.skills.items[skillId].name}
                </span>
                <span
                  class="skills-roster-cost"
                  data-testid={`skills-skill-cost-${skillId}`}
                >
                  {skillTeamCost(skillId)}
                </span>
              </button>
            {/each}
          {/if}
        </div>
      </aside>

      <div class="skills-editor-col">
        <div class="skills-context-bar">
          <h4 class="skills-detail-title" data-testid="skills-detail-title">
            {detailTitle}
          </h4>
        </div>
        <div class="skills-detail-list">
          {#if mode === 'by_player' && selectedPlayer}
            {#each SKILL_IDS as skillId (skillId)}
              {@const rowKey = skillId}
              {@const value = attributesFor(selectedPlayer.number)[skillId]}
              <div class="skill-row" data-testid={`skill-row-${rowKey}`}>
                <span class="skill-row-label">
                  {messages.editor.skills.items[skillId].name}
                </span>
                <div class="skill-cubes">
                  {#each SKILL_TIERS as tier, index (tier)}
                    <button
                      type="button"
                      class="skill-cube"
                      class:filled={value >= tier}
                      style:--cube-color={SKILL_LEVEL_COLORS[index]}
                      data-testid={`skill-cube-${rowKey}-${tier}`}
                      onclick={() =>
                        setSkill(selectedPlayer.number, skillId, tier)}
                    >
                      {getSkillStepCost(rules, tier)}
                    </button>
                  {/each}
                </div>
                <span class="skill-row-val" data-testid={`skill-value-${rowKey}`}>
                  {value}
                </span>
              </div>
            {/each}
          {:else if mode === 'by_skill'}
            {#each players as player (player.number)}
              {@const rowKey = `player-${player.number}`}
              {@const value = attributesFor(player.number)[selectedSkillId]}
              <div class="skill-row" data-testid={`skill-row-${rowKey}`}>
                <span class="skill-row-label">
                  {messages.editor.skills.playerRowTitle(
                    player.number,
                    player.name,
                  )}
                </span>
                <div class="skill-cubes">
                  {#each SKILL_TIERS as tier, index (tier)}
                    <button
                      type="button"
                      class="skill-cube"
                      class:filled={value >= tier}
                      style:--cube-color={SKILL_LEVEL_COLORS[index]}
                      data-testid={`skill-cube-${rowKey}-${tier}`}
                      onclick={() =>
                        setSkill(player.number, selectedSkillId, tier)}
                    >
                      {getSkillStepCost(rules, tier)}
                    </button>
                  {/each}
                </div>
                <span class="skill-row-val" data-testid={`skill-value-${rowKey}`}>
                  {value}
                </span>
              </div>
            {/each}
          {/if}
        </div>
      </div>
    </div>

    <div class="dialog-footer clean-footer skills-modal-footer">
      <span class="skills-validation-msg" data-testid="skills-validation-msg">
        {validationMessage}
      </span>
      <button
        type="button"
        class="btn-ide-primary"
        data-testid="skills-save-btn"
        disabled={overBudget || saving}
        onclick={handleSave}
      >
        {messages.editor.skills.save}
      </button>
      <button
        type="button"
        class="btn-ghost skills-cancel-btn"
        data-testid="skills-cancel-btn"
        disabled={saving}
        onclick={requestCancel}
      >
        {messages.editor.skills.cancel}
      </button>
    </div>
  </div>
</div>
