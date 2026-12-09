/* Unified Modal: My Teams + Create Team (Variant A: tabs when 1+ teams, direct create when 0) */
(function (App) {
  'use strict';

  const { TEAM_PALETTE, TEMPLATES } = App.Config;
  const { createTacticFromTemplate, pluralizeTactics } = App.Model;
  const { state, getPrimaryVersion } = App.State;
  const { $, escapeHtml, renderTemplateCards } = App.UI;

  let activeTab = 'list'; // 'list' | 'create'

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

  function renderCreate() {
    $('input-team-name').value = '';
    $('create-team-error').textContent = '';
    const onSelect = (id) => {
      state.createTemplateId = id;
      renderTemplateCards('create-template-grid', state.createTemplateId, onSelect);
    };
    renderTemplateCards('create-template-grid', state.createTemplateId, onSelect);
    updateCreateSubmitState();
    setTimeout(() => $('input-team-name').focus(), 30);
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

  function renderSelectList() {
    const list = $('select-team-list');
    const query = ($('input-select-search').value || '').trim().toLowerCase();
    list.innerHTML = '';

    const filtered = state.teams.filter((t) => t.name.toLowerCase().includes(query));
    if (filtered.length === 0) {
      list.innerHTML = '<div class="empty-search-state">Команды не найдены</div>';
      return;
    }

    filtered.forEach((team) => {
      const hasValidTactic = team.tactics.some((tac) => getPrimaryVersion(tac).valid);
      const badgeClass = hasValidTactic ? 'ok' : 'err';
      const badgeGlyph = hasValidTactic ? '✓' : '!';
      const badgeTip = hasValidTactic ? 'Готова к матчу' : 'Есть ошибки компиляции';

      const row = document.createElement('div');
      row.className = 'team-row';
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
          <span class="team-row-arrow">→</span>
        </div>
      `;
      row.addEventListener('click', () => App.EditorScreen.openTeam(team.id));
      list.appendChild(row);
    });
  }

  function renderSelect() {
    const searchInput = $('input-select-search');
    searchInput.value = '';
    renderSelectList();
    setTimeout(() => searchInput.focus(), 30);
  }

  function setTab(tab) {
    const hasTeams = state.teams.length > 0;
    activeTab = hasTeams ? tab : 'create';

    $('teams-modal-tabs').hidden = !hasTeams;
    $('teams-modal-single-title').hidden = hasTeams;
    $('tab-teams-count').textContent = String(state.teams.length);

    const isList = activeTab === 'list';
    $('tab-teams-list').classList.toggle('active', isList);
    $('tab-teams-list').setAttribute('aria-selected', String(isList));
    $('tab-teams-create').classList.toggle('active', !isList);
    $('tab-teams-create').setAttribute('aria-selected', String(!isList));

    $('teams-tab-list').hidden = !isList;
    $('teams-tab-create').hidden = isList;

    if (isList) {
      renderSelect();
    } else {
      renderCreate();
    }
  }

  function openModal(initialTab = null) {
    const tab = initialTab || (state.teams.length > 0 ? 'list' : 'create');
    App.Router.openHomeModal('modal-teams');
    setTab(tab);
  }

  function init() {
    $('tab-teams-list').addEventListener('click', () => setTab('list'));
    $('tab-teams-create').addEventListener('click', () => setTab('create'));
    $('btn-close-teams-modal').addEventListener('click', () => App.Router.closeHomeModals());

    $('btn-cancel-create').addEventListener('click', () => App.Router.closeHomeModals());
    $('btn-confirm-create').addEventListener('click', submitCreateTeam);
    $('input-team-name').addEventListener('input', updateCreateSubmitState);
    $('input-team-name').addEventListener('keydown', (e) => {
      if (e.key === 'Enter' && !e.isComposing) submitCreateTeam();
    });

    $('input-select-search').addEventListener('input', renderSelectList);
  }

  App.TeamsScreen = { init, openModal };
})(window.YNWA = window.YNWA || {});

