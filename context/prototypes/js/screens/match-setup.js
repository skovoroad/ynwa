/* Match Setup Modal (Two equal team lists + swap left/right) */
(function (App) {
  'use strict';

  const { state, matchSelection, getPrimaryVersion } = App.State;
  const { $, escapeHtml } = App.UI;

  function renderSideList(side) {
    const isLeft = side === 'left';
    const searchKey = isLeft ? 'leftSearch' : 'rightSearch';
    const idKey = isLeft ? 'leftTeamId' : 'rightTeamId';
    const searchInput = $(isLeft ? 'input-match-left-search' : 'input-match-right-search');
    const listEl = $(isLeft ? 'match-left-list' : 'match-right-list');

    if (searchInput.value !== matchSelection[searchKey]) {
      searchInput.value = matchSelection[searchKey];
    }

    const teams = state.teams;
    const fallback = isLeft ? teams[0] : (teams[1] || teams[0]);
    const selectedTeam = teams.find((t) => t.id === matchSelection[idKey]) || fallback;
    if (!selectedTeam) {
      listEl.innerHTML = '<div class="empty-search-state">Нет доступных команд</div>';
      return { valid: false, team: null };
    }
    matchSelection[idKey] = selectedTeam.id;

    const query = matchSelection[searchKey].trim().toLowerCase();
    const filtered = teams.filter((t) => t.name.toLowerCase().includes(query));
    listEl.innerHTML = '';

    if (filtered.length === 0) {
      listEl.innerHTML = '<div class="empty-search-state">Команды не найдены</div>';
    } else {
      filtered.forEach((t) => {
        const ok = getPrimaryVersion(t.tactics[0]).valid;
        const item = document.createElement('div');
        item.className = 'opponent-item'
          + (t.id === selectedTeam.id ? ' selected' : '')
          + (!ok ? ' invalid' : '');
        item.innerHTML = `
          <div class="opponent-item-left">
            <span class="opponent-swatch" style="background: ${t.color};"></span>
            <span class="opponent-name">${escapeHtml(t.name)}</span>
          </div>
          ${!ok ? '<span class="status-badge err" data-tooltip="Есть ошибки компиляции в основной тактике">!</span>' : ''}
        `;
        item.addEventListener('click', () => {
          matchSelection[idKey] = t.id;
          render();
        });
        listEl.appendChild(item);
      });
    }

    return { valid: getPrimaryVersion(selectedTeam.tactics[0]).valid, team: selectedTeam };
  }

  function render() {
    const leftRes = renderSideList('left');
    const rightRes = renderSideList('right');

    const warn = $('match-setup-warning');
    const startBtn = $('btn-start-match');

    if (!leftRes.team || !rightRes.team) {
      warn.textContent = 'Выберите обе команды для матча.';
      startBtn.disabled = true;
    } else if (!leftRes.valid) {
      warn.textContent = `Нельзя запустить матч: у команды «${leftRes.team.name}» ошибки компиляции.`;
      startBtn.disabled = true;
    } else if (!rightRes.valid) {
      warn.textContent = `Нельзя запустить матч: у команды «${rightRes.team.name}» ошибки компиляции.`;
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

    $('input-match-left-search').addEventListener('input', (e) => {
      matchSelection.leftSearch = e.target.value;
      render();
    });

    $('input-match-right-search').addEventListener('input', (e) => {
      matchSelection.rightSearch = e.target.value;
      render();
    });

    $('btn-swap-sides').addEventListener('click', () => {
      const tmp = matchSelection.leftTeamId;
      matchSelection.leftTeamId = matchSelection.rightTeamId;
      matchSelection.rightTeamId = tmp;
      render();
    });

    $('btn-start-match').addEventListener('click', () => {
      state.isDemoMatch = false;
      App.Router.showScreen('match');
    });
  }

  App.MatchSetupScreen = { init, render, openModal };
})(window.YNWA = window.YNWA || {});
