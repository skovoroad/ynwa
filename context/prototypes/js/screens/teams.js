/* Modal: Select Team for Editing (Existing teams list only) */
(function (App) {
  'use strict';

  const { pluralizeTactics } = App.Model;
  const { state, getPrimaryVersion } = App.State;
  const { $, escapeHtml } = App.UI;

  let selectedTeamId = null;

  function renderSelectColumn() {
    const list = $('select-team-list');
    const searchInput = $('input-select-search');
    const selectBtn = $('btn-confirm-select');
    const query = searchInput.value.trim().toLowerCase();

    list.innerHTML = '';

    const filtered = state.teams.filter((t) => t.name.toLowerCase().includes(query));
    if (filtered.length === 0) {
      list.innerHTML = '<div class="empty-search-state">Команды не найдены</div>';
      selectBtn.disabled = true;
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

  function openModal() {
    selectedTeamId = state.activeTeamId || (state.teams[0] ? state.teams[0].id : null);
    $('input-select-search').value = '';
    renderSelectColumn();
    App.Router.openModal('modal-teams');

    setTimeout(() => $('input-select-search').focus(), 30);
  }

  function init() {
    $('btn-close-teams-modal').addEventListener('click', () => App.Router.closeModals());
    $('btn-confirm-select').addEventListener('click', submitSelectTeam);

    $('input-select-search').addEventListener('input', renderSelectColumn);
    $('input-select-search').addEventListener('keydown', (e) => {
      if (e.key === 'Enter' && !e.isComposing) submitSelectTeam();
    });
  }

  App.TeamsScreen = { init, openModal };
})(window.YNWA = window.YNWA || {});
