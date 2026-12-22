<script lang="ts">
  import HomeScreen from './components/HomeScreen.svelte';
  import MatchScreen from './components/MatchScreen.svelte';
  import type { TeamSummary } from './api/types';

  type Screen =
    | { kind: 'home' }
    | { kind: 'match'; homeTeam: TeamSummary; awayTeam: TeamSummary };

  let screen = $state<Screen>({ kind: 'home' });

  function startMatch(selection: { homeTeam: TeamSummary; awayTeam: TeamSummary }) {
    screen = { kind: 'match', ...selection };
  }

  function exitMatch() {
    screen = { kind: 'home' };
  }
</script>

{#if screen.kind === 'home'}
  <HomeScreen onstart={startMatch} />
{:else}
  <MatchScreen
    homeTeam={screen.homeTeam}
    awayTeam={screen.awayTeam}
    onexit={exitMatch}
  />
{/if}
