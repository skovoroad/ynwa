<script lang="ts">
  import { listTeams } from '../api/teams';
  import type { TeamSummary } from '../api/types';
  import { messages } from '../i18n';
  import { formatApiError } from '../i18n/errors';
  import TeamPickerColumn from './TeamPickerColumn.svelte';

  interface MatchStartSelection {
    homeTeam: TeamSummary;
    awayTeam: TeamSummary;
  }

  interface Props {
    open: boolean;
    onclose?: () => void;
    onstart?: (selection: MatchStartSelection) => void;
  }

  let { open, onclose, onstart }: Props = $props();

  let teams = $state<TeamSummary[]>([]);
  let loading = $state(false);
  let errorMessage = $state<string | null>(null);
  let homeTeamId = $state<string | null>(null);
  let awayTeamId = $state<string | null>(null);
  let homeSearch = $state('');
  let awaySearch = $state('');

  let requestCounter = 0;

  function applyInitialSelections(loaded: TeamSummary[]) {
    const ids = loaded.map((team) => team.team_id);
    if (!homeTeamId || !ids.includes(homeTeamId)) {
      homeTeamId = loaded[0]?.team_id ?? null;
    }
    if (!awayTeamId || !ids.includes(awayTeamId)) {
      awayTeamId = loaded[1]?.team_id ?? loaded[0]?.team_id ?? null;
    }
  }

  let canStart = $derived(
    !loading &&
      !errorMessage &&
      teams.some((team) => team.team_id === homeTeamId) &&
      teams.some((team) => team.team_id === awayTeamId),
  );

  $effect(() => {
    requestCounter += 1;
    if (!open) {
      return;
    }

    const requestId = requestCounter;
    loading = true;
    errorMessage = null;
    teams = [];

    listTeams()
      .then((loaded) => {
        if (requestId !== requestCounter) {
          return;
        }
        teams = loaded;
        applyInitialSelections(loaded);
        loading = false;
      })
      .catch((error) => {
        if (requestId !== requestCounter) {
          return;
        }
        teams = [];
        applyInitialSelections([]);
        errorMessage = formatApiError(error, messages.matchSetup.errors);
        loading = false;
      });
  });

  function swapSides() {
    const previousHome = homeTeamId;
    homeTeamId = awayTeamId;
    awayTeamId = previousHome;
  }

  function close() {
    onclose?.();
  }

  function start() {
    const homeTeam = teams.find((team) => team.team_id === homeTeamId);
    const awayTeam = teams.find((team) => team.team_id === awayTeamId);
    if (!homeTeam || !awayTeam) {
      return;
    }
    onstart?.({ homeTeam, awayTeam });
    close();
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
    data-testid="match-setup-backdrop"
    role="presentation"
    onclick={handleBackdropClick}
  >
    <div
      class="dialog-card modal-surface modal-ucl"
      data-testid="match-setup-dialog"
      role="dialog"
      aria-modal="true"
      aria-label={messages.matchSetup.title}
    >
      <button
        class="btn-ghost modal-close-btn modal-close-corner"
        data-testid="match-setup-close-btn"
        aria-label={messages.matchSetup.closeLabel}
        onclick={close}
      >
        ✕
      </button>

      <div class="modal-body">
        <div class="match-pickers">
          <TeamPickerColumn
            label={messages.matchSetup.homeLabel}
            {teams}
            {loading}
            hasError={errorMessage !== null}
            selectedTeamId={homeTeamId}
            bind:search={homeSearch}
            searchPlaceholder={messages.matchSetup.searchPlaceholder}
            searchAriaLabel={messages.matchSetup.searchHomeLabel}
            emptyText={messages.matchSetup.noTeams}
            noResultsText={messages.matchSetup.noSearchResults}
            pickerTestId="home-picker"
            labelTestId="home-label"
            searchTestId="home-search"
            listTestId="home-list"
            onselect={(teamId) => (homeTeamId = teamId)}
          />

          <div class="vs-col">
            <button
              class="btn-swap-sides"
              data-testid="match-setup-swap-btn"
              aria-label={messages.matchSetup.swapLabel}
              onclick={swapSides}
            >
              ⇄
            </button>
          </div>

          <TeamPickerColumn
            label={messages.matchSetup.awayLabel}
            {teams}
            {loading}
            hasError={errorMessage !== null}
            selectedTeamId={awayTeamId}
            bind:search={awaySearch}
            searchPlaceholder={messages.matchSetup.searchPlaceholder}
            searchAriaLabel={messages.matchSetup.searchAwayLabel}
            emptyText={messages.matchSetup.noTeams}
            noResultsText={messages.matchSetup.noSearchResults}
            pickerTestId="away-picker"
            labelTestId="away-label"
            searchTestId="away-search"
            listTestId="away-list"
            onselect={(teamId) => (awayTeamId = teamId)}
          />
        </div>

        <div class="modal-footer">
          {#if errorMessage}
            <div
              class="modal-error"
              data-testid="match-setup-error"
              role="alert"
            >
              {errorMessage}
            </div>
          {/if}
          <div class="modal-footer-actions">
            <button
              class="btn-ucl-primary btn-modal-primary"
              data-testid="match-setup-start-btn"
              disabled={!canStart}
              onclick={start}
            >
              {messages.matchSetup.startMatch}
            </button>
            <button
              class="btn-ghost btn-ucl-back"
              data-testid="match-setup-cancel-btn"
              onclick={close}
            >
              {messages.matchSetup.cancel}
            </button>
          </div>
        </div>
      </div>
    </div>
  </div>
{/if}
