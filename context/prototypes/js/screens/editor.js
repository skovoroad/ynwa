/* Screen 2: Team Editor (IDE toolbar, tactical pitch, handler/preamble/errors accordion) */
(function (App) {
  'use strict';

  const { HANDLERS, PITCH_MODES, TEMPLATES } = App.Config;
  const { clamp, formatCell, cloneVersion, createTacticFromTemplate, compileVersion } = App.Model;
  const { state, getActiveTeam, getActiveTactic, getPrimaryVersion, getActiveVersion } = App.State;
  const { $, $$, renderTemplateCards } = App.UI;

  function openTeam(teamId, tacticId = null) {
    state.activeTeamId = teamId;
    const team = getActiveTeam();
    const tactic = (tacticId && team.tactics.find((t) => t.id === tacticId)) || team.tactics[0];
    state.activeTacticId = tactic.id;
    state.activeVersionId = getPrimaryVersion(tactic).id;
    state.selectedPlayerNum = 9;
    state.activeHandlerId = 'i_have_ball';
    state.pitchMode = 'base_attack';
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

    HANDLERS.forEach((h, idx) => {
      if (idx === 4) {
        const divider = document.createElement('div');
        divider.className = 'icon-strip-divider';
        strip.appendChild(divider);
      }
      const hasErr = version.errors.some((e) => e.scope === h.id && e.player === player.num);
      const btn = document.createElement('button');
      btn.className = 'strip-btn' + (h.id === state.activeHandlerId ? ' active' : '') + (hasErr ? ' has-error' : '');
      btn.dataset.tooltip = h.ruName;
      btn.dataset.tooltipCode = h.id;
      btn.setAttribute('aria-label', `${h.ruName} (${h.id})`);
      btn.innerHTML = `${h.svg}<span class="err-dot"></span>`;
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
        if (err.scope === 'preamble') {
          $('sec-preamble').classList.add('open');
          $('code-preamble').focus();
        } else {
          if (err.player) state.selectedPlayerNum = err.player;
          state.activeHandlerId = err.scope;
          $('sec-handler').classList.add('open');
          render();
          $('code-handler').focus();
        }
      });
      errList.appendChild(item);
    });
  }

  function render() {
    const team = getActiveTeam();
    const tactic = getActiveTactic();
    const version = getActiveVersion();
    const player = version.players.find((p) => p.num === state.selectedPlayerNum) || version.players[0];

    renderToolbar(team, tactic, version);

    // Pitch mode strip & header
    $$('#pitch-mode-strip .strip-btn').forEach((btn) => {
      btn.classList.toggle('active', btn.dataset.pitchMode === state.pitchMode);
    });
    $('pitch-mode-title').textContent = PITCH_MODES[state.pitchMode].title;
    updatePitchLegend();
    updatePitchReadout();

    // Handler strip & code editors
    renderHandlerStrip(version, player);

    const preArea = $('code-preamble');
    if (preArea.value !== version.preamble) preArea.value = version.preamble;
    $('preamble-lines').textContent = `${version.preamble.split('\n').length} строк`;

    const activeH = HANDLERS.find((h) => h.id === state.activeHandlerId) || HANDLERS[0];
    const pNumStr = String(player.num).padStart(2, '0');
    $('handler-section-title').textContent = activeH.ruName;
    $('handler-player-meta').textContent = `Игрок #${pNumStr} (${player.role})`;

    const hArea = $('code-handler');
    const hVal = player.handlers[activeH.id] || '';
    if (hArea.value !== hVal) hArea.value = hVal;

    renderErrorsList(version);
    App.TacticalPitch.draw();
  }

  function saveAndCompile() {
    const version = getActiveVersion();
    const ok = compileVersion(version);
    state.dirty = false;
    $('sec-errors').classList.toggle('open', !ok);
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

  function initRowSplitters() {
    $$('.row-splitter').forEach((splitter) => {
      let dragging = false;
      let startY = 0;
      let topEl = null;
      let bottomEl = null;
      let startTopH = 0;
      let startBottomH = 0;

      splitter.addEventListener('pointerdown', (e) => {
        topEl = $(splitter.dataset.splitTop);
        bottomEl = $(splitter.dataset.splitBottom);
        if (!topEl || !bottomEl || !topEl.classList.contains('open') || !bottomEl.classList.contains('open')) return;

        // Freeze current heights of all open sections before dragging
        const openSecs = $$('.accordion-section.open');
        openSecs.forEach((sec) => {
          sec.style.flex = `0 0 ${Math.round(sec.getBoundingClientRect().height)}px`;
        });
        const lastOpen = openSecs[openSecs.length - 1];
        if (lastOpen && lastOpen !== topEl && lastOpen !== bottomEl) {
          lastOpen.style.flex = '1 1 0';
        }

        dragging = true;
        startY = e.clientY;
        startTopH = topEl.getBoundingClientRect().height;
        startBottomH = bottomEl.getBoundingClientRect().height;
        splitter.classList.add('dragging');
        splitter.setPointerCapture(e.pointerId);
      });

      splitter.addEventListener('pointermove', (e) => {
        if (!dragging || !topEl || !bottomEl) return;
        const minTop = topEl.id === 'sec-handler' ? 228 : 90;
        const minBot = bottomEl.id === 'sec-handler' ? 228 : 90;
        const total = startTopH + startBottomH;
        const newTopH = clamp(startTopH + (e.clientY - startY), minTop, Math.max(minTop, total - minBot));
        topEl.style.flex = `0 0 ${Math.round(newTopH)}px`;
        bottomEl.style.flex = `0 0 ${Math.round(total - newTopH)}px`;
      });

      splitter.addEventListener('pointerup', () => {
        dragging = false;
        splitter.classList.remove('dragging');
      });
    });
  }

  function init() {
    App.TacticalPitch.init({
      onSelectPlayer: () => render(),
      onPositionChange: () => markDirty(),
      onHoverChange: () => updatePitchReadout(),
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
      App.State.matchSelection.myTeamId = state.activeTeamId;
      App.State.matchSelection.myTacticId = state.activeTacticId;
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

    initRowSplitters();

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
    render,
    saveAndCompile,
    closeNewTacticModal,
  };
})(window.YNWA = window.YNWA || {});

