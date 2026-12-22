/* Screen 2: Team Editor (always-visible tactical pitch, Handlers/Preamble tabs, Errors, Skills modal) */
(function (App) {
  'use strict';

  const {
    HANDLERS,
    PITCH_MODES,
    TEMPLATES,
    SKILLS,
    SKILL_LEVEL_COLORS,
    PLAYER_SKILL_BUDGET,
    TEAM_SKILL_BUDGET,
  } = App.Config;
  const { clamp, formatCell, cloneVersion, createTacticFromTemplate, ensureTeamRoster, compileVersion } = App.Model;
  const { state, getActiveTeam, getActiveTactic, getPrimaryVersion, getActiveVersion } = App.State;
  const { $, $$, escapeHtml, renderTemplateCards } = App.UI;

  // Draft roster while the Skills modal is open (committed only on Save)
  let skillsDraftRoster = null;
  // Per-context AI draft text (key: 'preamble' | 'player-<num>')
  const aiDrafts = {};
  const HANDLER_ITEM_MIN_HEIGHT = 140; // header (32px) + ~5 lines min textarea (108px)
  const handlerCustomHeights = {};

  function setRightTab(tabId) {
    if (!['handlers', 'preamble'].includes(tabId)) return;
    state.rightTab = tabId;
    render();
  }

  function setAiPanelOpen(open) {
    state.aiPanelOpen = Boolean(open);
    const pane = $('editor-ai-pane');
    const splitter = $('ai-col-splitter');
    const toggleBtn = $('btn-toggle-ai');
    if (pane) pane.classList.toggle('collapsed', !state.aiPanelOpen);
    if (splitter) splitter.hidden = !state.aiPanelOpen;
    if (toggleBtn) toggleBtn.classList.toggle('active', state.aiPanelOpen);
  }

  function openTeam(teamId, tacticId = null) {
    state.activeTeamId = teamId;
    const team = getActiveTeam();
    ensureTeamRoster(team);
    const tactic = (tacticId && team.tactics.find((t) => t.id === tacticId)) || team.tactics[0];
    state.activeTacticId = tactic.id;
    state.activeVersionId = getPrimaryVersion(tactic).id;
    state.selectedPlayerNum = 9;
    state.openHandlers = ['i_have_ball'];
    state.pitchMode = 'base_attack';
    state.rightTab = 'handlers';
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
    // Pitch header readout removed; kept as no-op for TacticalPitch callback compatibility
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

  function renderPitchModeBar() {
    const bar = $('pitch-mode-bar');
    if (!bar) return;
    bar.innerHTML = '';

    let lastGroup = null;
    Object.entries(PITCH_MODES).forEach(([modeId, cfg]) => {
      if (lastGroup !== null && cfg.group !== lastGroup) {
        const sep = document.createElement('span');
        sep.className = 'pill-group-sep';
        sep.setAttribute('aria-hidden', 'true');
        bar.appendChild(sep);
      }
      lastGroup = cfg.group;

      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'mode-pill-btn' + (modeId === state.pitchMode ? ' active' : '');
      btn.textContent = cfg.shortLabel || cfg.title;
      btn.dataset.tooltip = cfg.title;
      btn.addEventListener('click', () => {
        state.pitchMode = modeId;
        render();
      });
      bar.appendChild(btn);
    });
  }

  function renderHandlerAccordion(version, player) {
    const container = $('handler-accordion');
    if (!container) return;

    const prevScroll = container.scrollTop;
    const activeEl = document.activeElement;
    const focusedHandlerId = activeEl && activeEl.classList.contains('handler-acc-textarea')
      ? activeEl.dataset.handlerId
      : null;
    const selStart = focusedHandlerId ? activeEl.selectionStart : null;
    const selEnd = focusedHandlerId ? activeEl.selectionEnd : null;

    container.innerHTML = '';

    let lastGroup = null;
    HANDLERS.forEach((h) => {
      if (h.group !== lastGroup) {
        if (h.group === 'setpiece') {
          const grp = document.createElement('div');
          grp.className = 'handler-acc-group';
          grp.textContent = 'Стандарты';
          container.appendChild(grp);
        }
        lastGroup = h.group;
      }

      const isOpen = state.openHandlers.includes(h.id);
      const hasErr = version.errors.some((e) => e.scope === h.id && e.player === player.num);
      const src = player.handlers[h.id] || '';
      const lines = src.split('\n');
      const firstLine = (lines.find((l) => l.trim().length > 0) || '(пусто)').trim();

      const item = document.createElement('div');
      item.className = 'handler-acc-item' + (isOpen ? ' open' : '') + (hasErr ? ' has-error' : '');
      item.dataset.handlerId = h.id;
      if (isOpen && handlerCustomHeights[h.id]) {
        item.style.flex = `0 0 ${handlerCustomHeights[h.id]}px`;
      }

      const header = document.createElement('button');
      header.type = 'button';
      header.className = 'handler-acc-header';
      header.dataset.tooltip = h.ruName;
      header.dataset.tooltipCode = h.id;
      header.innerHTML = `
        <span class="handler-acc-head-left">
          <span class="handler-acc-chevron">▾</span>
          <span class="handler-acc-title">${escapeHtml(h.ruName)}</span>
          <span class="handler-acc-preview">${escapeHtml(firstLine)}</span>
        </span>
        <span class="handler-acc-head-right">
          <span class="handler-acc-lines">${lines.length} стр.</span>
          <span class="handler-acc-err-badge" aria-hidden="true">!</span>
        </span>
      `;

      header.addEventListener('click', () => {
        // Reset custom heights when toggling so open sections cleanly fill available space
        Object.keys(handlerCustomHeights).forEach((k) => { delete handlerCustomHeights[k]; });
        if (state.openHandlers.includes(h.id)) {
          state.openHandlers = state.openHandlers.filter((id) => id !== h.id);
        } else {
          state.openHandlers = [...state.openHandlers, h.id];
        }
        renderHandlerAccordion(getActiveVersion(), player);
      });

      const body = document.createElement('div');
      body.className = 'handler-acc-body';

      const ta = document.createElement('textarea');
      ta.className = 'handler-acc-textarea';
      ta.dataset.handlerId = h.id;
      ta.spellcheck = false;
      ta.value = src;

      ta.addEventListener('input', (e) => {
        const val = e.target.value;
        player.handlers[h.id] = val;
        markDirty();
        const curLines = val.split('\n');
        const previewEl = header.querySelector('.handler-acc-preview');
        const linesEl = header.querySelector('.handler-acc-lines');
        if (previewEl) previewEl.textContent = (curLines.find((l) => l.trim().length > 0) || '(пусто)').trim();
        if (linesEl) linesEl.textContent = `${curLines.length} стр.`;
      });

      const resizer = document.createElement('div');
      resizer.className = 'handler-acc-resizer';
      resizer.title = 'Перетащите для изменения высоты секции';
      let resizing = false;
      let startY = 0;
      let startH = 0;

      resizer.addEventListener('pointerdown', (e) => {
        resizing = true;
        startY = e.clientY;
        startH = item.getBoundingClientRect().height;
        resizer.classList.add('dragging');
        resizer.setPointerCapture(e.pointerId);
      });

      resizer.addEventListener('pointermove', (e) => {
        if (!resizing) return;
        const newH = Math.max(HANDLER_ITEM_MIN_HEIGHT, Math.round(startH + (e.clientY - startY)));
        handlerCustomHeights[h.id] = newH;
        item.style.flex = `0 0 ${newH}px`;
      });

      resizer.addEventListener('pointerup', () => {
        resizing = false;
        resizer.classList.remove('dragging');
      });

      body.appendChild(ta);
      body.appendChild(resizer);
      item.appendChild(header);
      item.appendChild(body);
      container.appendChild(item);
    });

    container.scrollTop = prevScroll;
    if (focusedHandlerId) {
      const targetTa = container.querySelector(`.handler-acc-textarea[data-handler-id="${focusedHandlerId}"]`);
      if (targetTa) {
        targetTa.focus();
        if (selStart !== null && selEnd !== null) targetTa.setSelectionRange(selStart, selEnd);
      }
    }
  }

  function renderInspectorSkills(rosterPlayer) {
    const titleEl = $('inspector-skills-title');
    const listEl = $('inspector-skills-list');
    if (!listEl) return;

    const pNumStr = String(rosterPlayer.num).padStart(2, '0');
    if (titleEl) titleEl.textContent = `Скиллы · #${pNumStr}`;

    listEl.innerHTML = '';
    SKILLS.forEach((skill) => {
      const val = rosterPlayer.skills[skill.id] || 10;
      const tierIdx = clamp(Math.floor(val / 10) - 1, 0, SKILL_LEVEL_COLORS.length - 1);
      const valColor = SKILL_LEVEL_COLORS[tierIdx];

      const row = document.createElement('div');
      row.className = 'inspector-skill-row';
      row.dataset.tooltip = `${skill.name}: ${val} — ${skill.desc}`;

      let barsHtml = '';
      for (let step = 1; step <= 10; step++) {
        const filled = val >= step * 10;
        const color = SKILL_LEVEL_COLORS[step - 1];
        barsHtml += `<span class="inspector-skill-bar${filled ? ' filled' : ''}" style="--bar-color: ${color};"></span>`;
      }

      row.innerHTML = `
        <span class="inspector-skill-name">${escapeHtml(skill.name)}</span>
        <span class="inspector-skill-bars" aria-hidden="true">${barsHtml}</span>
        <span class="inspector-skill-val" style="--bar-val-color: ${valColor};">${val}</span>
      `;
      listEl.appendChild(row);
    });
  }

  function renderAiPane(player, rosterPlayer) {
    const isPreamble = state.rightTab === 'preamble';
    const pNumStr = String(player.num).padStart(2, '0');
    const draftKey = isPreamble ? 'preamble' : `player-${player.num}`;
    const input = $('code-ai-input');

    renderInspectorSkills(rosterPlayer);

    $('inspector-sec-skills').classList.toggle('open', Boolean(state.inspectorSections.skills));
    $('inspector-sec-ai').classList.toggle('open', Boolean(state.inspectorSections.ai));

    if (isPreamble) {
      $('editor-ai-title').textContent = 'ИИ · Преамбула';
      $('ai-chat-context-label').textContent = 'Диалог по преамбуле команды';
      $('ai-chat-context-desc').textContent = 'Здесь появится история обсуждения общих блоков преамбулы с ИИ-ассистентом.';
      if (input) input.placeholder = 'Опишите общий блок или правку для преамбулы команды...';
    } else {
      $('editor-ai-title').textContent = `ИИ · Игрок #${pNumStr} (${player.role})`;
      $('ai-chat-context-label').textContent = `Диалог с игроком #${pNumStr} · ${rosterPlayer.name} (${player.role})`;
      $('ai-chat-context-desc').textContent = 'Здесь появится история обсуждения заданий с ИИ-ассистентом. Диалог привязан к текущему игроку.';
      if (input) input.placeholder = 'Опишите, как должен действовать выбранный игрок...';
    }

    if (input) {
      input.dataset.draftKey = draftKey;
      const savedDraft = aiDrafts[draftKey] || '';
      if (input.value !== savedDraft) input.value = savedDraft;
    }

    setAiPanelOpen(state.aiPanelOpen);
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
          state.rightTab = 'preamble';
          render();
          $('code-preamble').focus();
        } else {
          if (err.player) state.selectedPlayerNum = err.player;
          if (!state.openHandlers.includes(err.scope)) {
            state.openHandlers = [...state.openHandlers, err.scope];
          }
          state.rightTab = 'handlers';
          render();
          requestAnimationFrame(() => {
            const ta = document.querySelector(`.handler-acc-textarea[data-handler-id="${err.scope}"]`);
            if (ta) {
              ta.closest('.handler-acc-item').scrollIntoView({ block: 'nearest' });
              ta.focus();
            }
          });
        }
      });
      errList.appendChild(item);
    });
  }

  /* =========================================================================
   * Full-window Team Skills Modal (Dual budgeting: Team + Per-player)
   * ========================================================================= */

  function getPlayerSkillSum(player) {
    return SKILLS.reduce((acc, s) => acc + (player.skills[s.id] || 10), 0);
  }

  function getTeamSkillSum(roster) {
    return roster.reduce((acc, p) => acc + getPlayerSkillSum(p), 0);
  }

  function applyBudgetVisual(fillEl, remEl, used, cap) {
    const pct = clamp(Math.round((used / cap) * 100), 0, 100);
    const diff = cap - used;
    const isOver = diff < 0;
    const isWarn = !isOver && used / cap >= 0.9;

    fillEl.style.width = `${pct}%`;
    fillEl.classList.toggle('is-over', isOver);
    fillEl.classList.toggle('is-warn', isWarn);

    if (remEl) {
      remEl.classList.toggle('is-over', isOver);
      remEl.classList.toggle('is-warn', isWarn);
      remEl.textContent = isOver ? `Перерасход: +${Math.abs(diff)}` : `Свободно: ${diff}`;
    }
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

  function buildSkillCubes(currentValue, playerRemaining, teamRemaining, onChange) {
    const wrap = document.createElement('div');
    wrap.className = 'skill-cubes';
    for (let step = 1; step <= 10; step++) {
      const val = step * 10;
      const delta = val - currentValue;
      const color = SKILL_LEVEL_COLORS[step - 1];
      const exceedsPlayer = delta > 0 && delta > playerRemaining;
      const exceedsTeam = delta > 0 && delta > teamRemaining;
      const overBudget = exceedsPlayer || exceedsTeam;

      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'skill-cube' + (currentValue >= val ? ' filled' : '') + (overBudget ? ' over-budget' : '');
      btn.style.setProperty('--cube-color', color);
      btn.setAttribute('aria-label', `Установить значение ${val}`);

      if (exceedsPlayer && exceedsTeam) {
        btn.dataset.tooltip = `Уровень ${val} (+${delta}: превысит бюджет игрока и команды)`;
      } else if (exceedsPlayer) {
        btn.dataset.tooltip = `Уровень ${val} (+${delta}: превысит бюджет игрока)`;
      } else if (exceedsTeam) {
        btn.dataset.tooltip = `Уровень ${val} (+${delta}: превысит бюджет команды)`;
      } else {
        btn.dataset.tooltip = `Уровень ${val}`;
      }

      btn.addEventListener('click', () => onChange(val));
      wrap.appendChild(btn);
    }
    return wrap;
  }

  function renderSkillsModal() {
    if (!skillsDraftRoster) return;
    const team = getActiveTeam();
    const roster = skillsDraftRoster;
    renderTierLegend();

    $('skills-modal-title').textContent = `Скиллы команды · ${team.name}`;
    $('skills-modal-swatch').style.background = team.color;

    $$('#skills-axis-toggle .skills-axis-btn').forEach((btn) => {
      btn.classList.toggle('active', btn.dataset.skillsAxis === state.skillsViewMode);
    });

    // 1. Global Team Budget Banner & over-budget players check
    const teamUsed = getTeamSkillSum(roster);
    const teamRem = TEAM_SKILL_BUDGET - teamUsed;
    $('skills-team-budget-used').textContent = `${teamUsed} / ${TEAM_SKILL_BUDGET}`;
    applyBudgetVisual($('skills-team-budget-fill'), $('skills-team-budget-rem'), teamUsed, TEAM_SKILL_BUDGET);

    const overBudgetPlayers = roster.filter((p) => getPlayerSkillSum(p) > PLAYER_SKILL_BUDGET);

    // 2. Symmetrical Master-Detail: Left column selects active axis (Players OR Skills)
    const rosterList = $('skills-roster-list');
    const detailList = $('skills-detail-list');
    const playerBudgetBox = $('skills-player-budget-box');
    rosterList.innerHTML = '';
    detailList.innerHTML = '';

    if (state.skillsViewMode === 'by_skill') {
      playerBudgetBox.hidden = true;

      const activeSkill = SKILLS.find((s) => s.id === state.selectedSkillId) || SKILLS[0];
      state.selectedSkillId = activeSkill.id;

      const maxSkillSum = roster.length * 100;
      $('skills-roster-col-title').textContent = `Скиллы (${SKILLS.length})`;
      $('skills-roster-col-meta').textContent = `Макс: ${maxSkillSum}`;

      // Left column: 5 skills with team total progress bars
      SKILLS.forEach((skill) => {
        const totalPts = roster.reduce((acc, p) => acc + (p.skills[skill.id] || 10), 0);
        const pct = clamp(Math.round((totalPts / maxSkillSum) * 100), 0, 100);
        const isSel = skill.id === activeSkill.id;

        const row = document.createElement('button');
        row.type = 'button';
        row.className = 'skills-roster-row' + (isSel ? ' is-selected' : '');
        row.dataset.tooltip = skill.desc;
        row.innerHTML = `
          <div class="skills-roster-row-top">
            <span class="skill-row-num">${skill.short}</span>
            <span class="skill-row-name">${escapeHtml(skill.name)}</span>
            <span class="skills-roster-budget">${totalPts}/${maxSkillSum}</span>
          </div>
          <div class="skills-roster-mini-track">
            <div class="skills-roster-mini-fill" style="width: ${pct}%;"></div>
          </div>
        `;
        row.addEventListener('click', () => {
          state.selectedSkillId = skill.id;
          renderSkillsModal();
        });
        rosterList.appendChild(row);
      });

      // Right column: all 11 players for selected skill + each player's budget badge
      $('skills-detail-title').textContent = activeSkill.name;
      $('skills-detail-desc').textContent = activeSkill.desc;

      roster.forEach((player) => {
        const pNumStr = String(player.num).padStart(2, '0');
        const val = player.skills[activeSkill.id] || 10;
        const pSum = getPlayerSkillSum(player);
        const pRem = PLAYER_SKILL_BUDGET - pSum;
        const pOver = pRem < 0;
        const isSel = player.num === state.selectedPlayerNum;

        const row = document.createElement('div');
        row.className = 'skill-row is-clickable' + (isSel ? ' is-selected' : '');
        row.addEventListener('click', (e) => {
          if (e.target.closest('.skill-cube')) return;
          state.selectedPlayerNum = player.num;
          renderSkillsModal();
        });

        const label = document.createElement('div');
        label.className = 'skill-row-label';
        label.innerHTML = `
          <span class="skill-row-num">#${pNumStr}</span>
          <span class="skill-row-name">${escapeHtml(player.name)}</span>
          <span class="skill-row-role">${escapeHtml(player.role)}</span>
        `;

        const cubes = buildSkillCubes(val, pRem, teamRem, (newVal) => {
          player.skills[activeSkill.id] = newVal;
          state.selectedPlayerNum = player.num;
          renderSkillsModal();
        });

        const right = document.createElement('div');
        right.className = 'skill-row-right';
        right.innerHTML = `
          <span class="skill-row-budget${pOver ? ' is-over' : ''}" title="Бюджет игрока">${pSum}/${PLAYER_SKILL_BUDGET}</span>
          <span class="skill-row-val">${val}</span>
        `;

        row.appendChild(label);
        row.appendChild(cubes);
        row.appendChild(right);
        detailList.appendChild(row);
      });
    } else {
      playerBudgetBox.hidden = false;

      $('skills-roster-col-title').textContent = `Игроки (${roster.length})`;
      $('skills-roster-col-meta').textContent = `Лимит: ${PLAYER_SKILL_BUDGET}`;

      // Left column: all 11 players with individual budget bars
      roster.forEach((player) => {
        const pSum = getPlayerSkillSum(player);
        const isOver = pSum > PLAYER_SKILL_BUDGET;
        const isWarn = !isOver && pSum / PLAYER_SKILL_BUDGET >= 0.9;
        const pNumStr = String(player.num).padStart(2, '0');
        const pct = clamp(Math.round((pSum / PLAYER_SKILL_BUDGET) * 100), 0, 100);
        const isSel = player.num === state.selectedPlayerNum;

        const row = document.createElement('button');
        row.type = 'button';
        row.className = 'skills-roster-row' + (isSel ? ' is-selected' : '') + (isOver ? ' is-over' : '');
        row.innerHTML = `
          <div class="skills-roster-row-top">
            <span class="skill-row-num">#${pNumStr}</span>
            <span class="skill-row-name">${escapeHtml(player.name)}</span>
            <span class="skill-row-role">${escapeHtml(player.role)}</span>
            <span class="skills-roster-budget">${pSum}/${PLAYER_SKILL_BUDGET}</span>
          </div>
          <div class="skills-roster-mini-track">
            <div class="skills-roster-mini-fill${isOver ? ' is-over' : isWarn ? ' is-warn' : ''}" style="width: ${pct}%;"></div>
          </div>
        `;
        row.addEventListener('click', () => {
          state.selectedPlayerNum = player.num;
          renderSkillsModal();
        });
        rosterList.appendChild(row);
      });

      // Right column: 5 skills of the selected player
      const activePlayer = roster.find((p) => p.num === state.selectedPlayerNum) || roster[0];
      state.selectedPlayerNum = activePlayer.num;

      const pNumStr = String(activePlayer.num).padStart(2, '0');
      const pSum = getPlayerSkillSum(activePlayer);
      const pRem = PLAYER_SKILL_BUDGET - pSum;

      $('skills-detail-title').textContent = `Игрок #${pNumStr} · ${activePlayer.name} (${activePlayer.role})`;
      $('skills-detail-desc').textContent = 'Выберите игрока в списке слева или переключитесь на вид «По скиллу»';

      $('skills-player-budget-used').textContent = `${pSum} / ${PLAYER_SKILL_BUDGET}`;
      applyBudgetVisual($('skills-player-budget-fill'), $('skills-player-budget-rem'), pSum, PLAYER_SKILL_BUDGET);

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

        const cubes = buildSkillCubes(val, pRem, teamRem, (newVal) => {
          activePlayer.skills[skill.id] = newVal;
          renderSkillsModal();
        });

        const right = document.createElement('div');
        right.className = 'skill-row-right';
        right.innerHTML = `<span class="skill-row-val">${val}</span>`;

        row.appendChild(label);
        row.appendChild(cubes);
        row.appendChild(right);
        detailList.appendChild(row);
      });
    }

    // 4. Footer soft-cap validation
    const validationEl = $('skills-validation-msg');
    const saveBtn = $('btn-save-skills-modal');
    const issues = [];
    if (teamRem < 0) {
      issues.push(`превышен бюджет команды (+${Math.abs(teamRem)})`);
    }
    if (overBudgetPlayers.length > 0) {
      const nums = overBudgetPlayers.map((p) => `#${String(p.num).padStart(2, '0')}`).join(', ');
      issues.push(`превышен лимит игрока (${nums})`);
    }

    if (issues.length > 0) {
      validationEl.textContent = `Нельзя сохранить: ${issues.join('; ')}`;
      saveBtn.disabled = true;
    } else {
      validationEl.textContent = '';
      saveBtn.disabled = false;
    }
  }

  function openSkillsModal() {
    const team = getActiveTeam();
    const roster = ensureTeamRoster(team);
    skillsDraftRoster = JSON.parse(JSON.stringify(roster));
    renderSkillsModal();
    $('modal-skills').classList.add('open');
  }

  function closeSkillsModal() {
    skillsDraftRoster = null;
    $('modal-skills').classList.remove('open');
  }

  function saveSkillsModal() {
    if (!skillsDraftRoster) return;
    const team = getActiveTeam();
    team.roster = skillsDraftRoster;
    closeSkillsModal();
    render();
  }

  /* =========================================================================
   * Main Editor Render
   * ========================================================================= */

  function render() {
    const team = getActiveTeam();
    const roster = ensureTeamRoster(team);
    const tactic = getActiveTactic();
    const version = getActiveVersion();
    const player = version.players.find((p) => p.num === state.selectedPlayerNum) || version.players[0];
    const rosterPlayer = roster.find((p) => p.num === player.num) || roster[0];

    renderToolbar(team, tactic, version);

    // Right 2-tab switcher (Handlers | Preamble)
    $$('#editor-right-tabs .right-tab-btn').forEach((btn) => {
      const isActive = btn.dataset.rightTab === state.rightTab;
      btn.classList.toggle('active', isActive);
      btn.setAttribute('aria-selected', String(isActive));
    });
    ['handlers', 'preamble'].forEach((tabId) => {
      const panel = $(`right-tab-${tabId}`);
      if (panel) panel.classList.toggle('active', state.rightTab === tabId);
    });

    // Left pitch mode bar & legend
    renderPitchModeBar();
    updatePitchLegend();
    App.TacticalPitch.draw();

    // Center Tab 1: Player pill on tab & multi-accordion handlers
    const pNumStr = String(player.num).padStart(2, '0');
    const tabPill = $('tab-handler-player');
    if (tabPill) tabPill.textContent = `#${pNumStr}`;

    renderHandlerAccordion(version, player);

    // Center Tab 2: Preamble
    const preArea = $('code-preamble');
    if (preArea.value !== version.preamble) preArea.value = version.preamble;
    $('preamble-lines').textContent = `${version.preamble.split('\n').length} строк`;

    // Right Collapsible AI Panel
    renderAiPane(player, rosterPlayer);

    renderErrorsList(version);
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

  function initErrorsSplitter() {
    const errSplitter = $('code-errors-splitter');
    const errSec = $('sec-errors');
    if (!errSplitter || !errSec) return;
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

  function initAiSplitter() {
    const splitter = $('ai-col-splitter');
    const aiPane = $('editor-ai-pane');
    const mainSplit = document.querySelector('.editor-main-split');
    if (!splitter || !aiPane || !mainSplit) return;
    let dragging = false;

    splitter.addEventListener('pointerdown', (e) => {
      if (!state.aiPanelOpen) return;
      dragging = true;
      splitter.classList.add('dragging');
      splitter.setPointerCapture(e.pointerId);
    });

    splitter.addEventListener('pointermove', (e) => {
      if (!dragging) return;
      const rect = mainSplit.getBoundingClientRect();
      const newW = clamp(rect.right - e.clientX, 260, rect.width * 0.44);
      aiPane.style.width = `${Math.round(newW)}px`;
    });

    splitter.addEventListener('pointerup', () => {
      dragging = false;
      splitter.classList.remove('dragging');
    });
  }

  function init() {
    App.TacticalPitch.init({
      onSelectPlayer: () => render(),
      onPositionChange: () => markDirty(),
      onHoverChange: () => updatePitchReadout(),
    });

    // Right 2-tab switcher
    $$('#editor-right-tabs .right-tab-btn').forEach((btn) => {
      btn.addEventListener('click', () => setRightTab(btn.dataset.rightTab));
    });

    // Skills modal open/close/save & axis switcher
    $('btn-open-skills').addEventListener('click', openSkillsModal);
    $('btn-close-skills-modal').addEventListener('click', closeSkillsModal);
    $('btn-cancel-skills-modal').addEventListener('click', closeSkillsModal);
    $('btn-save-skills-modal').addEventListener('click', saveSkillsModal);
    $('modal-skills').addEventListener('click', (e) => {
      if (e.target === $('modal-skills')) closeSkillsModal();
    });

    $$('#skills-axis-toggle .skills-axis-btn').forEach((btn) => {
      btn.addEventListener('click', () => {
        state.skillsViewMode = btn.dataset.skillsAxis;
        renderSkillsModal();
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

    // Accordion headers scoped to IDE
    $$('#screen-editor .accordion-header').forEach((hdr) => {
      hdr.addEventListener('click', () => {
        $(hdr.dataset.toggle).classList.toggle('open');
        $$('#screen-editor .accordion-section').forEach((sec) => { sec.style.flex = ''; });
      });
    });

    initErrorsSplitter();
    initAiSplitter();

    // AI panel collapse / expand / toggle + draft persistence
    $('btn-toggle-ai').addEventListener('click', () => setAiPanelOpen(!state.aiPanelOpen));
    $('btn-collapse-ai').addEventListener('click', () => setAiPanelOpen(false));
    $('btn-expand-ai').addEventListener('click', () => setAiPanelOpen(true));

    $('code-ai-input').addEventListener('input', (e) => {
      const key = e.target.dataset.draftKey;
      if (key) aiDrafts[key] = e.target.value;
    });

    // Inspector accordion section toggles & quick "Edit skills" link
    $$('#editor-ai-pane [data-inspector-toggle]').forEach((hdr) => {
      hdr.addEventListener('click', (e) => {
        if (e.target.closest('button')) return;
        const secKey = hdr.dataset.inspectorToggle;
        state.inspectorSections[secKey] = !state.inspectorSections[secKey];
        $(`inspector-sec-${secKey}`).classList.toggle('open', state.inspectorSections[secKey]);
      });
    });

    $('btn-inspector-edit-skills').addEventListener('click', (e) => {
      e.stopPropagation();
      openSkillsModal();
    });

    // Preamble textarea
    $('code-preamble').addEventListener('input', (e) => {
      getActiveVersion().preamble = e.target.value;
      markDirty();
      $('preamble-lines').textContent = `${e.target.value.split('\n').length} строк`;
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
    setRightTab,
    openSkillsModal,
    closeSkillsModal,
    render,
    saveAndCompile,
    closeNewTacticModal,
  };
})(window.YNWA = window.YNWA || {});
