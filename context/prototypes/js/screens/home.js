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

  function openHowToPlay() {
    App.Router.openHomeModal('modal-how-to-play');
  }

  function launchDemoMatch() {
    state.isDemoMatch = true;
    App.Router.showScreen('match');
  }

  function init() {
    $('btn-home-select').addEventListener('click', () => App.TeamsScreen.openModal());
    $('btn-home-play').addEventListener('click', () => {
      state.isDemoMatch = false;
      App.MatchSetupScreen.openModal();
    });
    $('btn-home-howto').addEventListener('click', openHowToPlay);

    $('link-home-demo').addEventListener('click', launchDemoMatch);
    $('btn-close-how-to-play').addEventListener('click', () => App.Router.closeHomeModals());
    $('btn-ok-how-to-play').addEventListener('click', () => App.Router.closeHomeModals());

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

  App.HomeScreen = { init, render, launchDemoMatch };
})(window.YNWA = window.YNWA || {});

