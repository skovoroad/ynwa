/* Screens 1 (Home) and 5B (Demo Match Intro) */
(function (App) {
  'use strict';

  const { buildSampleTeams } = App.Model;
  const { state } = App.State;
  const { $, openHelpModal } = App.UI;

  function render() {
    const count = state.teams.length;
    const countPill = $('home-team-count');
    const protoBtn = $('btn-proto-toggle-teams');

    countPill.textContent = String(count);
    countPill.style.opacity = count === 0 ? '0.45' : '1';
    protoBtn.textContent = count === 0
      ? 'Прототип: 0 команд -> загрузить 4'
      : `Прототип: ${count} команд -> сбросить в 0`;
  }

  function openDemoIntro(origin = 'home') {
    state.isDemoMatch = true;
    state.matchOrigin = origin;
    App.Router.showScreen('demo-intro');
  }

  function launchDemoMatch() {
    state.isDemoMatch = true;
    App.Router.showScreen('match');
  }

  function init() {
    $('btn-home-create').addEventListener('click', () => App.Router.showScreen('create'));
    $('btn-home-select').addEventListener('click', () => App.Router.showScreen('select'));
    $('btn-home-play').addEventListener('click', () => {
      state.isDemoMatch = false;
      state.matchOrigin = 'match-setup';
      App.Router.showScreen('match-setup');
    });

    $('link-home-demo').addEventListener('click', () => openDemoIntro('home'));
    $('btn-demo-intro-start').addEventListener('click', launchDemoMatch);
    $('btn-demo-intro-cancel').addEventListener('click', () => App.Router.showScreen(state.matchOrigin || 'home'));
    $('link-home-howto').addEventListener('click', () => openHelpModal('howto'));

    $('btn-proto-toggle-teams').addEventListener('click', () => {
      if (state.teams.length === 0) {
        state.teams = buildSampleTeams();
        state.activeTeamId = state.teams[0].id;
      } else {
        state.teams = [];
        state.activeTeamId = null;
      }
      render();
    });
  }

  App.HomeScreen = { init, render, openDemoIntro };
})(window.YNWA = window.YNWA || {});

