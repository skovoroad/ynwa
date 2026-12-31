<script lang="ts">
  import type { SkillBudgetRules, TeamDetails } from '../api/types';
  import { messages } from '../i18n';
  import {
    SKILL_IDS,
    SKILL_LEVEL_COLORS,
    SKILL_TIERS,
    canSelectSkillTier,
    getMaxTeamCost,
    getSkillColor,
    getSkillStepCost,
    getTeamSkillCost,
    type SkillId,
  } from '../editor/skillsModel';

  interface Props {
    team: TeamDetails;
    selectedPlayerNumber: number;
    rules: SkillBudgetRules;
    onSkillChange: (
      playerNumber: number,
      skillId: SkillId,
      value: number,
    ) => void;
  }

  let { team, selectedPlayerNumber, rules, onSkillChange }: Props =
    $props();

  let open = $state(true);

  let player = $derived(
    team.players.find(
      (candidate) => candidate.number === selectedPlayerNumber,
    ),
  );
  let title = $derived(
    messages.editor.skills.sectionTitle(selectedPlayerNumber),
  );
  let spent = $derived(getTeamSkillCost(team.players, rules));
  let limit = $derived(team.skill_budget);
  let maxTotal = $derived(getMaxTeamCost(team.players.length, rules));
  let warnBudget = $derived(
    limit !== null && limit > 0 && spent / limit >= 0.9,
  );
  let budgetMax = $derived(limit ?? maxTotal);
  let fillPercent = $derived(
    budgetMax > 0 ? Math.min(100, (spent / budgetMax) * 100) : 0,
  );
  let budgetStatus = $derived(
    limit === null ? null : messages.editor.skills.remaining(limit - spent),
  );

  function selectSkillTier(
    playerNumber: number,
    skillId: SkillId,
    tier: number,
  ) {
    if (!canSelectSkillTier(team, playerNumber, skillId, tier, rules)) {
      return;
    }
    onSkillChange(playerNumber, skillId, tier);
  }
</script>

<section
  class={`inspector-sec inspector-sec-skills${open ? ' open' : ''}`}
  data-testid="inspector-skills-section"
>
    <button
      type="button"
      class="inspector-sec-header"
      data-testid="inspector-skills-header"
      aria-expanded={open}
      onclick={() => (open = !open)}
    >
      <span class="inspector-sec-head-left">
        <span class="inspector-chevron" aria-hidden="true">▾</span>
        <span class="inspector-sec-title" data-testid="inspector-skills-title">
          {title}
        </span>
      </span>
    </button>
    {#if open}
      <div class="inspector-skills-list" data-testid="inspector-skills-list">
        <div
          class="inspector-team-budget"
          data-testid="inspector-team-budget"
        >
          <div class="budget-bar-head">
            <span
              class="budget-bar-label"
              data-testid="inspector-team-budget-label"
            >
              {limit === null
                ? messages.editor.skills.unlimited
                : messages.editor.skills.teamBudget}
            </span>
            <span
              class="budget-bar-val"
              data-testid="inspector-team-budget-spent"
            >
              {spent} / {limit ?? maxTotal}
            </span>
          </div>
          <div class="budget-track">
            <div
              class={`budget-fill${warnBudget ? ' is-warn' : ''}`}
              data-testid="inspector-team-budget-fill"
              style={`width: ${fillPercent}%`}
            ></div>
          </div>
          {#if budgetStatus !== null}
            <span
              class={`budget-bar-rem${warnBudget ? ' is-warn' : ''}`}
              data-testid="inspector-team-budget-status"
            >
              {budgetStatus}
            </span>
          {/if}
        </div>
        {#if player}
          {#each SKILL_IDS as skillId (skillId)}
            {@const value = player.static_attributes[skillId]}
            {@const color = getSkillColor(value)}
            <div
              class="inspector-skill-row"
              data-testid={`inspector-skill-row-${skillId}`}
            >
              <div
                class="inspector-skill-head"
                data-testid={`inspector-skill-head-${skillId}`}
              >
                <span class="inspector-skill-name">
                  {messages.editor.skills.items[skillId].name}
                </span>
                <span
                  class="inspector-skill-val"
                  data-testid={`inspector-skill-val-${skillId}`}
                  style:--bar-val-color={color}
                >
                  {value}
                </span>
              </div>
              <div
                class="inspector-skill-cubes"
                data-testid={`inspector-skill-cubes-${skillId}`}
              >
                {#each SKILL_TIERS as tier, index (tier)}
                  <button
                    type="button"
                    class="inspector-skill-cube"
                    class:filled={value >= tier}
                    style:--cube-color={SKILL_LEVEL_COLORS[index]}
                    data-testid={`inspector-skill-cube-${skillId}-${tier}`}
                    disabled={!canSelectSkillTier(
                      team,
                      player.number,
                      skillId,
                      tier,
                      rules,
                    )}
                    onclick={() => selectSkillTier(player.number, skillId, tier)}
                  >
                    {getSkillStepCost(rules, tier)}
                  </button>
                {/each}
              </div>
            </div>
          {/each}
        {/if}
      </div>
  {/if}
</section>
