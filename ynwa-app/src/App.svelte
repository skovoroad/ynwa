<script lang="ts">
  import HomeScreen from './components/HomeScreen.svelte';
  import MatchScreen from './components/MatchScreen.svelte';
  import EditorScreen from './components/EditorScreen.svelte';
  import type { TeamSummary } from './api/types';

  type Screen =
    | { kind: 'home' }
    | { kind: 'match'; homeTeam: TeamSummary; awayTeam: TeamSummary }
    | { kind: 'editor'; team: TeamSummary };

  let screen = $state<Screen>({ kind: 'home' });

  function startMatch(selection: { homeTeam: TeamSummary; awayTeam: TeamSummary }) {
    screen = { kind: 'match', ...selection };
  }

  function openEditor(team: TeamSummary) {
    screen = { kind: 'editor', team };
  }

  function exitMatch() {
    screen = { kind: 'home' };
  }

  function exitEditor() {
    screen = { kind: 'home' };
  }
</script>

{#if screen.kind === 'home'}
  <HomeScreen onstart={startMatch} onedit={openEditor} />
{:else if screen.kind === 'match'}
  <MatchScreen
    homeTeam={screen.homeTeam}
    awayTeam={screen.awayTeam}
    onexit={exitMatch}
  />
{:else}
  <EditorScreen team={screen.team} onexit={exitEditor} />
{/if}
