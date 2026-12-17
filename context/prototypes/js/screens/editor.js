/* Screen 2: Team Editor (IDE toolbar, tactical pitch, handler/preamble/errors accordion) */
(function (App) {
  'use strict';

  const { HANDLERS, PITCH_MODES, TEMPLATES, SKILLS, SKILL_LEVEL_COLORS } = App.Config;
  const { clamp, formatCell, cloneVersion, createTacticFromTemplate, ensureTeamRoster, compileVersion } = App.Model;
  const { state, getActiveTeam, getActiveTactic, getPrimaryVersion, getActiveVersion } = App.State;
  const { $, $$, escapeHtml, renderTemplateCards } = App.UI;

  function setEditorTab(tabId) {
    if (!['squad', 'code'].includes(tabId)) return;
    state.editorTab = tabId;
    render();
    if (tabId === 'squad') {
      requestAnimationFrame(App.TacticalPitch.resize);
    } else if (tabId === 'code') {
      requestAnimationFrame(App.MiniPitch.resize);
    }
  }

  function openTeam(teamId, tacticId = null) {
    state.activeTeamId = teamId;
    const team = getActiveTeam();
    ensureTeamRoster(team);
    const tactic = (tacticId && team.tactics.find((t) => t.id === tacticId)) || team.tactics[0];
    state.activeTacticId = tactic.id;
    state.activeVersionId = getPrimaryVersion(tactic).id;
    state.selectedPlayerNum = 9;
    state.activeHandlerId = 'i_have_ball';
    state.pitchMode = 'base_attack';
    state.editorTab = 'code';
    state.dirty = false;
    App.Router.showScreen('editor');
  }

  function confirmDiscardIfDirty() {
    if (!state.dirty) return true;
    return window.confirm('Есть несохранённые изменения в текущей версии. Продолжить без сохранения?');
  }

  function updateCompileStatusUi(version) {
    $('editor-dirty-flag').hidden = !state.dirty;
    const hasWarnings = Boolean(version.warnings && version.warnings.length > 0);
    let badgeState;
    let badgeGlyph;
    let badgeTip;

    if (state.dirty) {
      badgeState = 'stale';
      badgeGlyph = '•';
      badgeTip = 'Код изменён — сохраните для проверки компиляции (Ctrl+S)';
    } else if (!version.valid) {
      badgeState = 'err';
      badgeGlyph = '!';
      badgeTip = `Ошибки компиляции: ${version.errors.length}`;
    } else if (hasWarnings) {
      badgeState = 'warn';
      badgeGlyph = '!';
      badgeTip = `Предупреждения: ${version.warnings.length}`;
    } else {
      badgeState = 'ok';
      badgeGlyph = '✓';
      badgeTip = 'Скомпилировано без ошибок';
    }

    ['editor-compile-dot', 'errors-compile-dot'].forEach((id) => {
      const badge = $(id);
      if (badge) {
        badge.className = `status-badge ${badgeState}`;
        badge.textContent = badgeGlyph;
        badge.dataset.tooltip = badgeTip;
      }
    });
  }

  function markDirty() {
    state.dirty = true;
    updateCompileStatusUi(getActiveVersion());
  }

  function updatePitchLegend() {
    const el = $('pitch-legend-items');
    const mode = PITCH_MODES[state.pitchMode] || PITCH_MODES.base_attack;
    if (mode.kind === 'single') {
      const dotColor = mode.tone === 'attack' ? '#10b981' : '#38bdf8';
      el.innerHTML = `<span><span class="legend-dot" style="background: ${dotColor};"></span>${mode.label}</span>`;
    } else {
      const shiftColor = mode.tone === 'attack' ? '#38bdf8' : '#f59e0b';
      el.innerHTML = `
        <span><span class="legend-dot" style="background: #10b981;"></span>Стандартная</span>
        <span><span class="legend-dot" style="background: ${shiftColor};"></span>${mode.shiftLabel}</span>
      `;
    }
  }

  function updatePitchReadout() {
    const pNumStr = String(state.selectedPlayerNum).padStart(2, '0');
    const cellText = state.hoverCell ? formatCell(state.hoverCell.c, state.hoverCell.r) : '—';
    $('pitch-cell-readout').textContent = `Клетка: ${cellText} · Игрок #${pNumStr}`;
  }

  function renderToolbar(team, tactic, version) {
    $('editor-team-name').textContent = team.name;
    $('editor-team-swatch').style.background = team.color;

    const tacSelect = $('select-tactic');
    tacSelect.innerHTML = '';
    team.tactics.forEach((t) => {
      const opt = document.createElement('option');
      opt.value = t.id;
      opt.textContent = t.name;
      opt.selected = t.id === tactic.id;
      tacSelect.appendChild(opt);
    });

    const verSelect = $('select-version');
    verSelect.innerHTML = '';
    tactic.versions.forEach((v) => {
      const opt = document.createElement('option');
      opt.value = v.id;
      opt.textContent = `${v.name}${v.isPrimary ? ' ★' : ''}${v.valid ? '' : ' [!]'}`;
      opt.selected = v.id === version.id;
      verSelect.appendChild(opt);
    });

    const btnPrimary = $('btn-primary-version');
    btnPrimary.classList.toggle('is-primary', version.isPrimary);
    if (version.isPrimary) {
      btnPrimary.textContent = '★';
      btnPrimary.disabled = false;
      btnPrimary.dataset.tooltip = 'Основная версия этой тактики (используется в матчах)';
    } else if (!version.valid) {
      btnPrimary.textContent = '☆';
      btnPrimary.disabled = true;
      btnPrimary.dataset.tooltip = 'Нельзя сделать основной версию с ошибками компиляции';
    } else {
      btnPrimary.textContent = '☆';
      btnPrimary.disabled = false;
      btnPrimary.dataset.tooltip = 'Сделать основной версией для матчей';
    }

    updateCompileStatusUi(version);
  }

  function renderHandlerStrip(version, player) {
    const strip = $('handler-strip');
    strip.innerHTML = '';

    let lastGroup = null;
    HANDLERS.forEach((h) => {
      if (h.group !== lastGroup) {
        const lbl = document.createElement('span');
        lbl.className = 'strip-group-label';
        lbl.textContent = h.group === 'play' ? 'Игра' : 'Стандарты';
        strip.appendChild(lbl);
        lastGroup = h.group;
      }
      const hasErr = version.errors.some((e) => e.scope === h.id && e.player === player.num);
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'strip-btn' + (h.id === state.activeHandlerId ? ' active' : '') + (hasErr ? ' has-error' : '');
      btn.dataset.tooltip = h.ruName;
      btn.dataset.tooltipCode = h.id;
      btn.innerHTML = `<span class="strip-btn-text">${escapeHtml(h.shortLabel || h.ruName)}</span><span class="err-badge" aria-hidden="true">!</span>`;
      btn.addEventListener('click', () => {
        state.activeHandlerId = h.id;
        render();
      });
      strip.appendChild(btn);
    });
  }

  function renderErrorsList(version) {
    const errList = $('errors-list');
    errList.innerHTML = '';
    if (version.errors.length === 0) {
      errList.innerHTML = '<div class="error-empty">✓ Ошибок компиляции нет. Версия готова к запуску в матче.</div>';
      return;
    }

    version.errors.forEach((err) => {
      const item = document.createElement('div');
      item.className = 'error-item';
      item.textContent = err.msg;
      item.dataset.tooltip = 'Перейти к месту ошибки';
      item.addEventListener('click', () => {
        if (state.editorTab !== 'code') state.editorTab = 'code';
        if (err.scope === 'preamble') {
          render();
          requestAnimationFrame(App.MiniPitch.resize);
          $('code-preamble').focus();
        } else {
          if (err.player) state.selectedPlayerNum = err.player;
          state.activeHandlerId = err.scope;
          render();
          requestAnimationFrame(App.MiniPitch.resize);
          $('code-handler').focus();
        }
      });
      errList.appendChild(item);
    });
  }

  function renderTierLegend() {
    const scale = $('skills-tier-scale');
    if (!scale || scale.childElementCount > 0) return;
    [10, 30, 50, 70, 90, 100].forEach((val) => {
      const color = SKILL_LEVEL_COLORS[Math.floor(val / 10) - 1];
      const chip = document.createElement('span');
      chip.className = 'skills-tier-chip';
      chip.innerHTML = `<span class="skills-tier-swatch" style="background: ${color};"></span>${val}`;
      scale.appendChild(chip);
    });
  }

  function buildSkillCubes(currentValue, onChange) {
    const wrap = document.createElement('div');
    wrap.className = 'skill-cubes';
    for (let step = 1; step <= 10; step++) {
      const val = step * 10;
      const color = SKILL_LEVEL_COLORS[step - 1];
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'skill-cube' + (currentValue >= val ? ' filled' : '');
      btn.style.setProperty('--cube-color', color);
      btn.setAttribute('aria-label', `Установить значение ${val}`);
      btn.dataset.tooltip = `Уровень ${val}`;
      btn.addEventListener('click', () => onChange(val));
      wrap.appendChild(btn);
    }
    return wrap;
  }

  function renderSkillsPane(team) {
    const roster = ensureTeamRoster(team);
    renderTierLegend();

    $$('#skills-axis-toggle .skills-axis-btn').forEach((btn) => {
      btn.classList.toggle('active', btn.dataset.skillsAxis === state.skillsViewMode);
    });

    const pickerBar = $('skills-picker-bar');
    const detailList = $('skills-detail-list');
    pickerBar.innerHTML = '';
    detailList.innerHTML = '';

    if (state.skillsViewMode === 'by_skill') {
      pickerBar.hidden = false;
      const activeSkill = SKILLS.find((s) => s.id === state.selectedSkillId) || SKILLS[0];
      state.selectedSkillId = activeSkill.id;

      SKILLS.forEach((skill) => {
        const totalCubes = roster.reduce((acc, p) => acc + Math.round((p.skills[skill.id] || 10) / 10), 0);
        const pill = document.createElement('button');
        pill.type = 'button';
        pill.className = 'skill-pill-btn' + (skill.id === activeSkill.id ? ' active' : '');
        pill.innerHTML = `<span>${escapeHtml(skill.name)}</span><span class="skill-pill-meta">${totalCubes}</span>`;
        pill.addEventListener('click', () => {
          state.selectedSkillId = skill.id;
          renderSkillsPane(team);
        });
        pickerBar.appendChild(pill);
      });

      const activeTotal = roster.reduce((acc, p) => acc + Math.round((p.skills[activeSkill.id] || 10) / 10), 0);
      $('skills-detail-title').textContent = activeSkill.name;
      $('skills-detail-desc').textContent = activeSkill.desc;
      $('skills-detail-summary').textContent = `Команда: ${activeTotal} / 110 куб.`;

      roster.forEach((player) => {
        const pNumStr = String(player.num).padStart(2, '0');
        const val = player.skills[activeSkill.id] || 10;
        const isSel = player.num === state.selectedPlayerNum;
        const row = document.createElement('div');
        row.className = 'skill-row is-clickable' + (isSel ? ' is-selected' : '');

        row.addEventListener('click', (e) => {
          if (e.target.closest('.skill-cube')) return;
          state.selectedPlayerNum = player.num;
          render();
        });

        const label = document.createElement('div');
        label.className = 'skill-row-label';
        label.innerHTML = `
          <span class="skill-row-num">#${pNumStr}</span>
          <span class="skill-row-name">${escapeHtml(player.name)}</span>
          <span class="skill-row-role">${escapeHtml(player.role)}</span>
        `;

        const cubes = buildSkillCubes(val, (newVal) => {
          player.skills[activeSkill.id] = newVal;
          state.selectedPlayerNum = player.num;
          markDirty();
          render();
        });

        const valEl = document.createElement('span');
        valEl.className = 'skill-row-val';
        valEl.textContent = String(val);

        row.appendChild(label);
        row.appendChild(cubes);
        row.appendChild(valEl);
        detailList.appendChild(row);
      });
    } else {
      pickerBar.hidden = true;
      const activePlayer = roster.find((p) => p.num === state.selectedPlayerNum) || roster[0];
      state.selectedPlayerNum = activePlayer.num;

      const pNumStr = String(activePlayer.num).padStart(2, '0');
      const playerCubes = SKILLS.reduce((acc, s) => acc + Math.round((activePlayer.skills[s.id] || 10) / 10), 0);
      $('skills-detail-title').textContent = `Игрок #${pNumStr} · ${activePlayer.name} (${activePlayer.role})`;
      $('skills-detail-desc').textContent = 'Кликните игрока на 2D-поле слева, чтобы переключить профиль';
      $('skills-detail-summary').textContent = `Игрок: ${playerCubes} / ${SKILLS.length * 10} куб.`;

      SKILLS.forEach((skill) => {
        const val = activePlayer.skills[skill.id] || 10;
        const row = document.createElement('div');
        row.className = 'skill-row';

        const label = document.createElement('div');
        label.className = 'skill-row-label';
        label.dataset.tooltip = skill.desc;
        label.innerHTML = `
          <span class="skill-row-num">${skill.short}</span>
          <span class="skill-row-name">${escapeHtml(skill.name)}</span>
        `;

        const cubes = buildSkillCubes(val, (newVal) => {
          activePlayer.skills[skill.id] = newVal;
          markDirty();
          renderSkillsPane(team);
        });

        const valEl = document.createElement('span');
        valEl.className = 'skill-row-val';
        valEl.textContent = String(val);

        row.appendChild(label);
        row.appendChild(cubes);
        row.appendChild(valEl);
        detailList.appendChild(row);
      });
    }
  }

  function renderCodePlayerSkills(team, playerNum) {
    const roster = ensureTeamRoster(team);
    const rp = roster.find((p) => p.num === playerNum) || roster[0];
    const titleEl = $('code-skills-title');
    const tableEl = $('code-player-skills-table');
    if (!tableEl) return;

    if (titleEl) titleEl.textContent = `Скиллы · Игрок ${rp.num} (${rp.role})`;
    tableEl.innerHTML = '';

    SKILLS.forEach((skill) => {
      const val = rp.skills[skill.id] || 10;
      const tierIdx = clamp(Math.floor(val / 10) - 1, 0, SKILL_LEVEL_COLORS.length - 1);
      const color = SKILL_LEVEL_COLORS[tierIdx];
      const cell = document.createElement('div');
      cell.className = 'code-skill-cell';
      cell.dataset.tooltip = skill.desc;
      cell.innerHTML = `
        <span class="code-skill-name">${escapeHtml(skill.name)}</span>
        <span class="code-skill-val" style="--skill-tier-color: ${color};">${val}</span>
      `;
      tableEl.appendChild(cell);
    });
  }

  function render() {
    const team = getActiveTeam();
    const tactic = getActiveTactic();
    const version = getActiveVersion();
    const player = version.players.find((p) => p.num === state.selectedPlayerNum) || version.players[0];

    renderToolbar(team, tactic, version);

    // Editor 2-tab switcher
    $$('#editor-mode-tabs .editor-tab-btn').forEach((btn) => {
      const isActive = btn.dataset.editorTab === state.editorTab;
      btn.classList.toggle('active', isActive);
      btn.setAttribute('aria-selected', String(isActive));
    });
    ['squad', 'code'].forEach((tabId) => {
      const panel = $(`editor-tab-${tabId}`);
      if (panel) panel.classList.toggle('active', state.editorTab === tabId);
    });

    // Pitch mode strip & header
    $$('#pitch-mode-strip .strip-btn').forEach((btn) => {
      btn.classList.toggle('active', btn.dataset.pitchMode === state.pitchMode);
    });
    $('pitch-mode-title').textContent = PITCH_MODES[state.pitchMode].title;
    updatePitchLegend();
    updatePitchReadout();

    // Code tab: mini-pitch readout, read-only skills, handler strip & code editors
    const pNumStr = String(player.num).padStart(2, '0');
    $('mini-pitch-selected').textContent = `#${pNumStr} (${player.role})`;
    renderCodePlayerSkills(team, player.num);
    renderHandlerStrip(version, player);

    const preArea = $('code-preamble');
    if (preArea.value !== version.preamble) preArea.value = version.preamble;
    $('preamble-lines').textContent = `${version.preamble.split('\n').length} строк`;

    const activeH = HANDLERS.find((h) => h.id === state.activeHandlerId) || HANDLERS[0];
    $('handler-section-title').textContent = `Игрок ${player.num}: ${activeH.ruName.toLowerCase()}`;

    const hArea = $('code-handler');
    const hVal = player.handlers[activeH.id] || '';
    if (hArea.value !== hVal) hArea.value = hVal;

    renderErrorsList(version);

    if (state.editorTab === 'squad') {
      App.TacticalPitch.draw();
      renderSkillsPane(team);
    } else if (state.editorTab === 'code') {
      App.MiniPitch.draw();
    }
  }

  function saveAndCompile() {
    const version = getActiveVersion();
    const ok = compileVersion(version);
    state.dirty = false;
    $('sec-errors').classList.toggle('open', !ok);
    if (!ok && state.editorTab !== 'code') {
      state.editorTab = 'code';
      render();
      requestAnimationFrame(App.MiniPitch.resize);
      return;
    }
    render();
  }

  /* Modal: New Tactic from Template */
  function openNewTacticModal() {
    $('input-new-tactic-name').value = '';
    const rerender = (id) => {
      state.modalTemplateId = id;
      renderTemplateCards('modal-template-grid', state.modalTemplateId, rerender);
    };
    renderTemplateCards('modal-template-grid', state.modalTemplateId, rerender);
    $('modal-new-tactic').classList.add('open');
    setTimeout(() => $('input-new-tactic-name').focus(), 30);
  }

  function closeNewTacticModal() {
    $('modal-new-tactic').classList.remove('open');
  }

  function initCodeSplitters() {
    // Column splitter between left (mini-pitch + preamble) and right (handlers)
    const colSplitter = $('code-col-splitter');
    const leftCol = $('code-left-col');
    const colsWrap = $('code-tab-columns');
    let colDragging = false;

    colSplitter.addEventListener('pointerdown', (e) => {
      colDragging = true;
      colSplitter.classList.add('dragging');
      colSplitter.setPointerCapture(e.pointerId);
    });

    colSplitter.addEventListener('pointermove', (e) => {
      if (!colDragging) return;
      const rect = colsWrap.getBoundingClientRect();
      const newW = clamp(e.clientX - rect.left, 280, rect.width * 0.65);
      leftCol.style.width = `${Math.round(newW)}px`;
      App.MiniPitch.resize();
    });

    colSplitter.addEventListener('pointerup', () => {
      colDragging = false;
      colSplitter.classList.remove('dragging');
    });

    // Horizontal splitter above collapsible Errors panel
    const errSplitter = $('code-errors-splitter');
    const errSec = $('sec-errors');
    let errDragging = false;
    let startY = 0;
    let startErrH = 0;

    errSplitter.addEventListener('pointerdown', (e) => {
      if (!errSec.classList.contains('open')) return;
      errDragging = true;
      startY = e.clientY;
      startErrH = errSec.getBoundingClientRect().height;
      errSplitter.classList.add('dragging');
      errSplitter.setPointerCapture(e.pointerId);
    });

    errSplitter.addEventListener('pointermove', (e) => {
      if (!errDragging) return;
      const newH = clamp(startErrH - (e.clientY - startY), 90, 320);
      errSec.style.flex = `0 0 ${Math.round(newH)}px`;
    });

    errSplitter.addEventListener('pointerup', () => {
      errDragging = false;
      errSplitter.classList.remove('dragging');
    });
  }

  function init() {
    App.TacticalPitch.init({
      onSelectPlayer: () => render(),
      onPositionChange: () => markDirty(),
      onHoverChange: () => updatePitchReadout(),
    });

    App.MiniPitch.init({
      onSelectPlayer: () => render(),
    });

    // 3-tab mode switcher
    $$('#editor-mode-tabs .editor-tab-btn').forEach((btn) => {
      btn.addEventListener('click', () => setEditorTab(btn.dataset.editorTab));
    });

    // Skills axis switcher (By Player | By Skill)
    $$('#skills-axis-toggle .skills-axis-btn').forEach((btn) => {
      btn.addEventListener('click', () => {
        state.skillsViewMode = btn.dataset.skillsAxis;
        renderSkillsPane(getActiveTeam());
      });
    });

    // Toolbar actions
    $('btn-editor-back').addEventListener('click', () => {
      if (confirmDiscardIfDirty()) App.Router.showScreen('home');
    });

    $('select-tactic').addEventListener('change', (e) => {
      if (!confirmDiscardIfDirty()) {
        render();
        return;
      }
      state.activeTacticId = e.target.value;
      state.activeVersionId = getPrimaryVersion(getActiveTactic()).id;
      state.dirty = false;
      render();
    });

    $('btn-new-tactic').addEventListener('click', () => {
      if (confirmDiscardIfDirty()) openNewTacticModal();
    });

    $('select-version').addEventListener('change', (e) => {
      if (!confirmDiscardIfDirty()) {
        render();
        return;
      }
      state.activeVersionId = e.target.value;
      state.dirty = false;
      render();
    });

    $('btn-new-version').addEventListener('click', () => {
      const tactic = getActiveTactic();
      const cloned = cloneVersion(getActiveVersion(), `v${tactic.versions.length + 1}`);
      tactic.versions.push(cloned);
      state.activeVersionId = cloned.id;
      render();
    });

    $('btn-primary-version').addEventListener('click', () => {
      const tactic = getActiveTactic();
      const version = getActiveVersion();
      if (version.isPrimary || !version.valid) return;
      tactic.versions.forEach((v) => { v.isPrimary = v.id === version.id; });
      render();
    });

    $('btn-save-version').addEventListener('click', saveAndCompile);

    $('btn-editor-match').addEventListener('click', () => {
      if (state.dirty) saveAndCompile();
      App.State.matchSelection.leftTeamId = state.activeTeamId;
      state.isDemoMatch = false;
      App.MatchSetupScreen.openModal({ keepScreen: true });
    });

    // Pitch mode strip
    $$('#pitch-mode-strip .strip-btn').forEach((btn) => {
      btn.addEventListener('click', () => {
        state.pitchMode = btn.dataset.pitchMode;
        render();
      });
    });

    // Accordion headers scoped to IDE (reset custom flex heights on toggle so open panes rebalance)
    $$('#screen-editor .accordion-header').forEach((hdr) => {
      hdr.addEventListener('click', () => {
        $(hdr.dataset.toggle).classList.toggle('open');
        $$('#screen-editor .accordion-section').forEach((sec) => { sec.style.flex = ''; });
      });
    });

    initCodeSplitters();

    // Code textareas
    $('code-preamble').addEventListener('input', (e) => {
      getActiveVersion().preamble = e.target.value;
      markDirty();
      $('preamble-lines').textContent = `${e.target.value.split('\n').length} строк`;
    });

    $('code-handler').addEventListener('input', (e) => {
      const player = getActiveVersion().players.find((p) => p.num === state.selectedPlayerNum);
      if (player) {
        player.handlers[state.activeHandlerId] = e.target.value;
        markDirty();
      }
    });

    // New tactic modal
    $('btn-close-tactic-modal').addEventListener('click', closeNewTacticModal);
    $('btn-cancel-tactic-modal').addEventListener('click', closeNewTacticModal);
    $('btn-confirm-new-tactic').addEventListener('click', () => {
      const tpl = TEMPLATES.find((t) => t.id === state.modalTemplateId) || TEMPLATES[0];
      const name = $('input-new-tactic-name').value.trim() || `${tpl.name} #${getActiveTeam().tactics.length + 1}`;
      const tactic = createTacticFromTemplate(name, tpl);
      getActiveTeam().tactics.push(tactic);
      state.activeTacticId = tactic.id;
      state.activeVersionId = tactic.versions[0].id;
      state.dirty = false;
      closeNewTacticModal();
      render();
    });
  }

  App.EditorScreen = {
    init,
    openTeam,
    setEditorTab,
    render,
    saveAndCompile,
    closeNewTacticModal,
  };
})(window.YNWA = window.YNWA || {});

