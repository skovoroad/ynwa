/* Application router, global shortcuts, resize handling, and bootstrap */
(function (App) {
  'use strict';

  const { state } = App.State;
  const { $, $$, closeHelpModal, initHelpModal, initTooltip } = App.UI;

  function isScreenActive(id) {
    const el = $(`screen-${id}`);
    return Boolean(el && el.classList.contains('active'));
  }

  function showScreen(id) {
    $$('.screen').forEach((el) => el.classList.remove('active'));
    $(`screen-${id}`).classList.add('active');

    if (id === 'home') App.HomeScreen.render();
    if (id === 'create') App.TeamsScreen.renderCreate();
    if (id === 'select') App.TeamsScreen.renderSelect();
    if (id === 'editor') {
      App.EditorScreen.render();
      requestAnimationFrame(App.TacticalPitch.resize);
    }
    if (id === 'match-setup') App.MatchSetupScreen.render();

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
        if (isScreenActive('demo-intro')) {
          showScreen(state.matchOrigin || 'home');
          return;
        }
        if (isScreenActive('create')) {
          showScreen(state.createOrigin || 'select');
          return;
        }
        if (['select', 'match-setup'].some(isScreenActive)) {
          showScreen('home');
        }
      }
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
    App.HomeScreen.init();
    App.TeamsScreen.init();
    App.EditorScreen.init();
    App.MatchSetupScreen.init();
    App.MatchScreen.init();
    initGlobalShortcuts();

    App.HomeScreen.render();
  }

  App.Router = { showScreen, isScreenActive };

  bootstrap();
})(window.YNWA = window.YNWA || {});

