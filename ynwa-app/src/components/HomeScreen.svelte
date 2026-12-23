<script lang="ts">
  import { tick } from 'svelte';
  import HeroPitchSvg from './HeroPitchSvg.svelte';
  import HowToPlayModal from './HowToPlayModal.svelte';
  import MatchSetupModal from './MatchSetupModal.svelte';
  import TeamSelectModal from './TeamSelectModal.svelte';
  import { messages } from '../i18n';
  import type { TeamSummary } from '../api/types';

  interface Props {
    onstart?: (selection: { homeTeam: TeamSummary; awayTeam: TeamSummary }) => void;
    onedit?: (team: TeamSummary) => void;
  }

  let { onstart, onedit }: Props = $props();

  let showHowToPlay = $state(false);
  let showMatchSetup = $state(false);
  let showTeamSelect = $state(false);
  let matchButton: HTMLButtonElement | undefined = $state();
  let myTeamsButton: HTMLButtonElement | undefined = $state();

  async function closeTeamSelect() {
    showTeamSelect = false;
    await tick();
    myTeamsButton?.focus();
  }

  async function closeMatchSetup() {
    showMatchSetup = false;
    await tick();
    matchButton?.focus();
  }

  function handleMatchStart(selection: { homeTeam: TeamSummary; awayTeam: TeamSummary }) {
    showMatchSetup = false;
    onstart?.(selection);
  }

  function handleTeamSelect(team: TeamSummary) {
    showTeamSelect = false;
    onedit?.(team);
  }
</script>

<main class="home-screen">
  <div class="brand-header">
    <h1 class="brand-title">
      Football<span class="brand-sep-blue">:</span><span class="brand-sep-green">:</span>Code
    </h1>
  </div>

  <div class="home-layout">
    <div class="home-hero-pitch" aria-hidden="true">
      <HeroPitchSvg />
    </div>

    <div class="home-card">
      <div class="home-menu">
        <button
          class="home-btn ide-path"
          data-testid="home-my-teams-btn"
          bind:this={myTeamsButton}
          onclick={() => (showTeamSelect = true)}
        >
          <span class="home-btn-title">{messages.home.myTeams}</span>
        </button>
        <button
          class="home-btn play-path"
          data-testid="home-match-btn"
          bind:this={matchButton}
          onclick={() => (showMatchSetup = true)}
        >
          <span class="home-btn-title">{messages.home.match}</span>
        </button>
      </div>

      <div class="home-menu-bottom">
        <button
          class="home-btn guide-path"
          data-testid="home-how-to-play-btn"
          onclick={() => (showHowToPlay = true)}
        >
          <span class="home-btn-title">{messages.home.howToPlay}</span>
        </button>
      </div>
    </div>
  </div>

  <HowToPlayModal
    open={showHowToPlay}
    onclose={() => (showHowToPlay = false)}
  />
  <MatchSetupModal
    open={showMatchSetup}
    onclose={closeMatchSetup}
    onstart={handleMatchStart}
  />
  <TeamSelectModal
    open={showTeamSelect}
    onclose={closeTeamSelect}
    onselect={handleTeamSelect}
  />
</main>
