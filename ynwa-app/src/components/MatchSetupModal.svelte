<script lang="ts">
  import { listTeams } from '../api/teams';
  import {
    isApiError,
    type ApiErrorCode,
    type TeamSummary,
  } from '../api/types';
  import { ru } from '../i18n';

  interface Props {
    open: boolean;
    onclose?: () => void;
  }

  let { open, onclose }: Props = $props();

  let teams = $state<TeamSummary[]>([]);
  let loading = $state(false);
  let errorMessage = $state<string | null>(null);
  let homeTeamId = $state<string | null>(null);
  let awayTeamId = $state<string | null>(null);
  let homeSearch = $state('');
  let awaySearch = $state('');

  let requestCounter = 0;

  const knownErrorMessages: Record<ApiErrorCode, string> = {
    STORAGE_ERROR: ru.matchSetup.errors.STORAGE_ERROR,
    NOT_IMPLEMENTED: ru.matchSetup.errors.NOT_IMPLEMENTED,
  };

  function errorMessageFor(error: unknown): string {
    if (isApiError(error) && error.code in knownErrorMessages) {
      return knownErrorMessages[error.code as ApiErrorCode];
    }
    return ru.matchSetup.errors.unknown;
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
      role="dialog"
      aria-modal="true"
      aria-label={ru.matchSetup.title}
    >
      <button
        class="btn-ghost modal-close-btn modal-ucl-close"
        aria-label={ru.matchSetup.closeLabel}
        onclick={close}
      >
        ✕
      </button>

      <div class="modal-ucl-body">
        <div class="match-pickers">
          <div class="side-picker" data-testid="home-picker">
            <span class="side-label">{ru.matchSetup.homeLabel}</span>
            <input
              class="ucl-search-input"
              type="text"
              autocomplete="off"
              placeholder={ru.matchSetup.searchPlaceholder}
              aria-label={ru.matchSetup.searchHomeLabel}
              bind:value={homeSearch}
            />
            <div class="opponent-list">
              {#if loading}
                <!-- Loading is a logical state without an animated spinner. -->
              {:else if teams.length === 0}
                {#if !errorMessage}
                  <div class="empty-search-state">
                    {ru.matchSetup.noTeams}
                  </div>
                {/if}
              {:else if filteredHome.length === 0}
                <div class="empty-search-state">
                  {ru.matchSetup.noSearchResults}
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
              aria-label={ru.matchSetup.swapLabel}
              onclick={swapSides}
            >
              ⇄
            </button>
          </div>

          <div class="side-picker" data-testid="away-picker">
            <span class="side-label">{ru.matchSetup.awayLabel}</span>
            <input
              class="ucl-search-input"
              type="text"
              autocomplete="off"
              placeholder={ru.matchSetup.searchPlaceholder}
              aria-label={ru.matchSetup.searchAwayLabel}
              bind:value={awaySearch}
            />
            <div class="opponent-list">
              {#if loading}
                <!-- Loading is a logical state without an animated spinner. -->
              {:else if teams.length === 0}
                {#if !errorMessage}
                  <div class="empty-search-state">
                    {ru.matchSetup.noTeams}
                  </div>
                {/if}
              {:else if filteredAway.length === 0}
                <div class="empty-search-state">
                  {ru.matchSetup.noSearchResults}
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
            <div class="match-setup-error" role="alert">{errorMessage}</div>
          {/if}
          <div class="ucl-footer-actions">
            <button
              class="btn-ucl-primary btn-start-match"
              disabled={!canStart}
              onclick={() => {}}
            >
              {ru.matchSetup.startMatch}
            </button>
            <button class="btn-ghost btn-ucl-back" onclick={close}>
              {ru.matchSetup.cancel}
            </button>
          </div>
        </div>
      </div>
    </div>
  </div>
{/if}
