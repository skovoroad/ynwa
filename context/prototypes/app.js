/* YNWA v1 Interactive Prototype
 * Pure client-side prototype (no external dependencies, opens directly via file://)
 */

(() => {
  'use strict';

  // =========================================================================
  // CONSTANTS & DOMAIN MODEL
  // =========================================================================
  const GRID_COLS = 26; // A..Z (X axis, left to right)
  const GRID_ROWS = 40; // 1..40 (Z axis, 1 = own goal at bottom, 40 = opp goal at top)

  const HANDLERS = [
    { id: 'i_have_ball',            short: 'М',  group: 'play',     label: 'i_have_ball — Мяч у меня' },
    { id: 'ball_is_free',           short: 'С',  group: 'play',     label: 'ball_is_free — Мяч свободен' },
    { id: 'team_has_ball',          short: 'К',  group: 'play',     label: 'team_has_ball — Мяч у команды' },
    { id: 'opponent_has_ball',      short: 'П',  group: 'play',     label: 'opponent_has_ball — Мяч у соперника' },
    { id: 'team_has_set_piece',     short: 'СК', group: 'setpiece', label: 'team_has_set_piece — Стандарт команды' },
    { id: 'opponent_has_set_piece', short: 'СП', group: 'setpiece', label: 'opponent_has_set_piece — Стандарт соперника' },
    { id: 'i_have_set_piece',       short: 'СЯ', group: 'setpiece', label: 'i_have_set_piece — Я исполняю стандарт' },
  ];

  const PITCH_MODES = {
    base:    { title: 'Базовый сеттинг',  desc: 'Фигурка — база, стрелки — атака и защита' },
    corners: { title: 'Угловые',          desc: 'Два комплекта фигурок: у своих ворот и у ворот соперника' },
    restart: { title: 'Ввод мяча в игру', desc: 'Базовая позиция и две стрелки (свой / чужой ввод)' },
  };

  function colToLetter(col) {
    return String.fromCharCode(64 + col); // 1 -> A, 26 -> Z
  }

  function formatCell(col, row) {
    return `${colToLetter(col)}${row}`;
  }

  function clamp(val, min, max) {
    return Math.max(min, Math.min(max, val));
  }

  // =========================================================================
  // TEMPLATES & INITIAL DATA
  // =========================================================================
  const DEFAULT_PREAMBLE = `# Общая преамбула команды
block press_or_attack
    if is_among_closest_to_ball(count = 3) then
        decision: chase_ball
    end if
    decision: run_to_attack_position
end block

block press_or_defend
    if is_among_closest_to_ball(count = 3) then
        decision: chase_ball
    end if
    decision: run_to_defence_position
end block

block defender_with_ball
    let targets = teammates[6, 7, 8]
    for p in targets
    order by distance_to_me asc
    do
        decision: pass_to p
    end for
end block

block forward_with_ball
    if my_position in opponent_penalty_area then
        decision: kick_to_opponent_goal
    end if
    decision: dribble_to_opponent_goal
end block`;

  function buildDefaultHandlers(num) {
    const isGk = num === 1;
    const isDef = num >= 2 && num <= 5;
    const isFwd = num >= 9;
    return {
      i_have_ball: isGk
        ? `let targets = teammates[2, 3, 4, 5]\nfor p in targets\norder by distance_to_me asc\ndo\n    decision: pass_to p\nend for`
        : isDef
          ? `use defender_with_ball`
          : isFwd
            ? `use forward_with_ball`
            : `let targets = teammates[9, 10, 11]\nfor p in targets\norder by distance_to_me asc\ndo\n    decision: pass_to p\nend for`,
      ball_is_free: isGk
        ? `decision: run_to_defence_position`
        : `use press_or_attack`,
      team_has_ball: isGk
        ? `decision: run_to_defence_position`
        : `decision: run_to_attack_position`,
      opponent_has_ball: isGk
        ? `decision: run_to_defence_position`
        : `use press_or_defend`,
      team_has_set_piece: `decision: run_to_attack_position because "set-piece shape"`,
      opponent_has_set_piece: `decision: run_to_defence_position because "defend set piece"`,
      i_have_set_piece: `decision: run_to ball_position because "take set piece"`,
    };
  }

  function makeFormation(preset) {
    // 11 players: { num, role, base:{c,r}, attack:{c,r}, defense:{c,r}, cornerOwn:{c,r}, cornerOpp:{c,r}, restartBase:{c,r}, restartFwd:{c,r}, restartBack:{c,r} }
    const layouts = {
      '4-3-3': [
        [1,  'ВР', 13, 3,  13, 6,  13, 2],
        [2,  'ПЗ', 21, 11, 22, 22, 20, 7],
        [3,  'ЦЗ', 16, 10, 16, 17, 16, 6],
        [4,  'ЦЗ', 10, 10, 10, 17, 10, 6],
        [5,  'ЛЗ', 5,  11, 4,  22, 6,  7],
        [6,  'ОП', 13, 17, 13, 24, 13, 12],
        [7,  'ЦП', 18, 21, 19, 29, 17, 15],
        [8,  'ЦП', 8,  21, 7,  29, 9,  15],
        [9,  'ПН', 21, 28, 22, 35, 19, 21],
        [10, 'ЦН', 13, 30, 13, 37, 13, 23],
        [11, 'ЛН', 5,  28, 4,  35, 7,  21],
      ],
      '4-4-2': [
        [1,  'ВР', 13, 3,  13, 5,  13, 2],
        [2,  'ПЗ', 21, 10, 22, 20, 20, 6],
        [3,  'ЦЗ', 16, 9,  16, 15, 16, 5],
        [4,  'ЦЗ', 10, 9,  10, 15, 10, 5],
        [5,  'ЛЗ', 5,  10, 4,  20, 6,  6],
        [6,  'ПП', 21, 20, 22, 30, 20, 14],
        [7,  'ЦП', 16, 19, 16, 27, 15, 13],
        [8,  'ЦП', 10, 19, 10, 27, 11, 13],
        [9,  'ЛП', 5,  20, 4,  30, 6,  14],
        [10, 'ЦН', 16, 29, 17, 36, 15, 22],
        [11, 'ЦН', 10, 29, 9,  36, 11, 22],
      ],
      '3-5-2': [
        [1,  'ВР', 13, 3,  13, 6,  13, 2],
        [2,  'ЦЗ', 19, 10, 19, 16, 18, 6],
        [3,  'ЦЗ', 13, 9,  13, 15, 13, 5],
        [4,  'ЦЗ', 7,  10, 7,  16, 8,  6],
        [5,  'ПЛ', 23, 19, 23, 30, 21, 12],
        [6,  'ОП', 15, 17, 15, 23, 15, 11],
        [7,  'ОП', 11, 17, 11, 23, 11, 11],
        [8,  'ЛЛ', 3,  19, 3,  30, 5,  12],
        [9,  'АП', 13, 24, 13, 31, 13, 18],
        [10, 'ЦН', 17, 30, 18, 37, 16, 24],
        [11, 'ЦН', 9,  30, 8,  37, 10, 24],
      ],
    };

    const rows = layouts[preset] || layouts['4-3-3'];
    return rows.map(([num, role, bc, br, ac, ar, dc, dr]) => ({
      num,
      role,
      base:        { c: bc, r: br },
      attack:      { c: ac, r: ar },
      defense:     { c: dc, r: dr },
      cornerOwn:   { c: clamp(Math.round(bc * 0.7 + 4), 2, 25), r: clamp(Math.round(br * 0.35 + 1), 2, 16) },
      cornerOpp:   { c: clamp(Math.round(bc * 0.7 + 4), 2, 25), r: clamp(Math.round(24 + br * 0.45), 18, 39) },
      restartBase: { c: bc, r: clamp(Math.round(br * 0.85), 2, 20) },
      restartFwd:  { c: ac, r: clamp(Math.round(ar * 0.9), 4, 34) },
      restartBack: { c: dc, r: clamp(Math.round(dr * 0.85), 2, 18) },
      handlers:    buildDefaultHandlers(num),
    }));
  }

  const TEMPLATES = [
    { id: 'tpl-433', name: '4-3-3 Прессинг',  preset: '4-3-3', desc: 'Высокий прессинг тремя игроками и широкие фланги' },
    { id: 'tpl-442', name: '4-4-2 Классика',  preset: '4-4-2', desc: 'Компактные линии и быстрые передачи на пару форвардов' },
    { id: 'tpl-352', name: '3-5-2 Контроль',  preset: '3-5-2', desc: 'Плотный центр поля и активные латерали' },
  ];

  function createVersionFromPreset(name, preset, isPrimary = true) {
    return {
      id: 'ver-' + Math.random().toString(36).slice(2, 8),
      name,
      isPrimary,
      preamble: DEFAULT_PREAMBLE,
      players: makeFormation(preset),
      errors: [],
      valid: true,
    };
  }

  function cloneVersion(src, newName) {
    return {
      id: 'ver-' + Math.random().toString(36).slice(2, 8),
      name: newName,
      isPrimary: false,
      preamble: src.preamble,
      players: JSON.parse(JSON.stringify(src.players)),
      errors: [...src.errors],
      valid: src.valid,
    };
  }

  function createTacticFromTemplate(name, tpl) {
    return {
      id: 'tac-' + Math.random().toString(36).slice(2, 8),
      name,
      versions: [createVersionFromPreset('v1', tpl.preset, true)],
    };
  }

  // Predefined teams (always present in v1)
  const state = {
    teams: [
      {
        id: 'arsenal',
        name: 'Arsenal',
        short: 'ARS',
        color: '#ef4444',
        tactics: [
          createTacticFromTemplate('4-3-3 Основная', TEMPLATES[0]),
          createTacticFromTemplate('4-4-2 Оборона', TEMPLATES[1]),
        ],
      },
      {
        id: 'bournemouth',
        name: 'Bournemouth',
        short: 'BOU',
        color: '#38bdf8',
        tactics: [createTacticFromTemplate('4-4-2 Классика', TEMPLATES[1])],
      },
      {
        id: 'coventry',
        name: 'Coventry',
        short: 'COV',
        color: '#a78bfa',
        tactics: [createTacticFromTemplate('3-5-2 Контроль', TEMPLATES[2])],
      },
      {
        id: 'derby',
        name: 'Derby',
        short: 'DER',
        color: '#fbbf24',
        tactics: [createTacticFromTemplate('4-3-3 Прессинг', TEMPLATES[0])],
      },
    ],
    // Editor state
    activeTeamId: 'arsenal',
    activeTacticId: null,
    activeVersionId: null,
    selectedPlayerNum: 9,
    activeHandlerId: 'i_have_ball',
    pitchMode: 'base', // 'base' | 'corners' | 'restart'
    dirty: false,
    hoverCell: null,
    // Create / modal state
    createTemplateId: TEMPLATES[0].id,
    modalTemplateId: TEMPLATES[0].id,
  };

  // =========================================================================
  // NAVIGATION
  // =========================================================================
  function showScreen(id) {
    document.querySelectorAll('.screen').forEach((el) => el.classList.remove('active'));
    document.getElementById(`screen-${id}`).classList.add('active');

    if (id === 'create') renderCreateScreen();
    if (id === 'select') renderSelectScreen();
    if (id === 'editor') {
      renderEditor();
      requestAnimationFrame(resizeTacticalCanvas);
    }
    if (id === 'match-setup') renderMatchSetup();
    if (id === 'match') {
      startMatchSimulation();
    } else {
      stopMatchLoop();
    }
  }

  document.getElementById('btn-home-create').addEventListener('click', () => showScreen('create'));
  document.getElementById('btn-home-select').addEventListener('click', () => showScreen('select'));
  document.getElementById('btn-home-play').addEventListener('click', () => showScreen('match-setup'));

  document.querySelectorAll('[data-nav]').forEach((btn) => {
    btn.addEventListener('click', () => showScreen(btn.dataset.nav));
  });

  // =========================================================================
  // SCREEN 2: CREATE TEAM
  // =========================================================================
  function renderTemplateCards(containerId, selectedId, onSelect) {
    const grid = document.getElementById(containerId);
    grid.innerHTML = '';
    TEMPLATES.forEach((tpl) => {
      const card = document.createElement('div');
      card.className = 'template-card' + (tpl.id === selectedId ? ' selected' : '');
      card.innerHTML = `<div class="template-name">${tpl.name}</div>`;
      card.addEventListener('click', () => onSelect(tpl.id));
      grid.appendChild(card);
    });
  }

  function renderCreateScreen() {
    document.getElementById('input-team-name').value = '';
    document.getElementById('create-team-error').textContent = '';
    renderTemplateCards('create-template-grid', state.createTemplateId, (id) => {
      state.createTemplateId = id;
      renderTemplateCards('create-template-grid', state.createTemplateId, arguments.callee);
    });
    setTimeout(() => document.getElementById('input-team-name').focus(), 30);
  }

  function submitCreateTeam() {
    const input = document.getElementById('input-team-name');
    const errEl = document.getElementById('create-team-error');
    const name = input.value.trim();

    if (!name) {
      errEl.textContent = 'Введите название команды.';
      return;
    }
    if (state.teams.some((t) => t.name.toLowerCase() === name.toLowerCase())) {
      errEl.textContent = 'Команда с таким названием уже существует.';
      return;
    }

    const tpl = TEMPLATES.find((t) => t.id === state.createTemplateId) || TEMPLATES[0];
    const palette = ['#2ecc8b', '#f97316', '#ec4899', '#38bdf8', '#eab308'];
    const newTeam = {
      id: 'team-' + Date.now(),
      name,
      short: name.replace(/[^a-zA-Zа-яА-Я0-9]/g, '').slice(0, 3).toUpperCase() || 'NEW',
      color: palette[state.teams.length % palette.length],
      tactics: [createTacticFromTemplate(tpl.name, tpl)],
    };

    state.teams.push(newTeam);
    openTeamInEditor(newTeam.id);
  }

  document.getElementById('btn-confirm-create').addEventListener('click', submitCreateTeam);
  document.getElementById('input-team-name').addEventListener('keydown', (e) => {
    if (e.key === 'Enter' && !e.isComposing) submitCreateTeam();
  });

  // =========================================================================
  // SCREEN 3: SELECT TEAM
  // =========================================================================
  function renderSelectScreen() {
    const list = document.getElementById('select-team-list');
    list.innerHTML = '';

    state.teams.forEach((team) => {
      const row = document.createElement('div');
      row.className = 'team-row';
      row.innerHTML = `
        <div class="team-row-info">
          <div class="team-swatch" style="background: ${team.color};"></div>
          <div class="team-row-name">${team.name}</div>
        </div>
      `;
      row.addEventListener('click', () => openTeamInEditor(team.id));
      list.appendChild(row);
    });
  }

  // =========================================================================
  // SCREEN 4: TEAM EDITOR (IDE)
  // =========================================================================
  function getActiveTeam() {
    return state.teams.find((t) => t.id === state.activeTeamId) || state.teams[0];
  }

  function getActiveTactic() {
    const team = getActiveTeam();
    return team.tactics.find((t) => t.id === state.activeTacticId) || team.tactics[0];
  }

  function getPrimaryVersion(tactic) {
    return tactic.versions.find((v) => v.isPrimary) || tactic.versions[0];
  }

  function getActiveVersion() {
    const tactic = getActiveTactic();
    return tactic.versions.find((v) => v.id === state.activeVersionId) || getPrimaryVersion(tactic);
  }

  function openTeamInEditor(teamId) {
    state.activeTeamId = teamId;
    const team = getActiveTeam();
    const tactic = team.tactics[0];
    state.activeTacticId = tactic.id;
    state.activeVersionId = getPrimaryVersion(tactic).id;
    state.selectedPlayerNum = 9;
    state.activeHandlerId = 'i_have_ball';
    state.pitchMode = 'base';
    state.dirty = false;
    showScreen('editor');
  }

  function confirmDiscardIfDirty() {
    if (!state.dirty) return true;
    return window.confirm('Есть несохранённые изменения в текущей версии. Продолжить без сохранения?');
  }

  function compileVersion(version) {
    const errors = [];
    // Lightweight mock checks matching real FootballScript rules (e.g. `/` is forbidden, empty handler forbidden)
    if (version.preamble.includes('/')) {
      errors.push({ scope: 'preamble', msg: 'Преамбула: оператор деления "/" не поддерживается в FootballScript (DivisionNotSupported)' });
    }
    if (version.preamble.toLowerCase().includes('error')) {
      errors.push({ scope: 'preamble', msg: 'Преамбула: неизвестный идентификатор "error"' });
    }

    version.players.forEach((p) => {
      HANDLERS.forEach((h) => {
        const src = (p.handlers[h.id] || '').trim();
        if (!src) {
          errors.push({ scope: h.id, player: p.num, msg: `Игрок #${String(p.num).padStart(2, '0')} [${h.id}]: обязательный обработчик не может быть пустым` });
        } else if (src.includes('/')) {
          errors.push({ scope: h.id, player: p.num, msg: `Игрок #${String(p.num).padStart(2, '0')} [${h.id}]: оператор "/" не поддерживается в FootballScript` });
        } else if (src.toLowerCase().includes('error')) {
          errors.push({ scope: h.id, player: p.num, msg: `Игрок #${String(p.num).padStart(2, '0')} [${h.id}]: синтаксическая ошибка около "error"` });
        }
      });
    });

    version.errors = errors;
    version.valid = errors.length === 0;
    return version.valid;
  }

  function renderEditor() {
    const team = getActiveTeam();
    const tactic = getActiveTactic();
    const version = getActiveVersion();
    const player = version.players.find((p) => p.num === state.selectedPlayerNum) || version.players[0];

    document.getElementById('editor-team-name').textContent = team.name;

    // Tactic dropdown (+ New tactic option)
    const tacSelect = document.getElementById('select-tactic');
    tacSelect.innerHTML = '';
    team.tactics.forEach((t) => {
      const opt = document.createElement('option');
      opt.value = t.id;
      opt.textContent = `Тактика: ${t.name}`;
      if (t.id === tactic.id) opt.selected = true;
      tacSelect.appendChild(opt);
    });
    const newTacOpt = document.createElement('option');
    newTacOpt.value = '__new_tactic__';
    newTacOpt.textContent = '+ Новая тактика (из шаблона)...';
    tacSelect.appendChild(newTacOpt);

    // Version dropdown (+ New version clone option)
    const verSelect = document.getElementById('select-version');
    verSelect.innerHTML = '';
    tactic.versions.forEach((v) => {
      const opt = document.createElement('option');
      opt.value = v.id;
      opt.textContent = `${v.name}${v.isPrimary ? ' ★' : ''}${v.valid ? '' : ' [!]'}`;
      if (v.id === version.id) opt.selected = true;
      verSelect.appendChild(opt);
    });
    const newVerOpt = document.createElement('option');
    newVerOpt.value = '__new_version__';
    newVerOpt.textContent = '+ Новая версия (клон текущей)';
    verSelect.appendChild(newVerOpt);

    // Primary button
    const btnPrimary = document.getElementById('btn-primary-version');
    btnPrimary.classList.toggle('is-primary', version.isPrimary);
    btnPrimary.textContent = version.isPrimary ? '★ Основная' : '☆ Сделать основной';

    // Dirty & compile status dots (green = ok, yellow = warnings, red = errors)
    document.getElementById('editor-dirty-flag').style.display = state.dirty ? 'inline' : 'none';
    const hasWarnings = (version.warnings && version.warnings.length > 0);
    const dotState = !version.valid ? 'err' : (hasWarnings ? 'warn' : 'ok');
    const dotTitle = !version.valid
      ? `Ошибки компиляции: ${version.errors.length}`
      : (hasWarnings ? `Предупреждения: ${version.warnings.length}` : 'Скомпилировано без ошибок');
    ['editor-compile-dot', 'errors-compile-dot'].forEach((id) => {
      const dot = document.getElementById(id);
      if (dot) {
        dot.className = `status-dot ${dotState}`;
        dot.title = dotTitle;
      }
    });

    // Pitch mode strip & header
    document.querySelectorAll('#pitch-mode-strip .strip-btn').forEach((btn) => {
      btn.classList.toggle('active', btn.dataset.pitchMode === state.pitchMode);
    });
    document.getElementById('pitch-mode-title').textContent = PITCH_MODES[state.pitchMode].title;
    updatePitchLegend();
    updatePitchReadout();

    // 7 Handler icons strip
    const handlerStrip = document.getElementById('handler-strip');
    handlerStrip.innerHTML = '';
    HANDLERS.forEach((h, idx) => {
      if (idx === 4) {
        const div = document.createElement('div');
        div.className = 'icon-strip-divider';
        handlerStrip.appendChild(div);
      }
      const hasErr = version.errors.some((e) => e.scope === h.id && e.player === player.num);
      const btn = document.createElement('button');
      btn.className = 'strip-btn' + (h.id === state.activeHandlerId ? ' active' : '') + (hasErr ? ' has-error' : '');
      btn.title = h.label;
      btn.innerHTML = `${h.short}<span class="err-dot"></span>`;
      btn.addEventListener('click', () => {
        state.activeHandlerId = h.id;
        renderEditor();
      });
      handlerStrip.appendChild(btn);
    });

    // Preamble & Handler code editors
    const preArea = document.getElementById('code-preamble');
    if (preArea.value !== version.preamble) preArea.value = version.preamble;
    document.getElementById('preamble-lines').textContent = `${version.preamble.split('\n').length} строк`;

    const activeH = HANDLERS.find((h) => h.id === state.activeHandlerId) || HANDLERS[0];
    const pNumStr = String(player.num).padStart(2, '0');
    document.getElementById('handler-section-title').textContent = `Обработчик: ${activeH.id}`;
    document.getElementById('handler-player-meta').textContent = `Игрок #${pNumStr} (${player.role})`;
    document.getElementById('statusbar-player').textContent = `Игрок #${pNumStr} (${player.role}) · ${activeH.id}`;

    const hArea = document.getElementById('code-handler');
    const hVal = player.handlers[activeH.id] || '';
    if (hArea.value !== hVal) hArea.value = hVal;

    // Errors section
    const errList = document.getElementById('errors-list');
    errList.innerHTML = '';
    if (version.errors.length === 0) {
      errList.innerHTML = `<div class="error-empty">✓ Ошибок компиляции нет. Версия готова к запуску в матче.</div>`;
    } else {
      version.errors.forEach((err) => {
        const div = document.createElement('div');
        div.className = 'error-item';
        div.textContent = err.msg;
        errList.appendChild(div);
      });
    }

    drawTacticalPitch();
  }

  function updatePitchLegend() {
    const el = document.getElementById('pitch-legend-items');
    if (state.pitchMode === 'corners') {
      el.innerHTML = `
        <span><span class="legend-dot" style="background: #2ecc8b;"></span>Угловой (соперник)</span>
        <span><span class="legend-dot" style="background: #38bdf8;"></span>Угловой (свой)</span>
      `;
    } else if (state.pitchMode === 'restart') {
      el.innerHTML = `
        <span><span class="legend-dot" style="background: #2ecc8b;"></span>База</span>
        <span><span class="legend-dot" style="background: rgba(56, 189, 248, 0.55);"></span>Свой ввод ↑</span>
        <span><span class="legend-dot" style="background: rgba(148, 163, 184, 0.5);"></span>Чужой ввод ↓</span>
      `;
    } else {
      el.innerHTML = `
        <span><span class="legend-dot" style="background: #2ecc8b;"></span>База</span>
        <span><span class="legend-dot" style="background: rgba(56, 189, 248, 0.55);"></span>Атака ↑</span>
        <span><span class="legend-dot" style="background: rgba(148, 163, 184, 0.5);"></span>Защита ↓</span>
      `;
    }
  }

  function updatePitchReadout() {
    const pNumStr = String(state.selectedPlayerNum).padStart(2, '0');
    const cellText = state.hoverCell ? formatCell(state.hoverCell.c, state.hoverCell.r) : '—';
    document.getElementById('pitch-cell-readout').textContent = `Клетка: ${cellText} · Игрок #${pNumStr}`;
  }

  // Toolbar bindings
  document.getElementById('btn-editor-back').addEventListener('click', () => {
    if (confirmDiscardIfDirty()) showScreen('home');
  });

  document.getElementById('select-tactic').addEventListener('change', (e) => {
    const val = e.target.value;
    if (val === '__new_tactic__') {
      openNewTacticModal();
      renderEditor();
      return;
    }
    if (!confirmDiscardIfDirty()) {
      renderEditor();
      return;
    }
    state.activeTacticId = val;
    state.activeVersionId = getPrimaryVersion(getActiveTactic()).id;
    state.dirty = false;
    renderEditor();
  });

  document.getElementById('select-version').addEventListener('change', (e) => {
    const val = e.target.value;
    if (val === '__new_version__') {
      const tactic = getActiveTactic();
      const current = getActiveVersion();
      const nextNum = tactic.versions.length + 1;
      const cloned = cloneVersion(current, `v${nextNum}`);
      tactic.versions.push(cloned);
      state.activeVersionId = cloned.id;
      state.dirty = false;
      renderEditor();
      return;
    }
    if (!confirmDiscardIfDirty()) {
      renderEditor();
      return;
    }
    state.activeVersionId = val;
    state.dirty = false;
    renderEditor();
  });

  document.getElementById('btn-primary-version').addEventListener('click', () => {
    const tactic = getActiveTactic();
    const version = getActiveVersion();
    tactic.versions.forEach((v) => { v.isPrimary = v.id === version.id; });
    renderEditor();
  });

  function saveAndCompileCurrent() {
    const version = getActiveVersion();
    const ok = compileVersion(version);
    state.dirty = false;
    const errSec = document.getElementById('sec-errors');
    if (!ok) {
      errSec.classList.add('open');
    } else {
      errSec.classList.remove('open');
    }
    renderEditor();
  }

  document.getElementById('btn-save-version').addEventListener('click', saveAndCompileCurrent);
  window.addEventListener('keydown', (e) => {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 's') {
      if (document.getElementById('screen-editor').classList.contains('active')) {
        e.preventDefault();
        saveAndCompileCurrent();
      }
    }
  });

  // Pitch mode strip
  document.querySelectorAll('#pitch-mode-strip .strip-btn').forEach((btn) => {
    btn.addEventListener('click', () => {
      state.pitchMode = btn.dataset.pitchMode;
      renderEditor();
    });
  });

  // Accordion collapse/expand (reset custom flex height on toggle so open panes rebalance cleanly)
  document.querySelectorAll('.accordion-header').forEach((hdr) => {
    hdr.addEventListener('click', () => {
      const target = document.getElementById(hdr.dataset.toggle);
      target.classList.toggle('open');
      document.querySelectorAll('.accordion-section').forEach((sec) => {
        sec.style.flex = '';
      });
    });
  });

  // Draggable horizontal splitters between right-hand code sections
  document.querySelectorAll('.row-splitter').forEach((splitter) => {
    let dragging = false;
    let startY = 0;
    let topEl = null;
    let bottomEl = null;
    let startTopH = 0;
    let startBottomH = 0;

    splitter.addEventListener('pointerdown', (e) => {
      topEl = document.getElementById(splitter.dataset.splitTop);
      bottomEl = document.getElementById(splitter.dataset.splitBottom);
      if (!topEl || !bottomEl || !topEl.classList.contains('open') || !bottomEl.classList.contains('open')) return;

      // Freeze current heights of all open sections before dragging
      document.querySelectorAll('.accordion-section.open').forEach((sec) => {
        sec.style.flex = `0 0 ${Math.round(sec.getBoundingClientRect().height)}px`;
      });
      // Let the last open section absorb any rounding remainder
      const openSecs = Array.from(document.querySelectorAll('.accordion-section.open'));
      if (openSecs.length > 0 && openSecs[openSecs.length - 1] !== topEl && openSecs[openSecs.length - 1] !== bottomEl) {
        openSecs[openSecs.length - 1].style.flex = '1 1 0';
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
      const minH = 90;
      const total = startTopH + startBottomH;
      const delta = e.clientY - startY;
      const newTopH = clamp(startTopH + delta, minH, total - minH);
      const newBottomH = total - newTopH;
      topEl.style.flex = `0 0 ${Math.round(newTopH)}px`;
      bottomEl.style.flex = `0 0 ${Math.round(newBottomH)}px`;
    });

    splitter.addEventListener('pointerup', () => {
      dragging = false;
      splitter.classList.remove('dragging');
    });
  });

  // Code textareas
  document.getElementById('code-preamble').addEventListener('input', (e) => {
    getActiveVersion().preamble = e.target.value;
    state.dirty = true;
    document.getElementById('editor-dirty-flag').style.display = 'inline';
    document.getElementById('preamble-lines').textContent = `${e.target.value.split('\n').length} строк`;
  });

  document.getElementById('code-handler').addEventListener('input', (e) => {
    const version = getActiveVersion();
    const player = version.players.find((p) => p.num === state.selectedPlayerNum);
    if (player) {
      player.handlers[state.activeHandlerId] = e.target.value;
      state.dirty = true;
      document.getElementById('editor-dirty-flag').style.display = 'inline';
    }
  });

  // Modal: New Tactic from Template
  function openNewTacticModal() {
    document.getElementById('input-new-tactic-name').value = '';
    const rerender = (id) => {
      state.modalTemplateId = id;
      renderTemplateCards('modal-template-grid', state.modalTemplateId, rerender);
    };
    renderTemplateCards('modal-template-grid', state.modalTemplateId, rerender);
    document.getElementById('modal-new-tactic').classList.add('open');
    setTimeout(() => document.getElementById('input-new-tactic-name').focus(), 30);
  }

  function closeNewTacticModal() {
    document.getElementById('modal-new-tactic').classList.remove('open');
  }

  document.getElementById('btn-close-tactic-modal').addEventListener('click', closeNewTacticModal);
  document.getElementById('btn-cancel-tactic-modal').addEventListener('click', closeNewTacticModal);
  document.getElementById('btn-confirm-new-tactic').addEventListener('click', () => {
    const tpl = TEMPLATES.find((t) => t.id === state.modalTemplateId) || TEMPLATES[0];
    const name = document.getElementById('input-new-tactic-name').value.trim() || `${tpl.name} #${getActiveTeam().tactics.length + 1}`;
    const tactic = createTacticFromTemplate(name, tpl);
    getActiveTeam().tactics.push(tactic);
    state.activeTacticId = tactic.id;
    state.activeVersionId = tactic.versions[0].id;
    state.dirty = false;
    closeNewTacticModal();
    renderEditor();
  });

  // Modal: Contextual Help (?) for each editor window
  const HELP_CONTENT = {
    pitch: {
      title: '> СПРАВКА · ТАКТИЧЕСКОЕ ПОЛЕ',
      html: `
        <p>Поле отображается в ориентации «от себя» (свои ворота снизу, чужие сверху) с дискретной сеткой <code>26×40</code> (<code>A1..Z40</code>).</p>
        <ul>
          <li><b>Клик по игроку</b> — выбирает его для редактирования кода справа.</li>
          <li><b>Перетаскивание</b> — привязывается к клеткам сетки.</li>
          <li><b>Иконки слева</b>: <code>Б</code> (базовая позиция + стрелки атаки/защиты), <code>У</code> (угловые у своих и чужих ворот), <code>В</code> (ввод мяча в игру).</li>
        </ul>
      `,
    },
    preamble: {
      title: '> СПРАВКА · ПРЕАМБУЛА КОМАНДЫ',
      html: `
        <p>Общий код FootballScript для всей команды: именованные блоки <code>block ... end block</code>, которые можно переиспользовать у любого игрока через <code>use имя_блока</code>.</p>
        <ul>
          <li>Изменение блока в преамбуле сразу обновляет поведение всех ссылающихся игроков.</li>
          <li>На верхнем уровне преамбулы запрещены глобальные переменные.</li>
        </ul>
      `,
    },
    handler: {
      title: '> СПРАВКА · ОБРАБОТЧИКИ ИГРОКА',
      html: `
        <p>У каждого из 11 игроков есть <b>7 обязательных обработчиков</b>, переключаемых столбцом иконок слева:</p>
        <ul>
          <li>Игровые: <code>i_have_ball</code>, <code>ball_is_free</code>, <code>team_has_ball</code>, <code>opponent_has_ball</code>.</li>
          <li>Стандарты: <code>team_has_set_piece</code>, <code>opponent_has_set_piece</code>, <code>i_have_set_piece</code>.</li>
        </ul>
      `,
    },
    errors: {
      title: '> СПРАВКА · ОШИБКИ КОМПИЛЯЦИИ',
      html: `
        <p>Компиляция запускается автоматически при нажатии <b>«Сохранить»</b> (<code>Ctrl+S</code>).</p>
        <ul>
          <li>Цветная точка показывает статус: зелёная — ок, жёлтая — предупреждения, красная — ошибки.</li>
          <li>Невалидную версию можно сохранить как черновик, но запустить матч с ней нельзя.</li>
        </ul>
      `,
    },
  };

  function openHelpModal(topic) {
    const info = HELP_CONTENT[topic];
    if (!info) return;
    document.getElementById('help-modal-title').textContent = info.title;
    document.getElementById('help-modal-body').innerHTML = info.html;
    document.getElementById('modal-help').classList.add('open');
  }

  function closeHelpModal() {
    document.getElementById('modal-help').classList.remove('open');
  }

  document.querySelectorAll('.help-btn').forEach((btn) => {
    btn.addEventListener('click', (e) => {
      e.stopPropagation(); // Do not collapse/expand accordion when clicking "?"
      openHelpModal(btn.dataset.help);
    });
  });

  document.getElementById('btn-close-help-modal').addEventListener('click', closeHelpModal);
  document.getElementById('btn-ok-help-modal').addEventListener('click', closeHelpModal);
  document.getElementById('modal-help').addEventListener('click', (e) => {
    if (e.target.id === 'modal-help') closeHelpModal();
  });

  // =========================================================================
  // TACTICAL 2D PITCH CANVAS (Discrete 26x40 Grid, Drag & Drop)
  // =========================================================================
  const tacCanvas = document.getElementById('tactical-canvas');
  const tacCtx = tacCanvas.getContext('2d');
  let tacMetrics = { padL: 24, padR: 12, padT: 18, padB: 18, cell: 10, w: 296, h: 436, dpr: 1 };
  let dragTarget = null; // { playerNum, field: 'base'|'attack'|'defense'|'cornerOwn'|'cornerOpp'|'restartBase'|'restartFwd'|'restartBack' }

  function resizeTacticalCanvas() {
    const wrap = tacCanvas.parentElement;
    if (!wrap) return;
    const padL = 26;
    const padR = 12;
    const padT = 20;
    const padB = 20;
    const availW = Math.max(220, wrap.clientWidth - 4);
    const availH = Math.max(320, wrap.clientHeight - 4);
    const cell = Math.floor(Math.min((availW - padL - padR) / GRID_COLS, (availH - padT - padB) / GRID_ROWS));
    const w = cell * GRID_COLS + padL + padR;
    const h = cell * GRID_ROWS + padT + padB;
    const dpr = window.devicePixelRatio || 1;

    tacMetrics = { padL, padR, padT, padB, cell, w, h, dpr };
    tacCanvas.style.width = `${w}px`;
    tacCanvas.style.height = `${h}px`;
    tacCanvas.width = Math.round(w * dpr);
    tacCanvas.height = Math.round(h * dpr);
    tacCtx.setTransform(dpr, 0, 0, dpr, 0, 0);
    drawTacticalPitch();
  }

  // Draggable splitter between pitch pane and code pane
  const editorSplitter = document.getElementById('editor-splitter');
  const pitchPane = document.querySelector('.pitch-pane');
  let splitting = false;

  editorSplitter.addEventListener('pointerdown', (e) => {
    splitting = true;
    editorSplitter.classList.add('dragging');
    editorSplitter.setPointerCapture(e.pointerId);
  });

  editorSplitter.addEventListener('pointermove', (e) => {
    if (!splitting || !pitchPane) return;
    const workspace = document.querySelector('.editor-workspace');
    const wsRect = workspace.getBoundingClientRect();
    const stripW = 44;
    const newW = clamp(e.clientX - wsRect.left - stripW, 320, wsRect.width * 0.65);
    pitchPane.style.width = `${Math.round(newW)}px`;
    resizeTacticalCanvas();
  });

  editorSplitter.addEventListener('pointerup', () => {
    splitting = false;
    editorSplitter.classList.remove('dragging');
  });

  window.addEventListener('resize', () => {
    if (document.getElementById('screen-editor').classList.contains('active')) resizeTacticalCanvas();
    if (document.getElementById('screen-match').classList.contains('active')) resizeMatchCanvas();
  });

  function cellToPx(c, r) {
    // r=1 at bottom (own goal), r=40 at top (opponent goal)
    const { padL, padT, cell } = tacMetrics;
    return {
      x: padL + (c - 0.5) * cell,
      y: padT + (GRID_ROWS - r + 0.5) * cell,
    };
  }

  function pxToCell(x, y) {
    const { padL, padT, cell } = tacMetrics;
    const c = clamp(Math.floor((x - padL) / cell) + 1, 1, GRID_COLS);
    const r = clamp(GRID_ROWS - Math.floor((y - padT) / cell), 1, GRID_ROWS);
    return { c, r };
  }

  function drawArrow(ctx, x1, y1, x2, y2, color, width) {
    const dx = x2 - x1;
    const dy = y2 - y1;
    const len = Math.hypot(dx, dy);
    if (len < 4) return;
    const angle = Math.atan2(dy, dx);
    const head = Math.min(9, len * 0.35);

    ctx.save();
    ctx.strokeStyle = color;
    ctx.fillStyle = color;
    ctx.lineWidth = width;
    ctx.beginPath();
    ctx.moveTo(x1, y1);
    ctx.lineTo(x2, y2);
    ctx.stroke();

    ctx.beginPath();
    ctx.moveTo(x2, y2);
    ctx.lineTo(x2 - head * Math.cos(angle - 0.45), y2 - head * Math.sin(angle - 0.45));
    ctx.lineTo(x2 - head * Math.cos(angle + 0.45), y2 - head * Math.sin(angle + 0.45));
    ctx.closePath();
    ctx.fill();
    ctx.restore();
  }

  function drawTacticalPitch() {
    if (!tacMetrics.cell) return;
    const ctx = tacCtx;
    const { padL, padT, cell, w, h } = tacMetrics;
    const fieldW = cell * GRID_COLS;
    const fieldH = cell * GRID_ROWS;
    const monoFont = getComputedStyle(document.body).getPropertyValue('--font-mono');

    ctx.clearRect(0, 0, w, h);

    // Outer coordinate gutter background
    ctx.fillStyle = '#080e0c';
    ctx.fillRect(0, 0, w, h);

    // Pitch dark terminal background
    ctx.fillStyle = '#0c1714';
    ctx.fillRect(padL, padT, fieldW, fieldH);

    // Hovered column & row subtle crosshair highlight + exact cell highlight
    if (state.hoverCell) {
      const hx = padL + (state.hoverCell.c - 1) * cell;
      const hy = padT + (GRID_ROWS - state.hoverCell.r) * cell;
      ctx.fillStyle = 'rgba(46, 204, 139, 0.08)';
      ctx.fillRect(hx, padT, cell, fieldH);
      ctx.fillRect(padL, hy, fieldW, cell);

      ctx.fillStyle = 'rgba(46, 204, 139, 0.22)';
      ctx.fillRect(hx, hy, cell, cell);
    }

    // Discrete 26x40 Grid
    ctx.strokeStyle = 'rgba(46, 204, 139, 0.08)';
    ctx.lineWidth = 1;
    ctx.beginPath();
    for (let c = 0; c <= GRID_COLS; c++) {
      const x = padL + c * cell + 0.5;
      ctx.moveTo(x, padT);
      ctx.lineTo(x, padT + fieldH);
    }
    for (let r = 0; r <= GRID_ROWS; r++) {
      const y = padT + r * cell + 0.5;
      ctx.moveTo(padL, y);
      ctx.lineTo(padL + fieldW, y);
    }
    ctx.stroke();

    // Axis coordinate labels: columns A..Z (top & bottom) and rows 1..40 (left)
    const labelSize = Math.max(8, Math.min(10, Math.floor(cell * 0.72)));
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';

    for (let c = 1; c <= GRID_COLS; c++) {
      const isHoverCol = state.hoverCell && state.hoverCell.c === c;
      const x = padL + (c - 0.5) * cell;
      ctx.font = `${isHoverCol ? '700' : '400'} ${labelSize}px ${monoFont}`;
      ctx.fillStyle = isHoverCol ? '#34d399' : 'rgba(138, 160, 181, 0.55)';
      const letter = colToLetter(c);
      ctx.fillText(letter, x, padT * 0.5);
      ctx.fillText(letter, x, padT + fieldH + (h - padT - fieldH) * 0.55);
    }

    const rowStep = cell >= 11 ? 1 : 2;
    ctx.textAlign = 'right';
    for (let r = 1; r <= GRID_ROWS; r++) {
      const isHoverRow = state.hoverCell && state.hoverCell.r === r;
      if (!isHoverRow && r % rowStep !== 0 && r !== 1 && r !== GRID_ROWS) continue;
      // Avoid cluttering right next to the highlighted hovered row when skipping
      if (!isHoverRow && rowStep > 1 && state.hoverCell && Math.abs(state.hoverCell.r - r) === 1) continue;
      const y = padT + (GRID_ROWS - r + 0.5) * cell;
      ctx.font = `${isHoverRow ? '700' : '400'} ${labelSize}px ${monoFont}`;
      ctx.fillStyle = isHoverRow ? '#34d399' : 'rgba(138, 160, 181, 0.55)';
      ctx.fillText(String(r), padL - 5, y + 0.5);
    }

    // Regulation pitch lines (subtle terminal emerald)
    ctx.strokeStyle = 'rgba(46, 204, 139, 0.42)';
    ctx.lineWidth = 1.5;
    ctx.strokeRect(padL, padT, fieldW, fieldH);

    // Halfway line & center circle
    const midY = padT + fieldH / 2;
    const midX = padL + fieldW / 2;
    ctx.beginPath();
    ctx.moveTo(padL, midY);
    ctx.lineTo(padL + fieldW, midY);
    ctx.stroke();

    ctx.beginPath();
    ctx.arc(midX, midY, cell * 3.5, 0, Math.PI * 2);
    ctx.stroke();

    // Penalty areas (top = opponent, bottom = own)
    const penW = cell * 14;
    const penH = cell * 6;
    ctx.strokeRect(midX - penW / 2, padT, penW, penH);
    ctx.strokeRect(midX - penW / 2, padT + fieldH - penH, penW, penH);

    // Goals
    const goalW = cell * 4;
    ctx.strokeStyle = 'rgba(46, 204, 139, 0.7)';
    ctx.strokeRect(midX - goalW / 2, padT - 4, goalW, 4);
    ctx.strokeRect(midX - goalW / 2, padT + fieldH, goalW, 4);

    const version = getActiveVersion();
    const players = version.players;
    const rBase = Math.max(8, cell * 0.72);
    const rGhost = Math.max(6, cell * 0.54);

    // Layer 1: Semi-transparent arrows & ghost markers (always visible for whole team!)
    if (state.pitchMode === 'base' || state.pitchMode === 'restart') {
      const fwdKey = state.pitchMode === 'base' ? 'attack' : 'restartFwd';
      const backKey = state.pitchMode === 'base' ? 'defense' : 'restartBack';
      const baseKey = state.pitchMode === 'base' ? 'base' : 'restartBase';

      players.forEach((p) => {
        const isSel = p.num === state.selectedPlayerNum;
        const bp = cellToPx(p[baseKey].c, p[baseKey].r);
        const fp = cellToPx(p[fwdKey].c, p[fwdKey].r);
        const dp = cellToPx(p[backKey].c, p[backKey].r);

        // Semi-transparent arrows (brighter for selected player)
        drawArrow(ctx, bp.x, bp.y, fp.x, fp.y, isSel ? 'rgba(56, 189, 248, 0.72)' : 'rgba(56, 189, 248, 0.22)', isSel ? 2.2 : 1.3);
        drawArrow(ctx, bp.x, bp.y, dp.x, dp.y, isSel ? 'rgba(148, 163, 184, 0.72)' : 'rgba(148, 163, 184, 0.22)', isSel ? 2.2 : 1.3);

        // Always-visible semi-transparent gray/tinted player markers in attack & defense
        drawMarker(ctx, fp.x, fp.y, rGhost, String(p.num), isSel ? 'rgba(56, 189, 248, 0.35)' : 'rgba(148, 163, 184, 0.16)', isSel ? 'rgba(56, 189, 248, 0.85)' : 'rgba(148, 163, 184, 0.4)', isSel ? '#e0f2fe' : 'rgba(214, 226, 236, 0.55)', 9);
        drawMarker(ctx, dp.x, dp.y, rGhost, String(p.num), isSel ? 'rgba(148, 163, 184, 0.32)' : 'rgba(148, 163, 184, 0.14)', isSel ? 'rgba(203, 213, 225, 0.8)' : 'rgba(148, 163, 184, 0.35)', isSel ? '#f1f5f9' : 'rgba(214, 226, 236, 0.5)', 9);
      });

      // Layer 2: Base player markers
      players.forEach((p) => {
        const isSel = p.num === state.selectedPlayerNum;
        const bp = cellToPx(p[baseKey].c, p[baseKey].r);
        const rad = isSel ? rBase * 1.32 : rBase;
        if (isSel) {
          ctx.beginPath();
          ctx.arc(bp.x, bp.y, rad + 4, 0, Math.PI * 2);
          ctx.fillStyle = 'rgba(46, 204, 139, 0.22)';
          ctx.fill();
        }
        drawMarker(
          ctx, bp.x, bp.y, rad, String(p.num),
          isSel ? '#2ecc8b' : (p.num === 1 ? '#1e3a5f' : '#133128'),
          isSel ? '#a7f3d0' : '#2ecc8b',
          isSel ? '#07140f' : '#d6e2ec',
          isSel ? 12 : 10
        );
      });
    } else if (state.pitchMode === 'corners') {
      // Two sets of markers: own corners (blue) & opponent corners (emerald)
      players.forEach((p) => {
        const isSel = p.num === state.selectedPlayerNum;
        const ownP = cellToPx(p.cornerOwn.c, p.cornerOwn.r);
        const oppP = cellToPx(p.cornerOpp.c, p.cornerOpp.r);
        const rad = isSel ? rBase * 1.28 : rBase * 0.92;

        drawMarker(ctx, ownP.x, ownP.y, rad, String(p.num), isSel ? '#0284c7' : '#0f2744', '#38bdf8', '#e0f2fe', isSel ? 11 : 9);
        drawMarker(ctx, oppP.x, oppP.y, rad, String(p.num), isSel ? '#2ecc8b' : '#133128', '#34d399', isSel ? '#07140f' : '#d6e2ec', isSel ? 11 : 9);
      });
    }
  }

  function drawMarker(ctx, x, y, r, label, fill, stroke, textColor, fontSize) {
    ctx.save();
    ctx.beginPath();
    ctx.arc(x, y, r, 0, Math.PI * 2);
    ctx.fillStyle = fill;
    ctx.fill();
    ctx.lineWidth = 1.5;
    ctx.strokeStyle = stroke;
    ctx.stroke();

    ctx.fillStyle = textColor;
    ctx.font = `700 ${fontSize}px ${getComputedStyle(document.body).getPropertyValue('--font-mono')}`;
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.fillText(label, x, y + 0.5);
    ctx.restore();
  }

  function hitTestTactical(mx, my) {
    const version = getActiveVersion();
    const rHit = Math.max(12, tacMetrics.cell * 0.95);

    if (state.pitchMode === 'base' || state.pitchMode === 'restart') {
      const baseKey = state.pitchMode === 'base' ? 'base' : 'restartBase';
      const fwdKey = state.pitchMode === 'base' ? 'attack' : 'restartFwd';
      const backKey = state.pitchMode === 'base' ? 'defense' : 'restartBack';

      // Prioritize base markers first
      for (const p of version.players) {
        const pt = cellToPx(p[baseKey].c, p[baseKey].r);
        if (Math.hypot(mx - pt.x, my - pt.y) <= rHit) return { playerNum: p.num, field: baseKey };
      }
      // Then attack / defense ghost markers
      for (const p of version.players) {
        const fp = cellToPx(p[fwdKey].c, p[fwdKey].r);
        if (Math.hypot(mx - fp.x, my - fp.y) <= rHit) return { playerNum: p.num, field: fwdKey };
        const dp = cellToPx(p[backKey].c, p[backKey].r);
        if (Math.hypot(mx - dp.x, my - dp.y) <= rHit) return { playerNum: p.num, field: backKey };
      }
    } else if (state.pitchMode === 'corners') {
      for (const p of version.players) {
        const opp = cellToPx(p.cornerOpp.c, p.cornerOpp.r);
        if (Math.hypot(mx - opp.x, my - opp.y) <= rHit) return { playerNum: p.num, field: 'cornerOpp' };
        const own = cellToPx(p.cornerOwn.c, p.cornerOwn.r);
        if (Math.hypot(mx - own.x, my - own.y) <= rHit) return { playerNum: p.num, field: 'cornerOwn' };
      }
    }
    return null;
  }

  tacCanvas.addEventListener('pointerdown', (e) => {
    const rect = tacCanvas.getBoundingClientRect();
    const mx = e.clientX - rect.left;
    const my = e.clientY - rect.top;
    const hit = hitTestTactical(mx, my);
    if (hit) {
      dragTarget = hit;
      state.selectedPlayerNum = hit.playerNum;
      tacCanvas.setPointerCapture(e.pointerId);
      renderEditor();
    }
  });

  tacCanvas.addEventListener('pointermove', (e) => {
    const rect = tacCanvas.getBoundingClientRect();
    const mx = e.clientX - rect.left;
    const my = e.clientY - rect.top;
    const cell = pxToCell(mx, my);
    state.hoverCell = cell;
    updatePitchReadout();

    if (dragTarget) {
      const player = getActiveVersion().players.find((p) => p.num === dragTarget.playerNum);
      if (player) {
        const cur = player[dragTarget.field];
        if (cur.c !== cell.c || cur.r !== cell.r) {
          player[dragTarget.field] = { c: cell.c, r: cell.r };
          state.dirty = true;
          document.getElementById('editor-dirty-flag').style.display = 'inline';
        }
      }
    }
    drawTacticalPitch();
  });

  tacCanvas.addEventListener('pointerup', () => {
    dragTarget = null;
  });

  tacCanvas.addEventListener('pointerleave', () => {
    if (!dragTarget) {
      state.hoverCell = null;
      updatePitchReadout();
      drawTacticalPitch();
    }
  });

  // =========================================================================
  // SCREEN 5: MATCH SETUP (Champions League Theme)
  // =========================================================================
  const matchSelection = {
    teamA: 'arsenal',
    tacticA: null,
    teamB: 'bournemouth',
    tacticB: null,
  };

  function populateSidePicker(side) {
    const teamSel = document.getElementById(`match-team-${side}`);
    const tacSel = document.getElementById(`match-tactic-${side}`);
    const statusEl = document.getElementById(`match-status-${side}`);
    const keyTeam = side === 'a' ? 'teamA' : 'teamB';
    const keyTac = side === 'a' ? 'tacticA' : 'tacticB';

    teamSel.innerHTML = '';
    state.teams.forEach((t) => {
      const opt = document.createElement('option');
      opt.value = t.id;
      opt.textContent = t.name;
      if (t.id === matchSelection[keyTeam]) opt.selected = true;
      teamSel.appendChild(opt);
    });

    const team = state.teams.find((t) => t.id === matchSelection[keyTeam]) || state.teams[0];
    matchSelection[keyTeam] = team.id;

    tacSel.innerHTML = '';
    team.tactics.forEach((tac) => {
      const opt = document.createElement('option');
      opt.value = tac.id;
      opt.textContent = tac.name;
      if (tac.id === matchSelection[keyTac]) opt.selected = true;
      tacSel.appendChild(opt);
    });

    const tactic = team.tactics.find((t) => t.id === matchSelection[keyTac]) || team.tactics[0];
    matchSelection[keyTac] = tactic.id;
    const primary = getPrimaryVersion(tactic);

    if (primary.valid) {
      statusEl.className = 'version-pill ok';
      statusEl.textContent = primary.name;
      statusEl.title = `Основная версия ${primary.name} — готова к матчу`;
    } else {
      statusEl.className = 'version-pill err';
      statusEl.textContent = `${primary.name} !`;
      statusEl.title = `Ошибки компиляции (${primary.errors.length})`;
    }

    return primary.valid;
  }

  function renderMatchSetup() {
    const okA = populateSidePicker('a');
    const okB = populateSidePicker('b');
    const warn = document.getElementById('match-setup-warning');
    const startBtn = document.getElementById('btn-start-match');

    if (!okA || !okB) {
      warn.textContent = 'Нельзя запустить матч: основная версия одной из выбранных тактик содержит ошибки.';
      startBtn.disabled = true;
    } else {
      warn.textContent = '';
      startBtn.disabled = false;
    }
  }

  ['a', 'b'].forEach((side) => {
    document.getElementById(`match-team-${side}`).addEventListener('change', (e) => {
      matchSelection[side === 'a' ? 'teamA' : 'teamB'] = e.target.value;
      matchSelection[side === 'a' ? 'tacticA' : 'tacticB'] = null;
      renderMatchSetup();
    });
    document.getElementById(`match-tactic-${side}`).addEventListener('change', (e) => {
      matchSelection[side === 'a' ? 'tacticA' : 'tacticB'] = e.target.value;
      renderMatchSetup();
    });
  });

  document.getElementById('btn-start-match').addEventListener('click', () => showScreen('match'));

  // =========================================================================
  // SCREEN 6: MATCH VIEW (Horizontal 2D Pixel Pitch, UCL Broadcast HUD)
  // =========================================================================
  const matchCanvas = document.getElementById('match-canvas');
  const matchCtx = matchCanvas.getContext('2d');
  const MATCH_DURATION = 120; // 2:00 demo match
  let matchState = null;
  let matchRaf = null;
  let lastFrameTs = 0;

  function formatClock(sec) {
    const s = Math.max(0, Math.floor(sec));
    const mm = String(Math.floor(s / 60)).padStart(2, '0');
    const ss = String(s % 60).padStart(2, '0');
    return `${mm}:${ss}`;
  }

  let matchCssSize = { w: 640, h: 416 };

  function resizeMatchCanvas() {
    const stage = document.querySelector('.match-stage');
    const col = document.getElementById('match-pitch-col');
    if (!stage || !col) return;
    const scoreboardReserve = 56; // 44px scoreboard + 10px gap
    const availW = Math.max(240, stage.clientWidth - 40);
    const availH = Math.max(160, stage.clientHeight - 32 - scoreboardReserve);
    const aspect = 40 / 26; // Horizontal 104.6m x 68m
    let w = availW;
    let h = w / aspect;
    if (h > availH) {
      h = availH;
      w = h * aspect;
    }
    const fw = Math.floor(w);
    const fh = Math.floor(h);
    const dpr = window.devicePixelRatio || 1;
    matchCssSize = { w: fw, h: fh };
    matchCanvas.style.width = `${fw}px`;
    matchCanvas.style.height = `${fh}px`;
    matchCanvas.width = Math.round(fw * dpr);
    matchCanvas.height = Math.round(fh * dpr);
    matchCtx.setTransform(dpr, 0, 0, dpr, 0, 0);
    col.style.width = `${fw}px`;
    if (matchState) drawMatchFrame();
  }

  function startMatchSimulation() {
    const teamA = state.teams.find((t) => t.id === matchSelection.teamA) || state.teams[0];
    const teamB = state.teams.find((t) => t.id === matchSelection.teamB) || state.teams[1];
    const tacA = teamA.tactics.find((t) => t.id === matchSelection.tacticA) || teamA.tactics[0];
    const tacB = teamB.tactics.find((t) => t.id === matchSelection.tacticB) || teamB.tactics[0];

    document.getElementById('tv-name-a').textContent = teamA.short;
    document.getElementById('tv-name-b').textContent = teamB.short;
    document.getElementById('tv-kit-a').style.background = teamA.color;
    document.getElementById('tv-kit-b').style.background = teamB.color;

    matchState = {
      teamA,
      teamB,
      playersA: getPrimaryVersion(tacA).players,
      playersB: getPrimaryVersion(tacB).players,
      playTime: 0,
      simTime: 0, // Furthest simulated time (scrubbing forward past this is forbidden!)
      paused: false,
      goalTimesA: [28, 86],
      goalTimesB: [54],
    };

    document.getElementById('btn-match-pause').textContent = '⏸ Пауза';
    document.getElementById('tv-paused-pill').classList.remove('visible');

    resizeMatchCanvas();
    lastFrameTs = performance.now();
    stopMatchLoop();
    matchRaf = requestAnimationFrame(matchLoop);
  }

  function stopMatchLoop() {
    if (matchRaf) {
      cancelAnimationFrame(matchRaf);
      matchRaf = null;
    }
  }

  function matchLoop(ts) {
    const dt = Math.min(0.05, (ts - lastFrameTs) / 1000);
    lastFrameTs = ts;

    if (matchState && !matchState.paused) {
      // Advance playback; if at the frontier, advance simulation too
      if (matchState.playTime < MATCH_DURATION) {
        matchState.playTime = Math.min(MATCH_DURATION, matchState.playTime + dt * 2.5);
        if (matchState.playTime > matchState.simTime) {
          matchState.simTime = matchState.playTime;
        }
      }
    }

    drawMatchFrame();
    updateMatchHud();
    matchRaf = requestAnimationFrame(matchLoop);
  }

  function updateMatchHud() {
    if (!matchState) return;
    const t = matchState.playTime;
    const scoreA = matchState.goalTimesA.filter((g) => g <= t).length;
    const scoreB = matchState.goalTimesB.filter((g) => g <= t).length;

    document.getElementById('tv-score').textContent = `${scoreA} : ${scoreB}`;
    document.getElementById('tv-clock').textContent = formatClock(t);

    const simPct = (matchState.simTime / MATCH_DURATION) * 100;
    const playPct = (matchState.playTime / MATCH_DURATION) * 100;
    document.getElementById('timeline-simulated').style.width = `${simPct}%`;
    document.getElementById('timeline-played').style.width = `${playPct}%`;
    document.getElementById('timeline-thumb').style.left = `${playPct}%`;

    document.getElementById('timeline-current').textContent = `Просмотр: ${formatClock(t)}`;
    document.getElementById('timeline-sim-limit').textContent =
      `Симуляция: ${formatClock(matchState.simTime)} / ${formatClock(MATCH_DURATION)} (перемотка вперёд ограничена этой точкой)`;
  }

  function drawMatchFrame() {
    if (!matchState) return;
    const ctx = matchCtx;
    const w = matchCssSize.w;
    const h = matchCssSize.h;
    const padL = 24;
    const padR = 24;
    const padT = 22;
    const padB = 22;
    const fw = w - padL - padR;
    const fh = h - padT - padB;
    const cellX = fw / GRID_ROWS; // 40 rows along horizontal length (1..40)
    const cellY = fh / GRID_COLS; // 26 columns along vertical width (A..Z)
    const cellSize = Math.min(cellX, cellY);
    const t = matchState.playTime;
    const monoFont = getComputedStyle(document.body).getPropertyValue('--font-mono');

    ctx.imageSmoothingEnabled = false;

    // Transparent coordinate gutter so numbers float cleanly on the midnight-blue background
    ctx.clearRect(0, 0, w, h);

    // Brightly lit Champions League striped green pitch
    const stripes = 10;
    const sw = fw / stripes;
    for (let i = 0; i < stripes; i++) {
      ctx.fillStyle = i % 2 === 0 ? '#1f8a4c' : '#249c57';
      ctx.fillRect(Math.floor(padL + i * sw), padT, Math.ceil(sw), fh);
    }

    // Subtle floodlight radial glow
    const glow = ctx.createRadialGradient(padL + fw / 2, padT + fh / 2, fh * 0.1, padL + fw / 2, padT + fh / 2, fw * 0.65);
    glow.addColorStop(0, 'rgba(255, 255, 255, 0.08)');
    glow.addColorStop(1, 'rgba(7, 18, 38, 0.2)');
    ctx.fillStyle = glow;
    ctx.fillRect(padL, padT, fw, fh);

    // Subtle 40x26 tactical grid overlay (no hover highlight in match view)
    ctx.strokeStyle = 'rgba(255, 255, 255, 0.12)';
    ctx.lineWidth = 1;
    ctx.beginPath();
    for (let r = 0; r <= GRID_ROWS; r++) {
      const x = Math.round(padL + r * cellX) + 0.5;
      ctx.moveTo(x, padT);
      ctx.lineTo(x, padT + fh);
    }
    for (let c = 0; c <= GRID_COLS; c++) {
      const y = Math.round(padT + c * cellY) + 0.5;
      ctx.moveTo(padL, y);
      ctx.lineTo(padL + fw, y);
    }
    ctx.stroke();

    // Coordinate graduation along pitch edges (1..40 top/bottom, A..Z left/right)
    const labelSize = Math.max(8, Math.min(10, Math.floor(Math.min(cellX, cellY) * 0.72)));
    ctx.font = `400 ${labelSize}px ${monoFont}`;
    ctx.fillStyle = 'rgba(203, 226, 245, 0.7)';
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';

    const rowStep = cellX >= 15 ? 1 : 2;
    for (let r = 1; r <= GRID_ROWS; r++) {
      if (r % rowStep !== 0 && r !== 1 && r !== GRID_ROWS) continue;
      const x = padL + (r - 0.5) * cellX;
      ctx.fillText(String(r), x, padT * 0.5);
      ctx.fillText(String(r), x, padT + fh + padB * 0.55);
    }

    const colStep = cellY >= 11 ? 1 : 2;
    for (let c = 1; c <= GRID_COLS; c++) {
      if (c % colStep !== 0 && c !== 1 && c !== GRID_COLS) continue;
      const y = padT + (c - 0.5) * cellY;
      const letter = colToLetter(c);
      ctx.fillText(letter, padL * 0.5, y + 0.5);
      ctx.fillText(letter, padL + fw + padR * 0.5, y + 0.5);
    }

    // Crisp white pitch lines
    ctx.strokeStyle = 'rgba(255, 255, 255, 0.9)';
    ctx.lineWidth = 2;
    ctx.strokeRect(padL, padT, fw, fh);

    // Center line & circle
    const midX = padL + fw / 2;
    const midY = padT + fh / 2;
    ctx.beginPath();
    ctx.moveTo(midX, padT);
    ctx.lineTo(midX, padT + fh);
    ctx.stroke();

    ctx.beginPath();
    ctx.arc(midX, midY, fh * 0.14, 0, Math.PI * 2);
    ctx.stroke();

    // Penalty boxes (left = Team A, right = Team B)
    const boxW = fw * 0.16;
    const boxH = fh * 0.56;
    ctx.strokeRect(padL, midY - boxH / 2, boxW, boxH);
    ctx.strokeRect(padL + fw - boxW, midY - boxH / 2, boxW, boxH);

    // Goals
    const goalH = fh * 0.18;
    ctx.fillStyle = 'rgba(255, 255, 255, 0.22)';
    ctx.fillRect(padL - 8, midY - goalH / 2, 8, goalH);
    ctx.fillRect(padL + fw, midY - goalH / 2, 8, goalH);
    ctx.strokeRect(padL - 8, midY - goalH / 2, 8, goalH);
    ctx.strokeRect(padL + fw, midY - goalH / 2, 8, goalH);

    // Deterministic demo ball motion
    const bx = padL + fw * (0.5 + 0.36 * Math.sin(t * 0.55) * Math.cos(t * 0.21));
    const by = padT + fh * (0.5 + 0.32 * Math.sin(t * 0.78));

    // Pixel-art players scaled proportionally to cellSize (Team A attacks right, Team B attacks left)
    const pHalf = Math.max(5, Math.round(cellSize * 0.42));
    const pSize = pHalf * 2;
    const pFont = Math.max(8, Math.round(cellSize * 0.56));

    function drawPixelPlayer(px, py, shirtColor, num) {
      const ix = Math.round(px);
      const iy = Math.round(py);
      ctx.fillStyle = 'rgba(0, 0, 0, 0.35)';
      ctx.fillRect(ix - pHalf, iy + pHalf - 1, pSize, Math.max(3, Math.round(pHalf * 0.6)));
      ctx.fillStyle = shirtColor;
      ctx.fillRect(ix - pHalf, iy - pHalf, pSize, pSize);
      ctx.strokeStyle = '#071226';
      ctx.lineWidth = 1;
      ctx.strokeRect(ix - pHalf - 0.5, iy - pHalf - 0.5, pSize + 1, pSize + 1);
      ctx.fillStyle = '#ffffff';
      ctx.font = `700 ${pFont}px monospace`;
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';
      ctx.fillText(String(num), ix, iy + 0.5);
    }

    matchState.playersA.forEach((p) => {
      const baseX = padL + ((p.base.r - 0.5) / GRID_ROWS) * fw;
      const baseY = padT + ((p.base.c - 0.5) / GRID_COLS) * fh;
      const dx = p.num === 1 ? 0 : Math.sin(t * 0.9 + p.num) * cellSize * 1.1 + (bx - midX) * 0.18;
      const dy = p.num === 1 ? Math.sin(t * 1.1) * cellSize * 0.7 : Math.cos(t * 0.7 + p.num) * cellSize * 0.9;
      drawPixelPlayer(clamp(baseX + dx, padL + pHalf + 2, padL + fw - pHalf - 2), clamp(baseY + dy, padT + pHalf + 2, padT + fh - pHalf - 2), p.num === 1 ? '#eab308' : matchState.teamA.color, p.num);
    });

    matchState.playersB.forEach((p) => {
      const baseX = padL + (1 - (p.base.r - 0.5) / GRID_ROWS) * fw;
      const baseY = padT + (1 - (p.base.c - 0.5) / GRID_COLS) * fh;
      const dx = p.num === 1 ? 0 : Math.cos(t * 0.85 + p.num) * cellSize * 1.1 + (bx - midX) * 0.18;
      const dy = p.num === 1 ? Math.cos(t * 1.1) * cellSize * 0.7 : Math.sin(t * 0.75 + p.num) * cellSize * 0.9;
      drawPixelPlayer(clamp(baseX + dx, padL + pHalf + 2, padL + fw - pHalf - 2), clamp(baseY + dy, padT + pHalf + 2, padT + fh - pHalf - 2), p.num === 1 ? '#10b981' : matchState.teamB.color, p.num);
    });

    // Pixel ball scaled proportionally to cellSize
    const bHalf = Math.max(3, Math.round(cellSize * 0.26));
    const bSize = bHalf * 2;
    ctx.fillStyle = 'rgba(0, 0, 0, 0.35)';
    ctx.fillRect(Math.round(bx) - bHalf + 1, Math.round(by) + bHalf - 1, bSize - 1, Math.max(2, Math.round(bHalf * 0.7)));
    ctx.fillStyle = '#ffffff';
    ctx.fillRect(Math.round(bx) - bHalf, Math.round(by) - bHalf, bSize, bSize);
    ctx.strokeStyle = '#071226';
    ctx.strokeRect(Math.round(bx) - bHalf - 0.5, Math.round(by) - bHalf - 0.5, bSize + 1, bSize + 1);
  }

  document.getElementById('btn-match-pause').addEventListener('click', () => {
    if (!matchState) return;
    matchState.paused = !matchState.paused;
    document.getElementById('btn-match-pause').textContent = matchState.paused ? '▶ Продолжить' : '⏸ Пауза';
    document.getElementById('tv-paused-pill').classList.toggle('visible', matchState.paused);
  });

  document.getElementById('btn-match-exit').addEventListener('click', () => {
    stopMatchLoop();
    showScreen('match-setup');
  });

  // Timeline scrubbing (strictly clamped to [0, matchState.simTime])
  const timelineBar = document.getElementById('timeline-bar');
  let scrubbing = false;

  function scrubToClientX(clientX) {
    if (!matchState) return;
    const rect = timelineBar.getBoundingClientRect();
    const ratio = clamp((clientX - rect.left) / rect.width, 0, 1);
    const requestedTime = ratio * MATCH_DURATION;
    // Forbidden to scrub forward past furthest simulated time!
    matchState.playTime = Math.min(requestedTime, matchState.simTime);
    drawMatchFrame();
    updateMatchHud();
  }

  timelineBar.addEventListener('pointerdown', (e) => {
    scrubbing = true;
    timelineBar.setPointerCapture(e.pointerId);
    scrubToClientX(e.clientX);
  });

  timelineBar.addEventListener('pointermove', (e) => {
    if (scrubbing) scrubToClientX(e.clientX);
  });

  timelineBar.addEventListener('pointerup', () => {
    scrubbing = false;
  });
})();

