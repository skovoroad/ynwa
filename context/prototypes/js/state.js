/* Centralized prototype state and selectors */
(function (App) {
  'use strict';

  const { TEMPLATES } = App.Config;
  const { buildSampleTeams } = App.Model;

  const initialTeams = buildSampleTeams();

  const state = {
    teams: initialTeams,
    activeTeamId: initialTeams[0].id,
    activeTacticId: null,
    activeVersionId: null,
    selectedPlayerNum: 9,
    openHandlers: ['i_have_ball'],
    aiPanelOpen: true,
    inspectorSections: { skills: true, ai: true },
    pitchMode: 'base_attack',
    rightTab: 'handlers', // 'handlers' | 'preamble'
    skillsViewMode: 'by_player', // 'by_player' | 'by_skill'
    selectedSkillId: 'speed_rate',
    dirty: false,
    hoverCell: null,
    createTemplateId: TEMPLATES[0].id,
    modalTemplateId: TEMPLATES[0].id,
    isDemoMatch: false,
  };

  const matchSelection = {
    leftTeamId: initialTeams[0].id,
    rightTeamId: initialTeams[1].id,
    leftSearch: '',
    rightSearch: '',
  };

  // Built-in opponents catalog (kept for demo match compatibility)
  const BUILTIN_OPPONENTS = initialTeams;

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
    return state.teams;
  }

  function getMatchPair() {
    const teamA = state.teams.find((t) => t.id === matchSelection.leftTeamId) || state.teams[0];
    const teamB = state.teams.find((t) => t.id === matchSelection.rightTeamId) || state.teams[1] || state.teams[0];
    return {
      teamA,
      tacA: teamA.tactics[0],
      teamB,
      tacB: teamB.tactics[0],
    };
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

