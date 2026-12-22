/* Application router, modal overlay manager, global shortcuts, and bootstrap */
(function (App) {
  'use strict';

  const { $, $$, closeHelpModal, initHelpModal, initTooltip } = App.UI;

  const OVERLAY_MODAL_IDS = ['modal-teams', 'modal-match-setup', 'modal-how-to-play'];

  function isScreenActive(id) {
    const el = $(`screen-${id}`);
    return Boolean(el && el.classList.contains('active'));
  }

  function closeModals() {
    OVERLAY_MODAL_IDS.forEach((id) => {
      const el = $(id);
      if (el) el.classList.remove('open');
    });
  }

  function openModal(modalId, { keepScreen = false } = {}) {
    if (!keepScreen && !isScreenActive('home')) showScreen('home');
    closeModals();
    const el = $(modalId);
    if (el) el.classList.add('open');
  }

  function showScreen(id) {
    closeModals();
    $$('.screen').forEach((el) => el.classList.remove('active'));
    $(`screen-${id}`).classList.add('active');

    if (id === 'home') App.HomeScreen.render();
    if (id === 'editor') {
      App.EditorScreen.render();
      requestAnimationFrame(() => {
        App.TacticalPitch.resize();
      });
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

      if ((e.ctrlKey || e.metaKey) && isScreenActive('editor') && ['1', '2'].includes(e.key)) {
        e.preventDefault();
        const tabs = { '1': 'handlers', '2': 'preamble' };
        App.EditorScreen.setRightTab(tabs[e.key]);
        return;
      }

      if (e.key === ' ' && isScreenActive('match')) {
        e.preventDefault();
        App.MatchScreen.togglePauseOrReplay();
        return;
      }

      if ($('modal-how-to-play').classList.contains('open') && (e.key === 'ArrowLeft' || e.key === 'ArrowRight')) {
        e.preventDefault();
        App.HomeScreen.stepGuide(e.key === 'ArrowLeft' ? -1 : 1);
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
        if ($('modal-skills').classList.contains('open')) {
          App.EditorScreen.closeSkillsModal();
          return;
        }
        if (OVERLAY_MODAL_IDS.some((id) => $(id).classList.contains('open'))) {
          closeModals();
        }
      }
    });
  }

  function initOverlayBackdrops() {
    OVERLAY_MODAL_IDS.forEach((id) => {
      const backdrop = $(id);
      if (!backdrop) return;
      backdrop.addEventListener('click', (e) => {
        if (e.target === backdrop) closeModals();
      });
    });
  }

  function bootstrap() {
    window.addEventListener('resize', () => {
      if (isScreenActive('editor')) {
        App.TacticalPitch.resize();
      }
      if (isScreenActive('match')) App.MatchScreen.resize();
    });

    initHelpModal();
    initTooltip();
    initOverlayBackdrops();
    App.HomeScreen.init();
    App.TeamsScreen.init();
    App.EditorScreen.init();
    App.MatchSetupScreen.init();
    App.MatchScreen.init();
    initGlobalShortcuts();

    App.HomeScreen.render();
  }

  App.Router = { showScreen, isScreenActive, openModal, closeModals };

  bootstrap();
})(window.YNWA = window.YNWA || {});

