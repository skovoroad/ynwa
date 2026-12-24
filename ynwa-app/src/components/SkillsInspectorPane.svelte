<script lang="ts">
  import type { TeamDetails } from '../api/types';
  import { messages } from '../i18n';
  import {
    SKILL_IDS,
    buildSkillSegments,
    getSkillColor,
  } from '../editor/skillsModel';

  interface Props {
    team: TeamDetails;
    selectedPlayerNumber: number;
    onEdit?: () => void;
  }

  let { team, selectedPlayerNumber, onEdit }: Props = $props();

  let open = $state(true);

  let player = $derived(
    team.players.find(
      (candidate) => candidate.number === selectedPlayerNumber,
    ),
  );
  let title = $derived(
    messages.editor.skills.sectionTitle(selectedPlayerNumber),
  );
</script>

<div class="inspector-accordion" data-testid="inspector-skills-pane">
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
    {#if open && player}
      <div class="inspector-skills-list" data-testid="inspector-skills-list">
        {#each SKILL_IDS as skillId (skillId)}
          {@const value = player.static_attributes[skillId]}
          {@const color = getSkillColor(value)}
          <div
            class="inspector-skill-row"
            data-testid={`inspector-skill-row-${skillId}`}
          >
            <span class="inspector-skill-name">
              {messages.editor.skills.items[skillId].name}
            </span>
            <span class="inspector-skill-bars">
              {#each buildSkillSegments(value) as segment (segment.tier)}
                <span
                  class={`inspector-skill-bar${segment.filled ? ' filled' : ''}`}
                  data-testid="inspector-skill-bar"
                  style:--bar-color={segment.color}
                ></span>
              {/each}
            </span>
            <span
              class="inspector-skill-val"
              data-testid={`inspector-skill-val-${skillId}`}
              style:--bar-val-color={color}
            >
              {value}
            </span>
          </div>
        {/each}
      </div>
      <div class="inspector-skills-actions">
        <button
          type="button"
          class="btn-ghost inspector-edit-skills-btn"
          data-testid="inspector-edit-skills"
          onclick={() => onEdit?.()}
        >
          {messages.editor.skills.edit}
        </button>
      </div>
    {/if}
  </section>
</div>
