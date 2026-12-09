/* Match Setup Modal (My Team vs Searchable Opponent, Home/Away Swap) */
(function (App) {
  'use strict';

  const { state, matchSelection, getPrimaryVersion, getAvailableOpponents } = App.State;
  const { $, escapeHtml } = App.UI;

  function renderMyTeamPicker() {
    const myTeamSel = $('match-my-team');
    myTeamSel.innerHTML = '';
    state.teams.forEach((t) => {
      const opt = document.createElement('option');
      opt.value = t.id;
      opt.textContent = t.name;
      opt.selected = t.id === matchSelection.myTeamId;
      myTeamSel.appendChild(opt);
    });

    const myTeam = state.teams.find((t) => t.id === matchSelection.myTeamId) || state.teams[0];
    matchSelection.myTeamId = myTeam.id;
    $('match-my-swatch').style.background = myTeam.color;

    const myTacSel = $('match-my-tactic');
    myTacSel.innerHTML = '';
    myTeam.tactics.forEach((tac) => {
      const opt = document.createElement('option');
      opt.value = tac.id;
      opt.textContent = tac.name;
      opt.selected = tac.id === matchSelection.myTacticId;
      myTacSel.appendChild(opt);
    });

    const myTac = myTeam.tactics.find((t) => t.id === matchSelection.myTacticId) || myTeam.tactics[0];
    matchSelection.myTacticId = myTac.id;

    const myPrimary = getPrimaryVersion(myTac);
    const myStatusEl = $('match-my-status');
    const myFixBtn = $('btn-fix-my-tactic');

    if (myPrimary.valid) {
      myStatusEl.className = 'version-pill ok';
      myStatusEl.textContent = `✓ ${myPrimary.name} · готова`;
      myFixBtn.hidden = true;
    } else {
      myStatusEl.className = 'version-pill err';
      myStatusEl.textContent = `! ${myPrimary.name} · ошибки (${myPrimary.errors.length})`;
      myFixBtn.hidden = false;
    }

    return myPrimary.valid;
  }

  function renderOpponentList(opponents) {
    const searchInput = $('input-opponent-search');
    if (searchInput.value !== matchSelection.oppSearch) {
      searchInput.value = matchSelection.oppSearch;
    }

    const oppTeam = opponents.find((t) => t.id === matchSelection.oppTeamId) || opponents[1] || opponents[0];
    matchSelection.oppTeamId = oppTeam.id;

    const query = matchSelection.oppSearch.trim().toLowerCase();
    const listEl = $('match-opponent-list');
    listEl.innerHTML = '';

    const filtered = opponents.filter((t) => t.name.toLowerCase().includes(query));
    if (filtered.length === 0) {
      listEl.innerHTML = '<div class="empty-search-state">Соперники не найдены</div>';
    } else {
      filtered.forEach((t) => {
        const ok = getPrimaryVersion(t.tactics[0]).valid;
        const item = document.createElement('div');
        item.className = 'opponent-item'
          + (t.id === oppTeam.id ? ' selected' : '')
          + (!ok ? ' invalid' : '');
        item.innerHTML = `
          <div class="opponent-item-left">
            <span class="opponent-swatch" style="background: ${t.color};"></span>
            <span class="opponent-name">${escapeHtml(t.name)}</span>
          </div>
          ${!ok ? '<span class="status-badge err" data-tooltip="У соперника ошибки компиляции в основной тактике">!</span>' : ''}
        `;
        item.addEventListener('click', () => {
          matchSelection.oppTeamId = t.id;
          render();
        });
        listEl.appendChild(item);
      });
    }

    return getPrimaryVersion(oppTeam.tactics[0]).valid;
  }

  function render() {
    const hasOwnTeams = state.teams.length > 0;
    const opponents = getAvailableOpponents();

    $('match-pickers').classList.toggle('swapped', matchSelection.mySide !== 'home');
    $('match-my-empty').hidden = hasOwnTeams;
    $('match-my-controls').hidden = !hasOwnTeams;
    $('btn-setup-demo-match').hidden = hasOwnTeams;

    const myValid = hasOwnTeams ? renderMyTeamPicker() : false;
    const oppValid = renderOpponentList(opponents);

    const warn = $('match-setup-warning');
    const startBtn = $('btn-start-match');

    if (!hasOwnTeams) {
      warn.textContent = '';
      startBtn.disabled = true;
    } else if (!myValid) {
      warn.textContent = 'Нельзя запустить матч: основная версия вашей тактики содержит ошибки.';
      startBtn.disabled = true;
    } else if (!oppValid) {
      warn.textContent = 'Нельзя запустить матч: у выбранного соперника ошибки компиляции в основной тактике.';
      startBtn.disabled = true;
    } else {
      warn.textContent = '';
      startBtn.disabled = false;
    }
  }

  function openModal({ keepScreen = false } = {}) {
    render();
    App.Router.openModal('modal-match-setup', { keepScreen });
  }

  function init() {
    $('btn-close-match-setup').addEventListener('click', () => App.Router.closeModals());
    $('btn-cancel-match-setup').addEventListener('click', () => App.Router.closeModals());

    $('btn-match-create-team').addEventListener('click', () => App.TeamsScreen.openModal('create'));
    $('btn-setup-demo-match').addEventListener('click', () => App.HomeScreen.launchDemoMatch());

    $('match-my-team').addEventListener('change', (e) => {
      matchSelection.myTeamId = e.target.value;
      matchSelection.myTacticId = null;
      render();
    });

    $('match-my-tactic').addEventListener('change', (e) => {
      matchSelection.myTacticId = e.target.value;
      render();
    });

    $('input-opponent-search').addEventListener('input', (e) => {
      matchSelection.oppSearch = e.target.value;
      render();
    });

    $('btn-swap-sides').addEventListener('click', () => {
      matchSelection.mySide = matchSelection.mySide === 'home' ? 'away' : 'home';
      render();
    });

    $('btn-fix-my-tactic').addEventListener('click', () => {
      if (
        App.Router.isScreenActive('editor')
        && state.activeTeamId === matchSelection.myTeamId
        && state.activeTacticId === matchSelection.myTacticId
      ) {
        App.Router.closeModals();
        return;
      }
      App.EditorScreen.openTeam(matchSelection.myTeamId, matchSelection.myTacticId);
    });

    $('btn-start-match').addEventListener('click', () => {
      state.isDemoMatch = false;
      App.Router.showScreen('match');
    });
  }

  App.MatchSetupScreen = { init, render, openModal };
})(window.YNWA = window.YNWA || {});

