<script lang="ts">
  import type { TeamSummary } from '../api/types';

  interface Props {
    label?: string;
    teams: TeamSummary[];
    loading: boolean;
    hasError: boolean;
    selectedTeamId: string | null;
    search?: string;
    searchPlaceholder: string;
    searchAriaLabel: string;
    emptyText: string;
    noResultsText: string;
    pickerTestId: string;
    labelTestId?: string;
    searchTestId: string;
    listTestId: string;
    onselect: (teamId: string) => void;
    onconfirm?: (teamId: string) => void;
    onsearchsubmit?: () => void;
  }

  let {
    label,
    teams,
    loading,
    hasError,
    selectedTeamId,
    search = $bindable(''),
    searchPlaceholder,
    searchAriaLabel,
    emptyText,
    noResultsText,
    pickerTestId,
    labelTestId,
    searchTestId,
    listTestId,
    onselect,
    onconfirm,
    onsearchsubmit,
  }: Props = $props();

  let filteredTeams = $derived.by(() => {
    const normalized = search.trim().toLowerCase();
    return teams.filter((team) =>
      team.display_name.toLowerCase().includes(normalized),
    );
  });

  function handleSearchKeydown(event: KeyboardEvent) {
    if (event.key !== 'Enter' || event.isComposing) {
      return;
    }
    onsearchsubmit?.();
  }
</script>

<div class="side-picker" data-testid={pickerTestId}>
  {#if label}
    <span class="side-label" data-testid={labelTestId}>{label}</span>
  {/if}
  <input
    class="picker-search-input"
    data-testid={searchTestId}
    type="text"
    autocomplete="off"
    placeholder={searchPlaceholder}
    aria-label={searchAriaLabel}
    bind:value={search}
    onkeydown={handleSearchKeydown}
  />
  <div class="opponent-list" data-testid={listTestId}>
    {#if loading}
      <!-- Loading is a logical state without an animated spinner. -->
    {:else if teams.length === 0}
      {#if !hasError}
        <div class="empty-search-state">
          {emptyText}
        </div>
      {/if}
    {:else if filteredTeams.length === 0}
      <div class="empty-search-state">
        {noResultsText}
      </div>
    {:else}
      {#each filteredTeams as team (team.team_id)}
        <button
          class="opponent-item"
          class:selected={team.team_id === selectedTeamId}
          onclick={() => onselect(team.team_id)}
          ondblclick={() => onconfirm?.(team.team_id)}
        >
          <span class="opponent-name">{team.display_name}</span>
        </button>
      {/each}
    {/if}
  </div>
</div>
