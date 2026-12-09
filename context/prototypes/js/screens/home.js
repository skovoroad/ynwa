/* Screen 1: Home Hub and How-to-Play Carousel Modal */
(function (App) {
  'use strict';

  const { buildSampleTeams } = App.Model;
  const { state } = App.State;
  const { $, $$ } = App.UI;

  const GUIDE_SLIDES_COUNT = 4;
  let guideIndex = 0;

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

  function renderGuideSlide() {
    $$('#modal-how-to-play .guide-slide').forEach((slide, i) => {
      const active = i === guideIndex;
      slide.hidden = !active;
      slide.classList.toggle('active', active);
    });
    $$('#guide-dots .guide-dot').forEach((dot, i) => {
      dot.classList.toggle('active', i === guideIndex);
    });
    $('guide-step-counter').textContent = `${guideIndex + 1} / ${GUIDE_SLIDES_COUNT}`;
    $('btn-guide-prev').disabled = guideIndex === 0;
    $('btn-guide-next').disabled = guideIndex === GUIDE_SLIDES_COUNT - 1;
  }

  function stepGuide(delta) {
    const next = Math.max(0, Math.min(GUIDE_SLIDES_COUNT - 1, guideIndex + delta));
    if (next !== guideIndex) {
      guideIndex = next;
      renderGuideSlide();
    }
  }

  function openHowToPlay() {
    guideIndex = 0;
    renderGuideSlide();
    App.Router.openModal('modal-how-to-play');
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

    $('btn-guide-prev').addEventListener('click', () => stepGuide(-1));
    $('btn-guide-next').addEventListener('click', () => stepGuide(1));
    $$('#guide-dots .guide-dot').forEach((dot) => {
      dot.addEventListener('click', () => {
        guideIndex = Number(dot.dataset.slide);
        renderGuideSlide();
      });
    });

    $('btn-close-how-to-play').addEventListener('click', () => App.Router.closeModals());
    $('btn-ok-how-to-play').addEventListener('click', () => App.Router.closeModals());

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

  App.HomeScreen = { init, render, launchDemoMatch, stepGuide };
})(window.YNWA = window.YNWA || {});

