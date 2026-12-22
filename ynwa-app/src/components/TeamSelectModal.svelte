<script lang="ts">
  import { listTeams } from '../api/teams';
  import type { TeamSummary } from '../api/types';
  import { messages } from '../i18n';
  import { formatApiError } from '../i18n/errors';
  import TeamPickerColumn from './TeamPickerColumn.svelte';

  interface Props {
    open: boolean;
    onclose?: () => void;
    onselect?: (team: TeamSummary) => void;
  }

  let { open, onclose, onselect }: Props = $props();

  let teams = $state<TeamSummary[]>([]);
  let loading = $state(false);
  let errorMessage = $state<string | null>(null);
  let selectedTeamId = $state<string | null>(null);
  let search = $state('');
  let requestCounter = 0;

  let filteredTeams = $derived.by(() => {
    const normalized = search.trim().toLowerCase();
    return teams.filter((team) =>
      team.display_name.toLowerCase().includes(normalized),
    );
  });

  let selectedTeam = $derived(
    filteredTeams.find((team) => team.team_id === selectedTeamId),
  );
  let canConfirm = $derived(
    !loading && !errorMessage && selectedTeam !== undefined,
  );

  $effect(() => {
    requestCounter += 1;
    if (!open) {
      return;
    }

    const requestId = requestCounter;
    search = '';
    loading = true;
    errorMessage = null;
    teams = [];

    listTeams()
      .then((loaded) => {
        if (requestId !== requestCounter) {
          return;
        }
        teams = loaded;
        if (
          !selectedTeamId ||
          !loaded.some((team) => team.team_id === selectedTeamId)
        ) {
          selectedTeamId = loaded[0]?.team_id ?? null;
        }
        loading = false;
      })
      .catch((error) => {
        if (requestId !== requestCounter) {
          return;
        }
        teams = [];
        selectedTeamId = null;
        errorMessage = formatApiError(error, messages.teamSelect.errors);
        loading = false;
      });
  });

  $effect(() => {
    if (loading || errorMessage || filteredTeams.length === 0) {
      return;
    }
    if (!filteredTeams.some((team) => team.team_id === selectedTeamId)) {
      selectedTeamId = filteredTeams[0].team_id;
    }
  });

  function close() {
    onclose?.();
  }

  function confirmSelected() {
    if (!canConfirm || !selectedTeam) {
      return;
    }
    onselect?.(selectedTeam);
  }

  function confirmTeam(teamId: string) {
    const team = filteredTeams.find((candidate) => candidate.team_id === teamId);
    if (!team) {
      return;
    }
    selectedTeamId = teamId;
    onselect?.(team);
  }

  function handleKeydown(event: KeyboardEvent) {
    if (!open) {
      return;
    }
    if (event.key === 'Escape') {
      close();
    }
  }

  function handleBackdropClick(event: MouseEvent) {
    if (event.target === event.currentTarget) {
      close();
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

{#if open}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div
    class="modal-backdrop open"
    data-testid="team-select-backdrop"
    role="presentation"
    onclick={handleBackdropClick}
  >
    <div
      class="dialog-card modal-surface modal-ide"
      data-testid="team-select-dialog"
      role="dialog"
      aria-modal="true"
      aria-label={messages.teamSelect.title}
    >
      <button
        class="btn-ghost modal-close-btn modal-close-corner"
        data-testid="team-select-close-btn"
        aria-label={messages.teamSelect.closeLabel}
        onclick={close}
      >
        ✕
      </button>

      <div class="modal-body">
        <TeamPickerColumn
          {teams}
          {loading}
          hasError={errorMessage !== null}
          {selectedTeamId}
          bind:search
          searchPlaceholder={messages.teamSelect.searchPlaceholder}
          searchAriaLabel={messages.teamSelect.searchLabel}
          emptyText={messages.teamSelect.noTeams}
          noResultsText={messages.teamSelect.noSearchResults}
          pickerTestId="team-select-picker"
          searchTestId="team-select-search"
          listTestId="team-select-list"
          onselect={(teamId) => (selectedTeamId = teamId)}
          onconfirm={confirmTeam}
          onsearchsubmit={confirmSelected}
        />

        <div class="modal-footer">
          {#if errorMessage}
            <div
              class="modal-error"
              data-testid="team-select-error"
              role="alert"
            >
              {errorMessage}
            </div>
          {/if}
          <div class="modal-footer-actions">
            <button
              class="btn-ide-primary btn-modal-primary"
              data-testid="team-select-confirm-btn"
              disabled={!canConfirm}
              onclick={confirmSelected}
            >
              {messages.teamSelect.confirm}
            </button>
            <button
              class="btn-ghost"
              data-testid="team-select-cancel-btn"
              onclick={close}
            >
              {messages.teamSelect.cancel}
            </button>
          </div>
        </div>
      </div>
    </div>
  </div>
{/if}
