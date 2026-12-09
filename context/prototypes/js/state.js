/* Centralized prototype state and selectors */
(function (App) {
  'use strict';

  const { TEMPLATES } = App.Config;
  const { buildSampleTeams } = App.Model;

  // Start with 0 own teams to demonstrate first-time onboarding (toggleable on Home)
  const state = {
    teams: [],
    activeTeamId: null,
    activeTacticId: null,
    activeVersionId: null,
    selectedPlayerNum: 9,
    activeHandlerId: 'i_have_ball',
    pitchMode: 'base_attack',
    dirty: false,
    hoverCell: null,
    createTemplateId: TEMPLATES[0].id,
    modalTemplateId: TEMPLATES[0].id,
    isDemoMatch: false,
  };

  const matchSelection = {
    mySide: 'home', // 'home' | 'away'
    myTeamId: 'arsenal',
    myTacticId: null,
    oppTeamId: 'bournemouth',
    oppSearch: '',
  };

  // Built-in opponents catalog (always available on Match Setup even with 0 own teams)
  const BUILTIN_OPPONENTS = buildSampleTeams();

  function getActiveTeam() {
    return state.teams.find((t) => t.id === state.activeTeamId) || state.teams[0];
  }

  function getActiveTactic() {
    const team = getActiveTeam();
    return team.tactics.find((t) => t.id === state.activeTacticId) || team.tactics[0];
  }

  function getPrimaryVersion(tactic) {
    return tactic.versions.find((v) => v.isPrimary) || tactic.versions[0];
  }

  function getActiveVersion() {
    const tactic = getActiveTactic();
    return tactic.versions.find((v) => v.id === state.activeVersionId) || getPrimaryVersion(tactic);
  }

  function getAvailableOpponents() {
    const ownIds = new Set(state.teams.map((t) => t.id));
    return [...state.teams, ...BUILTIN_OPPONENTS.filter((t) => !ownIds.has(t.id))];
  }

  function getMatchPair() {
    const opponents = getAvailableOpponents();
    const myTeam = state.teams.find((t) => t.id === matchSelection.myTeamId) || state.teams[0];
    const oppTeam = opponents.find((t) => t.id === matchSelection.oppTeamId) || opponents[1] || opponents[0];
    const myTac = myTeam.tactics.find((t) => t.id === matchSelection.myTacticId) || myTeam.tactics[0];
    const oppTac = oppTeam.tactics[0];
    if (matchSelection.mySide === 'home') {
      return { teamA: myTeam, tacA: myTac, teamB: oppTeam, tacB: oppTac };
    }
    return { teamA: oppTeam, tacA: oppTac, teamB: myTeam, tacB: myTac };
  }

  App.State = {
    state,
    matchSelection,
    BUILTIN_OPPONENTS,
    getActiveTeam,
    getActiveTactic,
    getPrimaryVersion,
    getActiveVersion,
    getAvailableOpponents,
    getMatchPair,
  };
})(window.YNWA = window.YNWA || {});

