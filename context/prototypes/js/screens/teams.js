/* Unified Modal: My Teams (Two-column: Create new OR Select existing) */
(function (App) {
  'use strict';

  const { TEAM_PALETTE, TEMPLATES } = App.Config;
  const { createTacticFromTemplate, pluralizeTactics } = App.Model;
  const { state, getPrimaryVersion } = App.State;
  const { $, escapeHtml, renderTemplateCards } = App.UI;

  let selectedTeamId = null;

  function updateCreateSubmitState() {
    const input = $('input-team-name');
    const errEl = $('create-team-error');
    const btn = $('btn-confirm-create');
    const name = input.value.trim();

    if (!name) {
      errEl.textContent = '';
      btn.disabled = true;
      return false;
    }
    if (state.teams.some((t) => t.name.toLowerCase() === name.toLowerCase())) {
      errEl.textContent = 'Команда с таким названием уже существует.';
      btn.disabled = true;
      return false;
    }
    errEl.textContent = '';
    btn.disabled = false;
    return true;
  }

  function renderCreateColumn() {
    $('input-team-name').value = '';
    $('create-team-error').textContent = '';
    const onSelect = (id) => {
      state.createTemplateId = id;
      renderTemplateCards('create-template-grid', state.createTemplateId, onSelect);
    };
    renderTemplateCards('create-template-grid', state.createTemplateId, onSelect);
    updateCreateSubmitState();
  }

  function submitCreateTeam() {
    if (!updateCreateSubmitState()) return;
    const name = $('input-team-name').value.trim();
    const tpl = TEMPLATES.find((t) => t.id === state.createTemplateId) || TEMPLATES[0];

    const newTeam = {
      id: 'team-' + Date.now(),
      name,
      short: name.replace(/[^a-zA-Zа-яА-Я0-9]/g, '').slice(0, 3).toUpperCase() || 'NEW',
      color: TEAM_PALETTE[state.teams.length % TEAM_PALETTE.length],
      tactics: [createTacticFromTemplate(tpl.name, tpl)],
    };

    state.teams.push(newTeam);
    App.EditorScreen.openTeam(newTeam.id);
  }

  function renderSelectColumn() {
    const col = $('teams-select-col');
    const searchInput = $('input-select-search');
    const list = $('select-team-list');
    const selectBtn = $('btn-confirm-select');
    const hasTeams = state.teams.length > 0;

    col.classList.toggle('is-empty', !hasTeams);
    searchInput.disabled = !hasTeams;
    list.innerHTML = '';

    if (!hasTeams) {
      selectedTeamId = null;
      selectBtn.disabled = true;
      list.innerHTML = '<div class="empty-search-state">Пока нет созданных команд.<br>Создайте первую команду слева.</div>';
      return;
    }

    const query = (searchInput.value || '').trim().toLowerCase();
    const filtered = state.teams.filter((t) => t.name.toLowerCase().includes(query));

    if (filtered.length === 0) {
      selectedTeamId = null;
      selectBtn.disabled = true;
      list.innerHTML = '<div class="empty-search-state">Команды не найдены</div>';
      return;
    }

    if (!filtered.some((t) => t.id === selectedTeamId)) {
      selectedTeamId = filtered[0].id;
    }
    selectBtn.disabled = false;

    filtered.forEach((team) => {
      const hasValidTactic = team.tactics.some((tac) => getPrimaryVersion(tac).valid);
      const badgeClass = hasValidTactic ? 'ok' : 'err';
      const badgeGlyph = hasValidTactic ? '✓' : '!';
      const badgeTip = hasValidTactic ? 'Готова к матчу' : 'Есть ошибки компиляции';

      const row = document.createElement('div');
      row.className = 'team-row' + (team.id === selectedTeamId ? ' selected' : '');
      row.innerHTML = `
        <div class="team-row-info">
          <div class="team-swatch" style="background: ${team.color};"></div>
          <div class="team-row-text">
            <div class="team-row-name">${escapeHtml(team.name)}</div>
            <div class="team-row-meta">${pluralizeTactics(team.tactics.length)}</div>
          </div>
        </div>
        <div class="team-row-right">
          <span class="status-badge ${badgeClass}" data-tooltip="${badgeTip}">${badgeGlyph}</span>
        </div>
      `;
      row.addEventListener('click', () => {
        selectedTeamId = team.id;
        renderSelectColumn();
      });
      row.addEventListener('dblclick', () => {
        selectedTeamId = team.id;
        submitSelectTeam();
      });
      list.appendChild(row);
    });
  }

  function submitSelectTeam() {
    if (!selectedTeamId) return;
    App.EditorScreen.openTeam(selectedTeamId);
  }

  function openModal(focusMode = null) {
    selectedTeamId = state.activeTeamId || (state.teams[0] ? state.teams[0].id : null);
    $('input-select-search').value = '';
    renderCreateColumn();
    renderSelectColumn();
    App.Router.openModal('modal-teams');

    const focusCreate = focusMode === 'create' || state.teams.length === 0;
    setTimeout(() => {
      (focusCreate ? $('input-team-name') : $('input-select-search')).focus();
    }, 30);
  }

  function init() {
    $('btn-close-teams-modal').addEventListener('click', () => App.Router.closeModals());
    $('btn-confirm-create').addEventListener('click', submitCreateTeam);
    $('btn-confirm-select').addEventListener('click', submitSelectTeam);

    $('input-team-name').addEventListener('input', updateCreateSubmitState);
    $('input-team-name').addEventListener('keydown', (e) => {
      if (e.key === 'Enter' && !e.isComposing) submitCreateTeam();
    });

    $('input-select-search').addEventListener('input', renderSelectColumn);
    $('input-select-search').addEventListener('keydown', (e) => {
      if (e.key === 'Enter' && !e.isComposing) submitSelectTeam();
    });
  }

  App.TeamsScreen = { init, openModal };
})(window.YNWA = window.YNWA || {});

