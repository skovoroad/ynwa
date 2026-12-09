/* Application router, global shortcuts, resize handling, and bootstrap */
(function (App) {
  'use strict';

  const { state } = App.State;
  const { $, $$, closeHelpModal, initHelpModal, initTooltip } = App.UI;

  const HOME_MODAL_IDS = ['modal-teams', 'modal-match-setup', 'modal-how-to-play'];

  function isScreenActive(id) {
    const el = $(`screen-${id}`);
    return Boolean(el && el.classList.contains('active'));
  }

  function closeHomeModals() {
    HOME_MODAL_IDS.forEach((id) => {
      const el = $(id);
      if (el) el.classList.remove('open');
    });
  }

  function openHomeModal(modalId, { keepScreen = false } = {}) {
    if (!keepScreen && !isScreenActive('home')) showScreen('home');
    closeHomeModals();
    const el = $(modalId);
    if (el) el.classList.add('open');
  }

  function showScreen(id) {
    closeHomeModals();
    $$('.screen').forEach((el) => el.classList.remove('active'));
    $(`screen-${id}`).classList.add('active');

    if (id === 'home') App.HomeScreen.render();
    if (id === 'editor') {
      App.EditorScreen.render();
      requestAnimationFrame(App.TacticalPitch.resize);
    }

    if (id === 'match') {
      App.MatchScreen.start();
    } else {
      App.MatchScreen.stop();
    }
  }

  function initGlobalShortcuts() {
    window.addEventListener('keydown', (e) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 's') {
        if (isScreenActive('editor')) {
          e.preventDefault();
          App.EditorScreen.saveAndCompile();
        }
        return;
      }

      if (e.key === ' ' && isScreenActive('match')) {
        e.preventDefault();
        App.MatchScreen.togglePauseOrReplay();
        return;
      }

      if (isScreenActive('match') && (e.key === 'ArrowLeft' || e.key === 'ArrowRight')) {
        e.preventDefault();
        App.MatchScreen.scrubByDelta(e.key === 'ArrowLeft' ? -5 : 5);
        return;
      }

      if (e.key === 'Escape') {
        if ($('modal-help').classList.contains('open')) {
          closeHelpModal();
          return;
        }
        if ($('modal-new-tactic').classList.contains('open')) {
          App.EditorScreen.closeNewTacticModal();
          return;
        }
        if (HOME_MODAL_IDS.some((id) => $(id).classList.contains('open'))) {
          closeHomeModals();
        }
      }
    });
  }

  function initHomeModalBackdrops() {
    HOME_MODAL_IDS.forEach((id) => {
      const backdrop = $(id);
      if (!backdrop) return;
      backdrop.addEventListener('click', (e) => {
        if (e.target === backdrop) closeHomeModals();
      });
    });
  }

  function bootstrap() {
    $$('[data-nav]').forEach((btn) => {
      btn.addEventListener('click', () => showScreen(btn.dataset.nav));
    });

    window.addEventListener('resize', () => {
      if (isScreenActive('editor')) App.TacticalPitch.resize();
      if (isScreenActive('match')) App.MatchScreen.resize();
    });

    initHelpModal();
    initTooltip();
    initHomeModalBackdrops();
    App.HomeScreen.init();
    App.TeamsScreen.init();
    App.EditorScreen.init();
    App.MatchSetupScreen.init();
    App.MatchScreen.init();
    initGlobalShortcuts();

    App.HomeScreen.render();
  }

  App.Router = { showScreen, isScreenActive, openHomeModal, closeHomeModals };

  bootstrap();
})(window.YNWA = window.YNWA || {});

