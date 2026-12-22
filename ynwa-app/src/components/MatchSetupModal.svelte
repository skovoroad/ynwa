<script lang="ts">
  import { listTeams } from '../api/teams';
  import {
    isApiError,
    type ApiErrorCode,
    type TeamSummary,
  } from '../api/types';
  import { messages } from '../i18n';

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

  const knownErrorMessages: Record<ApiErrorCode, string> = {
    STORAGE_ERROR: messages.matchSetup.errors.STORAGE_ERROR,
    SIMULATION_ERROR: messages.matchSetup.errors.SIMULATION_ERROR,
    NOT_IMPLEMENTED: messages.matchSetup.errors.NOT_IMPLEMENTED,
  };

  function errorMessageFor(error: unknown): string {
    if (isApiError(error) && error.code in knownErrorMessages) {
      return knownErrorMessages[error.code as ApiErrorCode];
    }
    return messages.matchSetup.errors.unknown;
  }

  function applyInitialSelections(loaded: TeamSummary[]) {
    const ids = loaded.map((team) => team.team_id);
    if (!homeTeamId || !ids.includes(homeTeamId)) {
      homeTeamId = loaded[0]?.team_id ?? null;
    }
    if (!awayTeamId || !ids.includes(awayTeamId)) {
      awayTeamId = loaded[1]?.team_id ?? loaded[0]?.team_id ?? null;
    }
  }

  function filterTeams(query: string): TeamSummary[] {
    const normalized = query.trim().toLowerCase();
    return teams.filter((team) =>
      team.display_name.toLowerCase().includes(normalized),
    );
  }

  let filteredHome = $derived(filterTeams(homeSearch));
  let filteredAway = $derived(filterTeams(awaySearch));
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
        errorMessage = errorMessageFor(error);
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
        class="btn-ghost modal-close-btn modal-ucl-close"
        data-testid="match-setup-close-btn"
        aria-label={messages.matchSetup.closeLabel}
        onclick={close}
      >
        ✕
      </button>

      <div class="modal-ucl-body">
        <div class="match-pickers">
          <div class="side-picker" data-testid="home-picker">
            <span class="side-label" data-testid="home-label">{messages.matchSetup.homeLabel}</span>
            <input
              class="ucl-search-input"
              data-testid="home-search"
              type="text"
              autocomplete="off"
              placeholder={messages.matchSetup.searchPlaceholder}
              aria-label={messages.matchSetup.searchHomeLabel}
              bind:value={homeSearch}
            />
            <div class="opponent-list" data-testid="home-list">
              {#if loading}
                <!-- Loading is a logical state without an animated spinner. -->
              {:else if teams.length === 0}
                {#if !errorMessage}
                  <div class="empty-search-state">
                    {messages.matchSetup.noTeams}
                  </div>
                {/if}
              {:else if filteredHome.length === 0}
                <div class="empty-search-state">
                  {messages.matchSetup.noSearchResults}
                </div>
              {:else}
                {#each filteredHome as team (team.team_id)}
                  <button
                    class="opponent-item"
                    class:selected={team.team_id === homeTeamId}
                    onclick={() => (homeTeamId = team.team_id)}
                  >
                    <span class="opponent-name">{team.display_name}</span>
                  </button>
                {/each}
              {/if}
            </div>
          </div>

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

          <div class="side-picker" data-testid="away-picker">
            <span class="side-label" data-testid="away-label">{messages.matchSetup.awayLabel}</span>
            <input
              class="ucl-search-input"
              data-testid="away-search"
              type="text"
              autocomplete="off"
              placeholder={messages.matchSetup.searchPlaceholder}
              aria-label={messages.matchSetup.searchAwayLabel}
              bind:value={awaySearch}
            />
            <div class="opponent-list" data-testid="away-list">
              {#if loading}
                <!-- Loading is a logical state without an animated spinner. -->
              {:else if teams.length === 0}
                {#if !errorMessage}
                  <div class="empty-search-state">
                    {messages.matchSetup.noTeams}
                  </div>
                {/if}
              {:else if filteredAway.length === 0}
                <div class="empty-search-state">
                  {messages.matchSetup.noSearchResults}
                </div>
              {:else}
                {#each filteredAway as team (team.team_id)}
                  <button
                    class="opponent-item"
                    class:selected={team.team_id === awayTeamId}
                    onclick={() => (awayTeamId = team.team_id)}
                  >
                    <span class="opponent-name">{team.display_name}</span>
                  </button>
                {/each}
              {/if}
            </div>
          </div>
        </div>

        <div class="ucl-footer">
          {#if errorMessage}
            <div
              class="match-setup-error"
              data-testid="match-setup-error"
              role="alert"
            >
              {errorMessage}
            </div>
          {/if}
          <div class="ucl-footer-actions">
            <button
              class="btn-ucl-primary btn-start-match"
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
