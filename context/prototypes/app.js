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
    {
      id: 'i_have_ball',
      ruName: 'Мяч у меня',
      group: 'play',
      // Ball inside focus crosshair ("I have the ball")
      svg: `<svg class="ui-icon" viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="square">
        <circle cx="9" cy="9" r="3.2"/>
        <path d="M9 2v2.2M9 13.8V16M2 9h2.2M13.8 9H16"/>
      </svg>`,
    },
    {
      id: 'ball_is_free',
      ruName: 'Мяч свободен',
      group: 'play',
      // Ball inside dashed circle (loose / free ball)
      svg: `<svg class="ui-icon" viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="1.5">
        <circle cx="9" cy="9" r="6" stroke-dasharray="2.5 2.5"/>
        <circle cx="9" cy="9" r="2.2" fill="currentColor" stroke="none"/>
      </svg>`,
    },
    {
      id: 'team_has_ball',
      ruName: 'Мяч у команды',
      group: 'play',
      // Upward attack arrow + ball dot
      svg: `<svg class="ui-icon" viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="square" stroke-linejoin="miter">
        <path d="M9 11.5V3.5M5.2 7L9 3.2L12.8 7"/>
        <circle cx="9" cy="14.2" r="1.8" fill="currentColor" stroke="none"/>
      </svg>`,
    },
    {
      id: 'opponent_has_ball',
      ruName: 'Мяч у соперника',
      group: 'play',
      // Defense shield
      svg: `<svg class="ui-icon" viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="miter">
        <path d="M9 2.5L14.5 4.5V9.2C14.5 12.5 12.1 14.7 9 16C5.9 14.7 3.5 12.5 3.5 9.2V4.5L9 2.5Z"/>
      </svg>`,
    },
    {
      id: 'i_have_set_piece',
      ruName: 'Я исполняю стандарт',
      group: 'setpiece',
      // Set-piece flag + star ("I take the set piece")
      svg: `<svg class="ui-icon" viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="square">
        <path d="M4 15.5V3M4 3l5.5 2-5.5 2"/>
        <path d="M12.5 8.5v5M10 11h5"/>
      </svg>`,
    },
    {
      id: 'team_has_set_piece',
      ruName: 'Стандарт команды',
      group: 'setpiece',
      // Set-piece flag + upward attack arrow
      svg: `<svg class="ui-icon" viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="square">
        <path d="M4 15.5V3M4 3l5.5 2-5.5 2"/>
        <path d="M12.5 15V8.5M10.2 10.8L12.5 8.5l2.3 2.3"/>
      </svg>`,
    },
    {
      id: 'opponent_has_set_piece',
      ruName: 'Стандарт соперника',
      group: 'setpiece',
      // Set-piece flag + defense shield
      svg: `<svg class="ui-icon" viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="square">
        <path d="M3.5 15.5V3M3.5 3l5 1.8-5 1.8"/>
        <path d="M12.2 8.2L15.5 9.4V12C15.5 13.8 14.1 15 12.2 15.7C10.3 15 8.9 13.8 8.9 12V9.4L12.2 8.2Z"/>
      </svg>`,
    },
  ];

  const PITCH_MODES = {
    base_attack: { title: 'База и атака', kind: 'pair', baseKey: 'base', shiftKey: 'attack', tone: 'attack', shiftLabel: 'Атака ↑' },
    base_defense: { title: 'База и защита', kind: 'pair', baseKey: 'base', shiftKey: 'defense', tone: 'defense', shiftLabel: 'Защита ↓' },
    corner_opp: { title: 'Угловой в атаке', kind: 'single', key: 'cornerOpp', tone: 'attack', label: 'У ворот соперника' },
    corner_own: { title: 'Угловой в защите', kind: 'single', key: 'cornerOwn', tone: 'defense', label: 'У своих ворот' },
    restart_own: { title: 'Ввод мяча (свой)', kind: 'pair', baseKey: 'base', shiftKey: 'restartFwd', tone: 'attack', shiftLabel: 'Свой ввод ↑' },
    restart_opp: { title: 'Ввод мяча (чужой)', kind: 'pair', baseKey: 'base', shiftKey: 'restartBack', tone: 'defense', shiftLabel: 'Чужой ввод ↓' },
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
        [1, 'ВР', 13, 3, 13, 6, 13, 2],
        [2, 'ПЗ', 21, 11, 22, 22, 20, 7],
        [3, 'ЦЗ', 16, 10, 16, 17, 16, 6],
        [4, 'ЦЗ', 10, 10, 10, 17, 10, 6],
        [5, 'ЛЗ', 5, 11, 4, 22, 6, 7],
        [6, 'ОП', 13, 17, 13, 24, 13, 12],
        [7, 'ЦП', 18, 21, 19, 29, 17, 15],
        [8, 'ЦП', 8, 21, 7, 29, 9, 15],
        [9, 'ПН', 21, 28, 22, 35, 19, 21],
        [10, 'ЦН', 13, 30, 13, 37, 13, 23],
        [11, 'ЛН', 5, 28, 4, 35, 7, 21],
      ],
      '4-4-2': [
        [1, 'ВР', 13, 3, 13, 5, 13, 2],
        [2, 'ПЗ', 21, 10, 22, 20, 20, 6],
        [3, 'ЦЗ', 16, 9, 16, 15, 16, 5],
        [4, 'ЦЗ', 10, 9, 10, 15, 10, 5],
        [5, 'ЛЗ', 5, 10, 4, 20, 6, 6],
        [6, 'ПП', 21, 20, 22, 30, 20, 14],
        [7, 'ЦП', 16, 19, 16, 27, 15, 13],
        [8, 'ЦП', 10, 19, 10, 27, 11, 13],
        [9, 'ЛП', 5, 20, 4, 30, 6, 14],
        [10, 'ЦН', 16, 29, 17, 36, 15, 22],
        [11, 'ЦН', 10, 29, 9, 36, 11, 22],
      ],
      '3-5-2': [
        [1, 'ВР', 13, 3, 13, 6, 13, 2],
        [2, 'ЦЗ', 19, 10, 19, 16, 18, 6],
        [3, 'ЦЗ', 13, 9, 13, 15, 13, 5],
        [4, 'ЦЗ', 7, 10, 7, 16, 8, 6],
        [5, 'ПЛ', 23, 19, 23, 30, 21, 12],
        [6, 'ОП', 15, 17, 15, 23, 15, 11],
        [7, 'ОП', 11, 17, 11, 23, 11, 11],
        [8, 'ЛЛ', 3, 19, 3, 30, 5, 12],
        [9, 'АП', 13, 24, 13, 31, 13, 18],
        [10, 'ЦН', 17, 30, 18, 37, 16, 24],
        [11, 'ЦН', 9, 30, 8, 37, 10, 24],
      ],
    };

    const rows = layouts[preset] || layouts['4-3-3'];
    return rows.map(([num, role, bc, br, ac, ar, dc, dr]) => ({
      num,
      role,
      base: { c: bc, r: br },
      attack: { c: ac, r: ar },
      defense: { c: dc, r: dr },
      cornerOwn: { c: clamp(Math.round(bc * 0.7 + 4), 2, 25), r: clamp(Math.round(br * 0.35 + 1), 2, 16) },
      cornerOpp: { c: clamp(Math.round(bc * 0.7 + 4), 2, 25), r: clamp(Math.round(24 + br * 0.45), 18, 39) },
      restartFwd: { c: ac, r: clamp(Math.round(ar * 0.9), 4, 34) },
      restartBack: { c: dc, r: clamp(Math.round(dr * 0.85), 2, 18) },
      handlers: buildDefaultHandlers(num),
    }));
  }

  const TEMPLATES = [
    { id: 'tpl-433', name: '4-3-3 Прессинг', preset: '4-3-3', desc: 'Высокий прессинг тремя игроками и широкие фланги' },
    { id: 'tpl-442', name: '4-4-2 Классика', preset: '4-4-2', desc: 'Компактные линии и быстрые передачи на пару форвардов' },
    { id: 'tpl-352', name: '3-5-2 Контроль', preset: '3-5-2', desc: 'Плотный центр поля и активные латерали' },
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

  function buildSampleTeams() {
    return [
      {
        id: 'arsenal',
        name: 'Arsenal',
        short: 'ARS',
        color: '#ef4444',
        tactics: [
          createTacticFromTemplate('4-3-3 Прессинг', TEMPLATES[0]),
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
    ];
  }

  // Start with 0 own teams to demonstrate first-time onboarding (toggleable via prototype button)
  const state = {
    teams: [],
    // Editor state
    activeTeamId: null,
    activeTacticId: null,
    activeVersionId: null,
    selectedPlayerNum: 9,
    activeHandlerId: 'i_have_ball',
    pitchMode: 'base_attack', // 'base_attack' | 'base_defense' | 'corner_opp' | 'corner_own' | 'restart_own' | 'restart_opp'
    dirty: false,
    hoverCell: null,
    // Create / modal state
    createTemplateId: TEMPLATES[0].id,
    modalTemplateId: TEMPLATES[0].id,
    // Match launch origin ('home' for demo match, 'match-setup' for regular match)
    matchOrigin: 'match-setup',
    isDemoMatch: false,
  };

  // Built-in opponents catalog (always available on Match Setup even with 0 own teams)
  const BUILTIN_OPPONENTS = buildSampleTeams();

  // =========================================================================
  // NAVIGATION & HOME SCREEN
  // =========================================================================
  function renderHomeScreen() {
    const count = state.teams.length;
    const countPill = document.getElementById('home-team-count');
    const protoBtn = document.getElementById('btn-proto-toggle-teams');

    countPill.textContent = String(count);
    countPill.style.opacity = count === 0 ? '0.45' : '1';
    protoBtn.textContent = count === 0
      ? 'Прототип: 0 команд -> загрузить 4'
      : `Прототип: ${count} команд -> сбросить в 0`;
  }

  function openDemoIntro(origin = 'home') {
    state.isDemoMatch = true;
    state.matchOrigin = origin;
    showScreen('demo-intro');
  }

  function launchDemoMatch() {
    state.isDemoMatch = true;
    showScreen('match');
  }

  function showScreen(id) {
    document.querySelectorAll('.screen').forEach((el) => el.classList.remove('active'));
    document.getElementById(`screen-${id}`).classList.add('active');

    if (id === 'home') renderHomeScreen();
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
  document.getElementById('btn-home-play').addEventListener('click', () => {
    state.isDemoMatch = false;
    state.matchOrigin = 'match-setup';
    showScreen('match-setup');
  });
  document.getElementById('link-home-demo').addEventListener('click', () => openDemoIntro('home'));
  document.getElementById('btn-demo-intro-start').addEventListener('click', launchDemoMatch);
  document.getElementById('btn-demo-intro-cancel').addEventListener('click', () => showScreen(state.matchOrigin || 'home'));
  document.getElementById('link-home-howto').addEventListener('click', () => openHelpModal('howto'));
  document.getElementById('btn-proto-toggle-teams').addEventListener('click', () => {
    if (state.teams.length === 0) {
      state.teams = buildSampleTeams();
      state.activeTeamId = state.teams[0].id;
    } else {
      state.teams = [];
      state.activeTeamId = null;
    }
    renderHomeScreen();
  });

  document.querySelectorAll('[data-nav]').forEach((btn) => {
    btn.addEventListener('click', () => showScreen(btn.dataset.nav));
  });

  // =========================================================================
  // SCREEN 2: CREATE TEAM
  // =========================================================================
  function buildMiniFormationSvg(preset) {
    const players = makeFormation(preset);
    const w = 48;
    const h = 64;
    const pad = 4;
    const fw = w - pad * 2;
    const fh = h - pad * 2;
    const dots = players.map((p) => {
      const cx = (pad + ((p.base.c - 0.5) / GRID_COLS) * fw).toFixed(1);
      const cy = (pad + ((GRID_ROWS - p.base.r + 0.5) / GRID_ROWS) * fh).toFixed(1);
      const fill = p.num === 1 ? '#38bdf8' : '#34d399';
      return `<circle cx="${cx}" cy="${cy}" r="2.1" fill="${fill}"/>`;
    }).join('');

    return `<svg class="template-mini-pitch" viewBox="0 0 ${w} ${h}" aria-hidden="true">
      <rect x="${pad}" y="${pad}" width="${fw}" height="${fh}" rx="2" fill="#0c1714" stroke="rgba(16,185,129,0.38)" stroke-width="1"/>
      <line x1="${pad}" y1="${h / 2}" x2="${w - pad}" y2="${h / 2}" stroke="rgba(16,185,129,0.22)" stroke-width="1"/>
      <circle cx="${w / 2}" cy="${h / 2}" r="6" fill="none" stroke="rgba(16,185,129,0.22)" stroke-width="1"/>
      ${dots}
    </svg>`;
  }

  function renderTemplateCards(containerId, selectedId, onSelect) {
    const grid = document.getElementById(containerId);
    grid.innerHTML = '';
    TEMPLATES.forEach((tpl) => {
      const card = document.createElement('div');
      card.className = 'template-card' + (tpl.id === selectedId ? ' selected' : '');
      card.innerHTML = `
        ${buildMiniFormationSvg(tpl.preset)}
        <div class="template-card-text">
          <div class="template-name">${tpl.name}</div>
          <div class="template-desc">${tpl.desc}</div>
        </div>
      `;
      card.addEventListener('click', () => onSelect(tpl.id));
      grid.appendChild(card);
    });
  }

  function updateCreateSubmitState() {
    const input = document.getElementById('input-team-name');
    const errEl = document.getElementById('create-team-error');
    const btn = document.getElementById('btn-confirm-create');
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

  function renderCreateScreen() {
    document.getElementById('input-team-name').value = '';
    document.getElementById('create-team-error').textContent = '';
    const onSelect = (id) => {
      state.createTemplateId = id;
      renderTemplateCards('create-template-grid', state.createTemplateId, onSelect);
    };
    renderTemplateCards('create-template-grid', state.createTemplateId, onSelect);
    updateCreateSubmitState();
    setTimeout(() => document.getElementById('input-team-name').focus(), 30);
  }

  function submitCreateTeam() {
    if (!updateCreateSubmitState()) return;
    const input = document.getElementById('input-team-name');
    const name = input.value.trim();

    const tpl = TEMPLATES.find((t) => t.id === state.createTemplateId) || TEMPLATES[0];
    const palette = ['#10b981', '#f97316', '#ec4899', '#38bdf8', '#eab308'];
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
  document.getElementById('input-team-name').addEventListener('input', updateCreateSubmitState);
  document.getElementById('input-team-name').addEventListener('keydown', (e) => {
    if (e.key === 'Enter' && !e.isComposing) submitCreateTeam();
  });

  // =========================================================================
  // SCREEN 3: MY TEAMS (SELECT TEAM)
  // =========================================================================
  function pluralizeTactics(n) {
    const mod10 = n % 10;
    const mod100 = n % 100;
    if (mod10 === 1 && mod100 !== 11) return `${n} тактика`;
    if (mod10 >= 2 && mod10 <= 4 && (mod100 < 10 || mod100 >= 20)) return `${n} тактики`;
    return `${n} тактик`;
  }

  function renderSelectTeamList() {
    const list = document.getElementById('select-team-list');
    const searchWrap = document.querySelector('.select-search-wrap');
    const query = (document.getElementById('input-select-search').value || '').trim().toLowerCase();
    list.innerHTML = '';

    if (state.teams.length === 0) {
      searchWrap.style.display = 'none';
      list.innerHTML = `
        <div class="empty-teams-state">
          <p class="empty-card-title">Список команд пуст</p>
          <p class="empty-card-sub">Созданные команды появятся здесь.</p>
        </div>
      `;
      return;
    }

    searchWrap.style.display = 'block';
    const filtered = state.teams.filter((t) => t.name.toLowerCase().includes(query));
    if (filtered.length === 0) {
      list.innerHTML = `<div class="empty-search-state">Команды не найдены</div>`;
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
            <div class="team-row-name">${team.name}</div>
            <div class="team-row-meta">${pluralizeTactics(team.tactics.length)}</div>
          </div>
        </div>
        <div class="team-row-right">
          <span class="status-badge ${badgeClass}" data-tooltip="${badgeTip}">${badgeGlyph}</span>
          <span class="team-row-arrow">→</span>
        </div>
      `;
      row.addEventListener('click', () => openTeamInEditor(team.id));
      list.appendChild(row);
    });
  }

  function renderSelectScreen() {
    const searchInput = document.getElementById('input-select-search');
    searchInput.value = '';
    renderSelectTeamList();
    setTimeout(() => searchInput.focus(), 30);
  }

  document.getElementById('input-select-search').addEventListener('input', renderSelectTeamList);
  document.getElementById('btn-select-create').addEventListener('click', () => showScreen('create'));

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

  function openTeamInEditor(teamId, tacticId = null) {
    state.activeTeamId = teamId;
    const team = getActiveTeam();
    const tactic = (tacticId && team.tactics.find((t) => t.id === tacticId)) || team.tactics[0];
    state.activeTacticId = tactic.id;
    state.activeVersionId = getPrimaryVersion(tactic).id;
    state.selectedPlayerNum = 9;
    state.activeHandlerId = 'i_have_ball';
    state.pitchMode = 'base_attack';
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
    document.getElementById('editor-team-swatch').style.background = team.color;

    // Tactic dropdown (pure selection, creation via + button)
    const tacSelect = document.getElementById('select-tactic');
    tacSelect.innerHTML = '';
    team.tactics.forEach((t) => {
      const opt = document.createElement('option');
      opt.value = t.id;
      opt.textContent = t.name;
      if (t.id === tactic.id) opt.selected = true;
      tacSelect.appendChild(opt);
    });

    // Version dropdown (pure selection, cloning via + button)
    const verSelect = document.getElementById('select-version');
    verSelect.innerHTML = '';
    tactic.versions.forEach((v) => {
      const opt = document.createElement('option');
      opt.value = v.id;
      opt.textContent = `${v.name}${v.isPrimary ? ' ★' : ''}${v.valid ? '' : ' [!]'}`;
      if (v.id === version.id) opt.selected = true;
      verSelect.appendChild(opt);
    });

    // Primary version star indicator / action (unified ★ symbol, quiet in version group)
    const btnPrimary = document.getElementById('btn-primary-version');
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

    // Dirty & compile status badges (ok = ✓, err = !, stale = • when dirty)
    updateCompileStatusUi(version);

    // Pitch mode strip & header
    document.querySelectorAll('#pitch-mode-strip .strip-btn').forEach((btn) => {
      btn.classList.toggle('active', btn.dataset.pitchMode === state.pitchMode);
    });
    document.getElementById('pitch-mode-title').textContent = PITCH_MODES[state.pitchMode].title;
    updatePitchLegend();
    updatePitchReadout();

    // 7 Handler SVG icons strip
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
      btn.dataset.tooltip = h.ruName;
      btn.dataset.tooltipCode = h.id;
      btn.setAttribute('aria-label', `${h.ruName} (${h.id})`);
      btn.innerHTML = `${h.svg}<span class="err-dot"></span>`;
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
    document.getElementById('handler-section-title').textContent = activeH.ruName;
    document.getElementById('handler-player-meta').textContent = `Игрок #${pNumStr} (${player.role})`;

    const hArea = document.getElementById('code-handler');
    const hVal = player.handlers[activeH.id] || '';
    if (hArea.value !== hVal) hArea.value = hVal;

    // Errors section (clickable jump-to-error)
    const errList = document.getElementById('errors-list');
    errList.innerHTML = '';
    if (version.errors.length === 0) {
      errList.innerHTML = `<div class="error-empty">✓ Ошибок компиляции нет. Версия готова к запуску в матче.</div>`;
    } else {
      version.errors.forEach((err) => {
        const div = document.createElement('div');
        div.className = 'error-item';
        div.textContent = err.msg;
        div.dataset.tooltip = 'Перейти к месту ошибки';
        div.addEventListener('click', () => {
          if (err.scope === 'preamble') {
            document.getElementById('sec-preamble').classList.add('open');
            document.getElementById('code-preamble').focus();
          } else {
            if (err.player) state.selectedPlayerNum = err.player;
            state.activeHandlerId = err.scope;
            document.getElementById('sec-handler').classList.add('open');
            renderEditor();
            document.getElementById('code-handler').focus();
          }
        });
        errList.appendChild(div);
      });
    }

    drawTacticalPitch();
  }

  function updateCompileStatusUi(version) {
    document.getElementById('editor-dirty-flag').style.display = state.dirty ? 'inline' : 'none';
    const hasWarnings = (version.warnings && version.warnings.length > 0);
    let badgeState, badgeGlyph, badgeTip;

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
      const badge = document.getElementById(id);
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
    const el = document.getElementById('pitch-legend-items');
    const mode = PITCH_MODES[state.pitchMode] || PITCH_MODES.base_attack;
    if (mode.kind === 'single') {
      const dotColor = mode.tone === 'attack' ? '#10b981' : '#38bdf8';
      el.innerHTML = `
        <span><span class="legend-dot" style="background: ${dotColor};"></span>${mode.label}</span>
      `;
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
    document.getElementById('pitch-cell-readout').textContent = `Клетка: ${cellText} · Игрок #${pNumStr}`;
  }

  // Toolbar bindings
  document.getElementById('btn-editor-back').addEventListener('click', () => {
    if (confirmDiscardIfDirty()) showScreen('home');
  });

  document.getElementById('select-tactic').addEventListener('change', (e) => {
    const val = e.target.value;
    if (!confirmDiscardIfDirty()) {
      renderEditor();
      return;
    }
    state.activeTacticId = val;
    state.activeVersionId = getPrimaryVersion(getActiveTactic()).id;
    state.dirty = false;
    renderEditor();
  });

  document.getElementById('btn-new-tactic').addEventListener('click', () => {
    if (!confirmDiscardIfDirty()) return;
    openNewTacticModal();
  });

  document.getElementById('select-version').addEventListener('change', (e) => {
    const val = e.target.value;
    if (!confirmDiscardIfDirty()) {
      renderEditor();
      return;
    }
    state.activeVersionId = val;
    state.dirty = false;
    renderEditor();
  });

  document.getElementById('btn-new-version').addEventListener('click', () => {
    const tactic = getActiveTactic();
    const current = getActiveVersion();
    const nextNum = tactic.versions.length + 1;
    const cloned = cloneVersion(current, `v${nextNum}`);
    tactic.versions.push(cloned);
    state.activeVersionId = cloned.id;
    // Preserve dirty flag if cloning from unsaved edits so user knows clone needs save/compile
    renderEditor();
  });

  document.getElementById('btn-primary-version').addEventListener('click', () => {
    const tactic = getActiveTactic();
    const version = getActiveVersion();
    if (version.isPrimary || !version.valid) return;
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
      return;
    }

    if (e.key === ' ' && document.getElementById('screen-match').classList.contains('active')) {
      e.preventDefault();
      toggleMatchPauseOrReplay();
      return;
    }

    if (document.getElementById('screen-match').classList.contains('active') && (e.key === 'ArrowLeft' || e.key === 'ArrowRight')) {
      if (!matchState) return;
      e.preventDefault();
      const delta = e.key === 'ArrowLeft' ? -5 : 5;
      matchState.playTime = clamp(matchState.playTime + delta, 0, matchState.simTime);
      drawMatchFrame();
      updateMatchHud();
      return;
    }

    if (e.key === 'Escape') {
      if (document.getElementById('modal-help').classList.contains('open')) {
        closeHelpModal();
        return;
      }
      if (document.getElementById('modal-new-tactic').classList.contains('open')) {
        closeNewTacticModal();
        return;
      }
      if (document.getElementById('screen-demo-intro').classList.contains('active')) {
        showScreen(state.matchOrigin || 'home');
        return;
      }
      const backScreens = ['screen-create', 'screen-select', 'screen-match-setup'];
      if (backScreens.some((id) => document.getElementById(id).classList.contains('active'))) {
        showScreen('home');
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
      const minTop = topEl.id === 'sec-handler' ? 228 : 90;
      const minBot = bottomEl.id === 'sec-handler' ? 228 : 90;
      const total = startTopH + startBottomH;
      const delta = e.clientY - startY;
      const newTopH = clamp(startTopH + delta, minTop, Math.max(minTop, total - minBot));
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
    markDirty();
    document.getElementById('preamble-lines').textContent = `${e.target.value.split('\n').length} строк`;
  });

  document.getElementById('code-handler').addEventListener('input', (e) => {
    const version = getActiveVersion();
    const player = version.players.find((p) => p.num === state.selectedPlayerNum);
    if (player) {
      player.handlers[state.activeHandlerId] = e.target.value;
      markDirty();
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

  // Modal: Contextual Help (?) for each editor window + Home "How to"
  const HELP_CONTENT = {
    howto: {
      title: 'Как работает Football::Code',
      html: `
        <p><b>Football::Code</b> — футбольный менеджер, в котором вы программируете поведение своей команды, а затем смотрите, как она играет на поле.</p>
        <ul>
          <li><b>1. Создайте команду</b> — выберите один из готовых шаблонов расстановки и кода. У команды может быть несколько тактик и версий.</li>
          <li><b>2. Расставьте игроков</b> — слева на тактическом поле задаются базовая позиция, смещения в атаку/защиту, угловые и ввод мяча.</li>
          <li><b>3. Напишите логику на FootballScript</b> — в <b>Преамбуле</b> описываются общие блоки <code>block ... end block</code>, а у каждого игрока есть <b>7 обработчиков</b> игровых ситуаций.</li>
          <li><b>4. Запустите матч</b> — проверьте тактику на газоне, перематывайте эпизоды и изучайте статистику. Пока нет своих команд, можно сразу посмотреть <b>демо-матч</b> шаблонов.</li>
        </ul>
      `,
    },
    pitch: {
      title: 'Справка · Тактическое поле',
      html: `
        <p>Поле отображается в ориентации «от себя» (свои ворота снизу, чужие сверху) с дискретной сеткой <code>26×40</code> (<code>A1..Z40</code>).</p>
        <ul>
          <li><b>Клик по игроку</b> — выбирает его для редактирования кода справа.</li>
          <li><b>Перетаскивание</b> — привязывается к клеткам сетки.</li>
          <li><b>Иконки слева (3 пары)</b> — База и атака / База и защита, Угловой в атаке / в защите, Ввод мяча свой / чужой.</li>
        </ul>
      `,
    },
    preamble: {
      title: 'Справка · Преамбула команды',
      html: `
        <p>Общий код FootballScript для всей команды: именованные блоки <code>block ... end block</code>, которые можно переиспользовать у любого игрока через <code>use имя_блока</code>.</p>
        <ul>
          <li>Изменение блока в преамбуле сразу обновляет поведение всех ссылающихся игроков.</li>
          <li>На верхнем уровне преамбулы запрещены глобальные переменные.</li>
        </ul>
      `,
    },
    handler: {
      title: 'Справка · Обработчики игрока',
      html: `
        <p>У каждого из 11 игроков есть <b>7 обязательных обработчиков</b>, переключаемых столбцом иконок слева:</p>
        <ul>
          <li>Игровые: <code>i_have_ball</code>, <code>ball_is_free</code>, <code>team_has_ball</code>, <code>opponent_has_ball</code>.</li>
          <li>Стандарты: <code>i_have_set_piece</code>, <code>team_has_set_piece</code>, <code>opponent_has_set_piece</code>.</li>
        </ul>
      `,
    },
    errors: {
      title: 'Справка · Ошибки компиляции',
      html: `
        <p>Компиляция запускается автоматически при нажатии <b>«Сохранить»</b> (<code>Ctrl+S</code>).</p>
        <ul>
          <li>Индикатор показывает статус: <code>✓</code> — без ошибок, <code>•</code> — код изменён и не проверен, <code>!</code> — есть ошибки.</li>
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

  let pitchPaneManualWidth = false;

  function resizeTacticalCanvas() {
    const wrap = tacCanvas.parentElement;
    const workspace = document.querySelector('.editor-workspace');
    if (!wrap || !workspace) return;
    const padL = 26;
    const padR = 12;
    const padT = 20;
    const padB = 20;
    const availH = Math.max(320, wrap.clientHeight - 4);

    // Auto-fit pitch pane width tightly to 26x40 pitch unless user dragged splitter manually
    if (!pitchPaneManualWidth && pitchPane) {
      const wsW = workspace.clientWidth;
      const maxPaneW = Math.floor(wsW * 0.42);
      const cellByH = Math.floor((availH - padT - padB) / GRID_ROWS);
      const idealPaneW = clamp(cellByH * GRID_COLS + padL + padR + 32, 290, maxPaneW);
      pitchPane.style.width = `${idealPaneW}px`;
    }

    const availW = Math.max(220, wrap.clientWidth - 4);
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
    pitchPaneManualWidth = true;
    editorSplitter.classList.add('dragging');
    editorSplitter.setPointerCapture(e.pointerId);
  });

  editorSplitter.addEventListener('pointermove', (e) => {
    if (!splitting || !pitchPane) return;
    const workspace = document.querySelector('.editor-workspace');
    const wsRect = workspace.getBoundingClientRect();
    const stripW = 44;
    const newW = clamp(e.clientX - wsRect.left - stripW, 280, wsRect.width * 0.55);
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

    // Outer coordinate gutter blends seamlessly into canvas background (no double frame)
    ctx.fillStyle = '#0a0e13';
    ctx.fillRect(0, 0, w, h);

    // Pitch dark terminal background
    ctx.fillStyle = '#0c1714';
    ctx.fillRect(padL, padT, fieldW, fieldH);

    // Hovered column & row subtle crosshair highlight + exact cell highlight
    if (state.hoverCell) {
      const hx = padL + (state.hoverCell.c - 1) * cell;
      const hy = padT + (GRID_ROWS - state.hoverCell.r) * cell;
      ctx.fillStyle = 'rgba(16, 185, 129, 0.08)';
      ctx.fillRect(hx, padT, cell, fieldH);
      ctx.fillRect(padL, hy, fieldW, cell);

      ctx.fillStyle = 'rgba(16, 185, 129, 0.22)';
      ctx.fillRect(hx, hy, cell, cell);
    }

    // Discrete 26x40 Grid
    ctx.strokeStyle = 'rgba(16, 185, 129, 0.09)';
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
    ctx.strokeStyle = 'rgba(16, 185, 129, 0.42)';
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
    ctx.strokeStyle = 'rgba(16, 185, 129, 0.7)';
    ctx.strokeRect(midX - goalW / 2, padT - 4, goalW, 4);
    ctx.strokeRect(midX - goalW / 2, padT + fieldH, goalW, 4);

    const version = getActiveVersion();
    const players = version.players;
    const errorPlayers = new Set(version.errors.filter((e) => e.player).map((e) => e.player));
    const rBase = Math.max(8, cell * 0.72);
    const rGhost = Math.max(6, cell * 0.54);

    // Order players so selected player always renders on top
    const orderedPlayers = [
      ...players.filter((p) => p.num !== state.selectedPlayerNum),
      ...players.filter((p) => p.num === state.selectedPlayerNum),
    ];

    // Render current pitch mode (either bright Base + pale Shift pair, or single clean Corner formation)
    const mode = PITCH_MODES[state.pitchMode] || PITCH_MODES.base_attack;

    if (mode.kind === 'pair') {
      const isAtk = mode.tone === 'attack';
      const arrowSel = isAtk ? 'rgba(56, 189, 248, 0.9)' : 'rgba(245, 158, 11, 0.88)';
      const arrowDim = isAtk ? 'rgba(56, 189, 248, 0.28)' : 'rgba(245, 158, 11, 0.26)';
      const ghostFillSel = isAtk ? 'rgba(56, 189, 248, 0.34)' : 'rgba(245, 158, 11, 0.30)';
      const ghostFillDim = isAtk ? 'rgba(56, 189, 248, 0.14)' : 'rgba(245, 158, 11, 0.12)';
      const ghostStrokeSel = isAtk ? 'rgba(56, 189, 248, 0.92)' : 'rgba(245, 158, 11, 0.90)';
      const ghostStrokeDim = isAtk ? 'rgba(56, 189, 248, 0.48)' : 'rgba(245, 158, 11, 0.45)';
      const ghostTextSel = isAtk ? '#e0f2fe' : '#fef3c7';
      const ghostTextDim = isAtk ? 'rgba(186, 230, 253, 0.78)' : 'rgba(253, 230, 138, 0.74)';
      const ghostDash = isAtk ? null : [2.5, 2];

      // Layer 1: Displacement arrows & pale shifted markers (all 11 clearly show team shift)
      orderedPlayers.forEach((p) => {
        const isSel = p.num === state.selectedPlayerNum;
        const bp = cellToPx(p[mode.baseKey].c, p[mode.baseKey].r);
        const sp = cellToPx(p[mode.shiftKey].c, p[mode.shiftKey].r);

        drawArrow(ctx, bp.x, bp.y, sp.x, sp.y, isSel ? arrowSel : arrowDim, isSel ? 2.2 : 1.3);
        drawMarker(
          ctx, sp.x, sp.y, rGhost, String(p.num),
          isSel ? ghostFillSel : ghostFillDim,
          isSel ? ghostStrokeSel : ghostStrokeDim,
          isSel ? ghostTextSel : ghostTextDim,
          9,
          ghostDash
        );
      });

      // Layer 2: Bright standard/base player markers (selected player drawn last = on top)
      orderedPlayers.forEach((p) => {
        const isSel = p.num === state.selectedPlayerNum;
        const hasErr = errorPlayers.has(p.num);
        const bp = cellToPx(p[mode.baseKey].c, p[mode.baseKey].r);
        const rad = isSel ? rBase * 1.32 : rBase;
        if (isSel) {
          ctx.beginPath();
          ctx.arc(bp.x, bp.y, rad + 4, 0, Math.PI * 2);
          ctx.fillStyle = 'rgba(16, 185, 129, 0.22)';
          ctx.fill();
        }
        drawMarker(
          ctx, bp.x, bp.y, rad, String(p.num),
          isSel ? '#10b981' : (p.num === 1 ? '#1e3a5f' : '#133128'),
          hasErr ? '#f87171' : (isSel ? '#a7f3d0' : '#34d399'),
          isSel ? '#07140f' : '#e2eaf2',
          isSel ? 12 : 10
        );
        if (hasErr) {
          ctx.beginPath();
          ctx.arc(bp.x + rad * 0.72, bp.y - rad * 0.72, 3.5, 0, Math.PI * 2);
          ctx.fillStyle = '#f87171';
          ctx.fill();
        }
      });
    } else {
      // Single clean set of 11 markers for attacking or defending corners
      const isAtk = mode.tone === 'attack';
      orderedPlayers.forEach((p) => {
        const isSel = p.num === state.selectedPlayerNum;
        const hasErr = errorPlayers.has(p.num);
        const pt = cellToPx(p[mode.key].c, p[mode.key].r);
        const rad = isSel ? rBase * 1.3 : rBase;

        if (isSel) {
          ctx.beginPath();
          ctx.arc(pt.x, pt.y, rad + 4, 0, Math.PI * 2);
          ctx.fillStyle = isAtk ? 'rgba(16, 185, 129, 0.22)' : 'rgba(56, 189, 248, 0.22)';
          ctx.fill();
        }

        drawMarker(
          ctx, pt.x, pt.y, rad, String(p.num),
          isSel ? (isAtk ? '#10b981' : '#0284c7') : (isAtk ? '#133128' : '#0f2744'),
          hasErr ? '#f87171' : (isAtk ? '#34d399' : '#38bdf8'),
          isSel ? (isAtk ? '#07140f' : '#e0f2fe') : '#e2eaf2',
          isSel ? 12 : 10
        );
        if (hasErr) {
          ctx.beginPath();
          ctx.arc(pt.x + rad * 0.72, pt.y - rad * 0.72, 3.5, 0, Math.PI * 2);
          ctx.fillStyle = '#f87171';
          ctx.fill();
        }
      });
    }
  }

  function drawMarker(ctx, x, y, r, label, fill, stroke, textColor, fontSize, dash = null) {
    ctx.save();
    ctx.beginPath();
    ctx.arc(x, y, r, 0, Math.PI * 2);
    ctx.fillStyle = fill;
    ctx.fill();
    ctx.lineWidth = 1.5;
    if (dash) ctx.setLineDash(dash);
    ctx.strokeStyle = stroke;
    ctx.stroke();
    ctx.setLineDash([]);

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
    // Prioritize currently selected player first when markers overlap
    const players = [
      ...version.players.filter((p) => p.num === state.selectedPlayerNum),
      ...version.players.filter((p) => p.num !== state.selectedPlayerNum),
    ];

    const mode = PITCH_MODES[state.pitchMode] || PITCH_MODES.base_attack;

    if (mode.kind === 'pair') {
      // Prioritize bright base markers first
      for (const p of players) {
        const pt = cellToPx(p[mode.baseKey].c, p[mode.baseKey].r);
        if (Math.hypot(mx - pt.x, my - pt.y) <= rHit) return { playerNum: p.num, field: mode.baseKey };
      }
      // Then pale shifted markers
      for (const p of players) {
        const sp = cellToPx(p[mode.shiftKey].c, p[mode.shiftKey].r);
        if (Math.hypot(mx - sp.x, my - sp.y) <= rHit) return { playerNum: p.num, field: mode.shiftKey };
      }
    } else {
      for (const p of players) {
        const pt = cellToPx(p[mode.key].c, p[mode.key].r);
        if (Math.hypot(mx - pt.x, my - pt.y) <= rHit) return { playerNum: p.num, field: mode.key };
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
          markDirty();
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
  // SCREEN 5: MATCH SETUP (Champions League Theme — My Team vs Searchable Opponent)
  // =========================================================================
  const matchSelection = {
    mySide: 'home', // 'home' | 'away'
    myTeamId: 'arsenal',
    myTacticId: null,
    oppTeamId: 'bournemouth',
    oppSearch: '',
  };

  function getAvailableOpponents() {
    return state.teams.length > 0 ? state.teams : BUILTIN_OPPONENTS;
  }

  function getMatchPair() {
    const opponents = getAvailableOpponents();
    const myTeam = state.teams.find((t) => t.id === matchSelection.myTeamId) || state.teams[0];
    const oppTeam = opponents.find((t) => t.id === matchSelection.oppTeamId) || opponents[1] || opponents[0];
    const myTac = myTeam.tactics.find((t) => t.id === matchSelection.myTacticId) || myTeam.tactics[0];
    const oppTac = oppTeam.tactics[0];
    if (matchSelection.mySide === 'home') {
      return { teamA: myTeam, tacA: myTac, teamB: oppTeam, tacB: oppTac };
    }
    return { teamA: oppTeam, tacA: oppTac, teamB: myTeam, tacB: myTac };
  }

  function renderMatchSetup() {
    const hasOwnTeams = state.teams.length > 0;
    const opponents = getAvailableOpponents();

    // Physically swap left/right columns when toggling Home <-> Away
    const isMyHome = matchSelection.mySide === 'home';
    document.getElementById('match-pickers').classList.toggle('swapped', !isMyHome);

    const myEmptyEl = document.getElementById('match-my-empty');
    const myControlsEl = document.getElementById('match-my-controls');
    const demoLinkEl = document.getElementById('btn-setup-demo-match');
    let myValid = false;

    if (!hasOwnTeams) {
      myEmptyEl.style.display = 'flex';
      myControlsEl.style.display = 'none';
      demoLinkEl.style.display = 'inline-flex';
    } else {
      myEmptyEl.style.display = 'none';
      myControlsEl.style.display = 'flex';
      demoLinkEl.style.display = 'none';

      // My Team select
      const myTeamSel = document.getElementById('match-my-team');
      myTeamSel.innerHTML = '';
      state.teams.forEach((t) => {
        const opt = document.createElement('option');
        opt.value = t.id;
        opt.textContent = t.name;
        if (t.id === matchSelection.myTeamId) opt.selected = true;
        myTeamSel.appendChild(opt);
      });
      const myTeam = state.teams.find((t) => t.id === matchSelection.myTeamId) || state.teams[0];
      matchSelection.myTeamId = myTeam.id;
      document.getElementById('match-my-swatch').style.background = myTeam.color;

      // My Tactic select
      const myTacSel = document.getElementById('match-my-tactic');
      myTacSel.innerHTML = '';
      myTeam.tactics.forEach((tac) => {
        const opt = document.createElement('option');
        opt.value = tac.id;
        opt.textContent = tac.name;
        if (tac.id === matchSelection.myTacticId) opt.selected = true;
        myTacSel.appendChild(opt);
      });
      const myTac = myTeam.tactics.find((t) => t.id === matchSelection.myTacticId) || myTeam.tactics[0];
      matchSelection.myTacticId = myTac.id;
      const myPrimary = getPrimaryVersion(myTac);
      myValid = myPrimary.valid;

      const myStatusEl = document.getElementById('match-my-status');
      const myFixBtn = document.getElementById('btn-fix-my-tactic');
      if (myPrimary.valid) {
        myStatusEl.className = 'version-pill ok';
        myStatusEl.textContent = `✓ ${myPrimary.name} · готова`;
        myFixBtn.style.display = 'none';
      } else {
        myStatusEl.className = 'version-pill err';
        myStatusEl.textContent = `! ${myPrimary.name} · ошибки (${myPrimary.errors.length})`;
        myFixBtn.style.display = 'inline-flex';
      }
    }

    // Opponent Searchable List
    const oppSearchInput = document.getElementById('input-opponent-search');
    if (oppSearchInput.value !== matchSelection.oppSearch) {
      oppSearchInput.value = matchSelection.oppSearch;
    }
    const q = matchSelection.oppSearch.trim().toLowerCase();
    const oppListEl = document.getElementById('match-opponent-list');
    oppListEl.innerHTML = '';

    const oppTeam = opponents.find((t) => t.id === matchSelection.oppTeamId) || opponents[1] || opponents[0];
    matchSelection.oppTeamId = oppTeam.id;

    const filteredOpps = opponents.filter((t) => t.name.toLowerCase().includes(q));
    if (filteredOpps.length === 0) {
      oppListEl.innerHTML = `<div class="empty-search-state">Соперники не найдены</div>`;
    } else {
      filteredOpps.forEach((t) => {
        const defaultTac = t.tactics[0];
        const ok = getPrimaryVersion(defaultTac).valid;
        const item = document.createElement('div');
        item.className = 'opponent-item'
          + (t.id === oppTeam.id ? ' selected' : '')
          + (!ok ? ' invalid' : '');
        item.innerHTML = `
          <div class="opponent-item-left">
            <span class="opponent-swatch" style="background: ${t.color};"></span>
            <span class="opponent-name">${t.name}</span>
          </div>
          ${!ok ? `<span class="status-badge err" data-tooltip="У соперника ошибки компиляции в основной тактике">!</span>` : ''}
        `;
        item.addEventListener('click', () => {
          matchSelection.oppTeamId = t.id;
          renderMatchSetup();
        });
        oppListEl.appendChild(item);
      });
    }

    const oppPrimary = getPrimaryVersion(oppTeam.tactics[0]);
    const warn = document.getElementById('match-setup-warning');
    const startBtn = document.getElementById('btn-start-match');
    if (!hasOwnTeams) {
      warn.textContent = '';
      startBtn.disabled = true;
    } else if (!myValid) {
      warn.textContent = 'Нельзя запустить матч: основная версия вашей тактики содержит ошибки.';
      startBtn.disabled = true;
    } else if (!oppPrimary.valid) {
      warn.textContent = 'Нельзя запустить матч: у выбранного соперника ошибки компиляции в основной тактике.';
      startBtn.disabled = true;
    } else {
      warn.textContent = '';
      startBtn.disabled = false;
    }
  }

  document.getElementById('btn-match-create-team').addEventListener('click', () => showScreen('create'));
  document.getElementById('btn-setup-demo-match').addEventListener('click', () => openDemoIntro('match-setup'));

  document.getElementById('match-my-team').addEventListener('change', (e) => {
    matchSelection.myTeamId = e.target.value;
    matchSelection.myTacticId = null;
    renderMatchSetup();
  });

  document.getElementById('match-my-tactic').addEventListener('change', (e) => {
    matchSelection.myTacticId = e.target.value;
    renderMatchSetup();
  });

  document.getElementById('input-opponent-search').addEventListener('input', (e) => {
    matchSelection.oppSearch = e.target.value;
    renderMatchSetup();
  });

  document.getElementById('btn-swap-sides').addEventListener('click', () => {
    matchSelection.mySide = matchSelection.mySide === 'home' ? 'away' : 'home';
    renderMatchSetup();
  });

  document.getElementById('btn-fix-my-tactic').addEventListener('click', () => {
    openTeamInEditor(matchSelection.myTeamId, matchSelection.myTacticId);
  });

  document.getElementById('btn-start-match').addEventListener('click', () => {
    state.isDemoMatch = false;
    state.matchOrigin = 'match-setup';
    showScreen('match');
  });

  // =========================================================================
  // SCREEN 6: MATCH VIEW (Horizontal 2D Pixel Pitch, UCL Broadcast HUD)
  // =========================================================================
  const matchCanvas = document.getElementById('match-canvas');
  const matchCtx = matchCanvas.getContext('2d');
  const MATCH_DURATION = 120; // 2:00 demo match
  let matchState = null;
  let matchViewMode = '3d'; // '2d' | '3d' (3D broadcast default)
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
    let teamA, tacA, teamB, tacB;
    if (state.isDemoMatch) {
      teamA = { id: 'demo-a', name: '4-3-3 Прессинг', short: '433', color: '#ef4444', tactics: [createTacticFromTemplate('4-3-3 Прессинг', TEMPLATES[0])] };
      teamB = { id: 'demo-b', name: '4-4-2 Классика', short: '442', color: '#38bdf8', tactics: [createTacticFromTemplate('4-4-2 Классика', TEMPLATES[1])] };
      tacA = teamA.tactics[0];
      tacB = teamB.tactics[0];
    } else {
      ({ teamA, tacA, teamB, tacB } = getMatchPair());
    }

    document.getElementById('tv-name-a').textContent = teamA.short;
    document.getElementById('tv-name-b').textContent = teamB.short;
    document.getElementById('tv-kit-a').style.background = teamA.color;
    document.getElementById('tv-kit-b').style.background = teamB.color;

    document.getElementById('stats-name-a').textContent = teamA.short;
    document.getElementById('stats-name-b').textContent = teamB.short;
    document.getElementById('stats-kit-a').style.background = teamA.color;
    document.getElementById('stats-kit-b').style.background = teamB.color;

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

    updateMatchHud();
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

  function renderMatchStats(t) {
    if (!matchState) return;
    const progress = clamp(t / MATCH_DURATION, 0, 1);
    const possA = Math.round(52 + 6 * Math.sin(t * 0.08));
    const possB = 100 - possA;
    const shotsA = Math.floor(progress * 9) + matchState.goalTimesA.filter((g) => g <= t).length;
    const shotsB = Math.floor(progress * 6) + matchState.goalTimesB.filter((g) => g <= t).length;
    const onTargetA = Math.min(shotsA, Math.floor(progress * 4) + matchState.goalTimesA.filter((g) => g <= t).length);
    const onTargetB = Math.min(shotsB, Math.floor(progress * 3) + matchState.goalTimesB.filter((g) => g <= t).length);
    const passesA = Math.floor(progress * 112);
    const passesB = Math.floor(progress * 94);
    const tacklesA = Math.floor(progress * 14);
    const tacklesB = Math.floor(progress * 12);
    const cornersA = Math.floor(progress * 4);
    const cornersB = Math.floor(progress * 3);

    const rows = [
      { label: 'Владение', a: possA, b: possB, fmtA: `${possA}%`, fmtB: `${possB}%` },
      { label: 'Удары', a: shotsA, b: shotsB },
      { label: 'В створ', a: onTargetA, b: onTargetB },
      { label: 'Передачи', a: passesA, b: passesB },
      { label: 'Отборы', a: tacklesA, b: tacklesB },
      { label: 'Угловые', a: cornersA, b: cornersB },
    ];

    const list = document.getElementById('match-stats-list');

    list.innerHTML = rows.map((r) => {
      const total = r.a + r.b;
      const pctA = total > 0 ? Math.round((r.a / total) * 100) : 50;
      const pctB = total > 0 ? Math.round((r.b / total) * 100) : 50;
      const leadA = r.a >= r.b ? ' lead' : '';
      const leadB = r.b >= r.a ? ' lead' : '';
      return `
        <div class="stat-row">
          <div class="stat-values">
            <span class="stat-val${leadA}">${r.fmtA || r.a}</span>
            <span class="stat-label">${r.label}</span>
            <span class="stat-val right${leadB}">${r.fmtB || r.b}</span>
          </div>
          <div class="stat-bars">
            <div class="stat-bar-half left"><div class="stat-bar-fill ucl-home" style="width: ${pctA}%;"></div></div>
            <div class="stat-bar-half right"><div class="stat-bar-fill ucl-away" style="width: ${pctB}%;"></div></div>
          </div>
        </div>
      `;
    }).join('');
  }

  function updateMatchHud() {
    if (!matchState) return;
    const t = matchState.playTime;
    const isFinished = matchState.simTime >= MATCH_DURATION && t >= MATCH_DURATION;
    const scoreA = matchState.goalTimesA.filter((g) => g <= t).length;
    const scoreB = matchState.goalTimesB.filter((g) => g <= t).length;

    document.getElementById('tv-score').textContent = `${scoreA} : ${scoreB}`;
    const clockEl = document.getElementById('tv-clock');
    const fulltimeEl = document.getElementById('tv-fulltime-label');
    const pauseBtn = document.getElementById('btn-match-pause');

    if (isFinished) {
      clockEl.textContent = formatClock(t);
      clockEl.classList.remove('paused');
      fulltimeEl.classList.add('visible');
      pauseBtn.textContent = '↺ Повтор';
    } else if (matchState.paused) {
      clockEl.textContent = `⏸ ${formatClock(t)}`;
      clockEl.classList.add('paused');
      fulltimeEl.classList.remove('visible');
      pauseBtn.textContent = '▶ Продолжить';
    } else {
      clockEl.textContent = formatClock(t);
      clockEl.classList.remove('paused');
      fulltimeEl.classList.remove('visible');
      pauseBtn.textContent = '⏸ Пауза';
    }

    const simPct = (matchState.simTime / MATCH_DURATION) * 100;
    const playPct = (matchState.playTime / MATCH_DURATION) * 100;
    document.getElementById('timeline-simulated').style.width = `${simPct}%`;
    document.getElementById('timeline-played').style.width = `${playPct}%`;
    document.getElementById('timeline-sim-marker').style.left = `${simPct}%`;
    document.getElementById('timeline-thumb').style.left = `${playPct}%`;

    document.getElementById('timeline-current').textContent = formatClock(t);
    document.getElementById('timeline-sim-limit').textContent =
      `${formatClock(matchState.simTime)} / ${formatClock(MATCH_DURATION)}`;

    renderMatchStats(t);
  }

  function drawMatchFrame() {
    if (!matchState) return;
    if (matchViewMode === '3d') {
      drawMatchFrame3D();
      return;
    }
    drawMatchFrame2D();
  }

  // Shared helper: compute normalized (u, v) in [0..1] for ball & all 22 players
  function computeMatchEntities(t) {
    const bu = 0.5 + 0.36 * Math.sin(t * 0.55) * Math.cos(t * 0.21);
    const bv = 0.5 + 0.32 * Math.sin(t * 0.78);
    const bvu = 0.36 * (0.55 * Math.cos(t * 0.55) * Math.cos(t * 0.21) - 0.21 * Math.sin(t * 0.55) * Math.sin(t * 0.21));

    const players = [];
    matchState.playersA.forEach((p) => {
      const baseU = (p.base.r - 0.5) / GRID_ROWS;
      const baseV = (p.base.c - 0.5) / GRID_COLS;
      const du = p.num === 1 ? 0 : Math.sin(t * 0.9 + p.num) * (1.1 / GRID_ROWS) + (bu - 0.5) * 0.18;
      const dv = p.num === 1 ? Math.sin(t * 1.1) * (0.7 / GRID_COLS) : Math.cos(t * 0.7 + p.num) * (0.9 / GRID_COLS);
      const vu = p.num === 1 ? 1 : (0.9 * Math.cos(t * 0.9 + p.num) * (1.1 / GRID_ROWS) + bvu * 0.18);
      players.push({
        u: clamp(baseU + du, 0.02, 0.98),
        v: clamp(baseV + dv, 0.04, 0.96),
        shirtColor: p.num === 1 ? '#eab308' : matchState.teamA.color,
        num: p.num,
        phaseOffset: p.num % 2,
        dir: vu >= 0 ? 1 : -1,
      });
    });

    matchState.playersB.forEach((p) => {
      const baseU = 1 - (p.base.r - 0.5) / GRID_ROWS;
      const baseV = 1 - (p.base.c - 0.5) / GRID_COLS;
      const du = p.num === 1 ? 0 : Math.cos(t * 0.85 + p.num) * (1.1 / GRID_ROWS) + (bu - 0.5) * 0.18;
      const dv = p.num === 1 ? Math.cos(t * 1.1) * (0.7 / GRID_COLS) : Math.sin(t * 0.75 + p.num) * (0.9 / GRID_COLS);
      const vu = p.num === 1 ? -1 : (-0.85 * Math.sin(t * 0.85 + p.num) * (1.1 / GRID_ROWS) + bvu * 0.18);
      players.push({
        u: clamp(baseU + du, 0.02, 0.98),
        v: clamp(baseV + dv, 0.04, 0.96),
        shirtColor: p.num === 1 ? '#10b981' : matchState.teamB.color,
        num: p.num,
        phaseOffset: (p.num + 1) % 2,
        dir: vu >= 0 ? 1 : -1,
      });
    });

    return { ball: { u: bu, v: bv }, players };
  }

  // Shared directional pixel-art runner renderer (used by both 2D and pseudo-3D views)
  function drawMatchPixelRunner(ctx, cx, cy, shirtColor, num, phaseOffset, dir, px, strideFrame, monoFont) {
    const ix = Math.round(cx);
    const iy = Math.round(cy);
    const step = (strideFrame + phaseOffset) % 2;
    const d = dir >= 0 ? 1 : -1;
    const pFont = Math.max(8, Math.min(11, Math.round(px * 4.2)));

    function pRect(lx, ly, lw, lh, color) {
      ctx.fillStyle = color;
      const rx = d === 1 ? ix + lx * px : ix - (lx + lw) * px;
      ctx.fillRect(Math.round(rx), Math.round(iy + ly * px), Math.round(lw * px), Math.round(lh * px));
    }

    // Subtle compact ground shadow
    ctx.beginPath();
    ctx.ellipse(ix, Math.round(iy + px * 4.4), px * 2.1, px * 0.65, 0, 0, Math.PI * 2);
    ctx.fillStyle = 'rgba(6, 16, 34, 0.24)';
    ctx.fill();

    // Back leg
    if (step === 0) {
      pRect(-2.2, 2.1, 1.3, 2.0, '#d8a466');
      pRect(-2.4, 3.6, 1.6, 0.8, '#0f172a');
    } else {
      pRect(-0.6, 2.3, 1.3, 1.9, '#d8a466');
      pRect(-0.6, 3.7, 1.6, 0.8, '#0f172a');
    }

    // Torso
    pRect(-1.7, -2.0, 3.6, 3.5, '#061022');
    pRect(-1.3, -1.6, 2.8, 2.8, shirtColor);

    // Shorts
    pRect(-1.5, 1.2, 3.0, 1.4, '#0f172a');

    // Front leg
    if (step === 0) {
      pRect(0.9, 2.2, 1.3, 1.9, '#f1c27d');
      pRect(1.0, 3.6, 1.8, 0.8, '#0f172a');
    } else {
      pRect(-1.6, 2.1, 1.3, 2.0, '#f1c27d');
      pRect(-1.4, 3.6, 1.7, 0.8, '#0f172a');
    }

    // Head
    pRect(-0.8, -4.8, 2.8, 2.8, '#061022');
    pRect(-0.4, -4.4, 2.0, 2.0, '#f1c27d');
    pRect(-0.6, -4.6, 1.8, 0.9, '#1e293b');
    pRect(-0.6, -3.9, 0.7, 1.1, '#1e293b');

    // Compact sleeve + forearm
    pRect(step === 0 ? 0.4 : -0.4, -1.0, 1.2, 1.2, shirtColor);
    pRect(step === 0 ? 1.1 : -0.7, -0.2, 1.0, 1.2, '#f1c27d');

    // Player number at ~2 o'clock (top-right superscript)
    const numX = Math.round(ix + px * 2.8);
    const numY = Math.round(iy - px * 4.8);
    ctx.font = `700 ${pFont}px ${monoFont}`;
    ctx.textAlign = 'left';
    ctx.textBaseline = 'middle';
    ctx.lineWidth = 2.2;
    ctx.lineJoin = 'round';
    ctx.strokeStyle = 'rgba(6, 16, 34, 0.9)';
    ctx.strokeText(String(num), numX, numY);
    ctx.fillStyle = 'rgba(248, 250, 252, 0.94)';
    ctx.fillText(String(num), numX, numY);
  }

  function drawMatchPixelBall(ctx, bx, by, bR, t) {
    const bix = Math.round(bx);
    const biy = Math.round(by);

    ctx.beginPath();
    ctx.ellipse(bix + 1, biy + bR * 0.85, bR * 0.95, bR * 0.45, 0, 0, Math.PI * 2);
    ctx.fillStyle = 'rgba(6, 16, 34, 0.42)';
    ctx.fill();

    ctx.beginPath();
    ctx.arc(bix, biy, bR, 0, Math.PI * 2);
    ctx.fillStyle = '#ffffff';
    ctx.fill();
    ctx.lineWidth = 1.2;
    ctx.strokeStyle = '#061022';
    ctx.stroke();

    const spin = t * 5;
    ctx.fillStyle = '#0f172a';
    ctx.fillRect(Math.round(bix + Math.cos(spin) * bR * 0.35 - 1), Math.round(biy + Math.sin(spin) * bR * 0.35 - 1), 2, 2);
    ctx.fillRect(Math.round(bix - Math.cos(spin) * bR * 0.45 - 1), Math.round(biy - Math.sin(spin) * bR * 0.35 - 1), 2, 2);
  }

  function drawMatchFrame2D() {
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
    ctx.clearRect(0, 0, w, h);

    // Natural evening stadium grass (warm chlorophyll green)
    const stripes = 10;
    const sw = fw / stripes;
    for (let i = 0; i < stripes; i++) {
      ctx.fillStyle = i % 2 === 0 ? '#316e2e' : '#397c35';
      ctx.fillRect(Math.floor(padL + i * sw), padT, Math.ceil(sw), fh);
    }

    // Subtle 40x26 tactical grid overlay (2D tactical analysis mode)
    ctx.strokeStyle = 'rgba(255, 255, 255, 0.08)';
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

    const midX = padL + fw / 2;
    const midY = padT + fh / 2;
    ctx.beginPath();
    ctx.moveTo(midX, padT);
    ctx.lineTo(midX, padT + fh);
    ctx.stroke();

    ctx.beginPath();
    ctx.arc(midX, midY, fh * 0.14, 0, Math.PI * 2);
    ctx.stroke();

    const boxW = fw * 0.16;
    const boxH = fh * 0.56;
    ctx.strokeRect(padL, midY - boxH / 2, boxW, boxH);
    ctx.strokeRect(padL + fw - boxW, midY - boxH / 2, boxW, boxH);

    // 2D Goals
    const goalH = fh * 0.18;
    ctx.fillStyle = 'rgba(255, 255, 255, 0.22)';
    ctx.fillRect(padL - 8, midY - goalH / 2, 8, goalH);
    ctx.fillRect(padL + fw, midY - goalH / 2, 8, goalH);
    ctx.strokeRect(padL - 8, midY - goalH / 2, 8, goalH);
    ctx.strokeRect(padL + fw, midY - goalH / 2, 8, goalH);

    const { ball, players } = computeMatchEntities(t);
    const px = Math.max(1.5, Math.round((cellSize / 8) * 2) / 2);
    const strideFrame = Math.floor(t * 2.4) % 2;

    players.forEach((p) => {
      drawMatchPixelRunner(ctx, padL + p.u * fw, padT + p.v * fh, p.shirtColor, p.num, p.phaseOffset, p.dir, px, strideFrame, monoFont);
    });

    const bR = Math.max(3.5, Math.round(cellSize * 0.25));
    drawMatchPixelBall(ctx, padL + ball.u * fw, padT + ball.v * fh, bR, t);
  }

  function drawMatchFrame3D() {
    const ctx = matchCtx;
    const w = matchCssSize.w;
    const h = matchCssSize.h;
    const t = matchState.playTime;
    const monoFont = getComputedStyle(document.body).getPropertyValue('--font-mono');

    ctx.imageSmoothingEnabled = true;
    ctx.clearRect(0, 0, w, h);

    // True 3D pinhole camera projection in world meters:
    // X in [-L/2, +L/2] (u: 0..1), Y in [-W/2, +W/2] (v: 0..1), Z >= 0 upward
    const PITCH_L = 104.6;
    const PITCH_W = 68.0;
    const camY = 74;
    const camZ = 102;
    const targetY = -2;
    const fovRad = (35.8 * Math.PI) / 180;

    const fwdLen = Math.hypot(targetY - camY, -camZ);
    const fwdY = (targetY - camY) / fwdLen;
    const fwdZ = -camZ / fwdLen;
    // right = (1, 0, 0); up = fwd x right = (0, fwdZ, -fwdY)
    const upY = fwdZ;
    const upZ = -fwdY;
    const focal = (h * 0.5) / Math.tan(fovRad * 0.5);
    const czRef = (0 - camY) * fwdY + (0 - camZ) * fwdZ;

    function projectWorld(X, Y, Z = 0) {
      const dy = Y - camY;
      const dz = Z - camZ;
      const cx = X;
      const cy = dy * upY + dz * upZ;
      const cz = Math.max(1, dy * fwdY + dz * fwdZ);
      const x = w * 0.5 + (cx / cz) * focal;
      const y = h * 0.5 - (cy / cz) * focal;
      const scale = Math.max(0.4, (czRef / cz) * 0.94);
      return { x, y, scale };
    }

    function project(u, v, zMeters = 0) {
      return projectWorld((u - 0.5) * PITCH_L, (v - 0.5) * PITCH_W, zMeters);
    }

    const pTL = project(0, 0, 0);
    const pBL = project(0, 1, 0);
    const pBR = project(1, 1, 0);
    const baseCell = Math.min((pBR.x - pBL.x) / GRID_ROWS, (pBL.y - pTL.y) / GRID_COLS);

    function drawQuad(p1, p2, p3, p4, fill, stroke = null, lineW = 1) {
      ctx.beginPath();
      ctx.moveTo(p1.x, p1.y);
      ctx.lineTo(p2.x, p2.y);
      ctx.lineTo(p3.x, p3.y);
      ctx.lineTo(p4.x, p4.y);
      ctx.closePath();
      if (fill) {
        ctx.fillStyle = fill;
        ctx.fill();
      }
      if (stroke) {
        ctx.strokeStyle = stroke;
        ctx.lineWidth = lineW;
        ctx.stroke();
      }
    }

    // 1. Base arena backdrop
    ctx.fillStyle = '#061022';
    ctx.fillRect(0, 0, w, h);

    // 2. True 3D raked stadium bowl (~34 deg rake) in world meters
    const apronX = 5.5;
    const apronY = 4.5;
    const xLBase = -PITCH_L / 2 - apronX;
    const xRBase = PITCH_L / 2 + apronX;
    const yTBase = -PITCH_W / 2 - apronY;
    const yBBase = PITCH_W / 2 + apronY;
    const yBStand = yBBase + 18; // Extend side stands cleanly past near frame edge

    const standRows = 10;
    const stepH = 2.4; // horizontal tread depth in meters
    const rakeRad = (34 * Math.PI) / 180;
    const stepZ = stepH * Math.tan(rakeRad); // ~34 deg stadium seating elevation
    const wallZ = 1.2; // pitch-side perimeter barrier height in meters

    // Muted multi-color square mosaic palette for stadium crowd
    const crowdColors = [
      'rgba(74, 108, 152, 0.78)',  // muted steel blue
      'rgba(132, 74, 82, 0.76)',   // muted crimson
      'rgba(146, 128, 86, 0.72)',  // muted ochre
      'rgba(94, 112, 134, 0.80)',  // slate grey-blue
      'rgba(158, 168, 180, 0.68)', // muted light grey
      'rgba(68, 122, 114, 0.74)',  // muted teal
      'rgba(114, 96, 136, 0.72)',  // muted plum
      'rgba(52, 74, 108, 0.82)',   // dark navy
    ];

    // Draw from highest/furthest row down to front row (painter's order)
    for (let r = standRows - 1; r >= 0; r--) {
      const isConcourse = r === 4; // Balcony concourse between lower & upper tier
      const fillBack = isConcourse
        ? '#23478a'
        : (r > 4 ? (r % 2 === 0 ? '#11264f' : '#163163') : (r % 2 === 0 ? '#18356b' : '#1f4180'));
      const fillSide = isConcourse
        ? '#1f407d'
        : (r > 4 ? (r % 2 === 0 ? '#0e2145' : '#132b57') : (r % 2 === 0 ? '#152f61' : '#1b3a73'));
      const edgeLine = isConcourse ? 'rgba(125, 211, 252, 0.55)' : 'rgba(147, 197, 253, 0.16)';

      const z0 = wallZ + r * stepZ;
      const z1 = wallZ + (r + 1) * stepZ;

      // Mitered corner coordinates for row r (inner) and r+1 (outer) in world meters
      const xL0 = xLBase - r * stepH;
      const xL1 = xLBase - (r + 1) * stepH;
      const xR0 = xRBase + r * stepH;
      const xR1 = xRBase + (r + 1) * stepH;
      const yT0 = yTBase - r * stepH;
      const yT1 = yTBase - (r + 1) * stepH;

      // Back stand row: horizontal seating tread + vertical step riser
      const bFL = projectWorld(xL0, yT0, z0);
      const bFR = projectWorld(xR0, yT0, z0);
      const bFLTop = projectWorld(xL0, yT0, z1);
      const bFRTop = projectWorld(xR0, yT0, z1);
      const bBR = projectWorld(xR1, yT1, z1);
      const bBL = projectWorld(xL1, yT1, z1);
      drawQuad(bBL, bBR, bFRTop, bFLTop, fillBack, edgeLine, isConcourse ? 1.5 : 0.7);
      drawQuad(bFLTop, bFRTop, bFR, bFL, '#0a1836');

      // Left stand row: horizontal tread + dark step riser
      const lFT = projectWorld(xL0, yT0, z0);
      const lFB = projectWorld(xL0, yBStand, z0);
      const lFTTop = projectWorld(xL0, yT0, z1);
      const lFBTop = projectWorld(xL0, yBStand, z1);
      const lBB = projectWorld(xL1, yBStand, z1);
      const lBT = projectWorld(xL1, yT1, z1);
      drawQuad(lBT, lFTTop, lFBTop, lBB, fillSide, edgeLine, isConcourse ? 1.5 : 0.7);
      drawQuad(lFTTop, lFT, lFB, lFBTop, '#091530');

      // Right stand row: horizontal tread + dark step riser
      const rFT = projectWorld(xR0, yT0, z0);
      const rFB = projectWorld(xR0, yBStand, z0);
      const rFTTop = projectWorld(xR0, yT0, z1);
      const rFBTop = projectWorld(xR0, yBStand, z1);
      const rBB = projectWorld(xR1, yBStand, z1);
      const rBT = projectWorld(xR1, yT1, z1);
      drawQuad(rFTTop, rBT, rBB, rFBTop, fillSide, edgeLine, isConcourse ? 1.5 : 0.7);
      drawQuad(rFT, rFTTop, rFBTop, rFB, '#091530');

      // Spectator crowd: dense mosaic of small muted colored squares (2 staggered sub-rows per tier)
      if (!isConcourse) {
        for (let sub = 0; sub < 2; sub++) {
          const frac = sub === 0 ? 0.25 : 0.72;
          const ySub = yT0 + (yT1 - yT0) * frac;
          const xSubL = xL0 + (xL1 - xL0) * frac;
          const xSubR = xR0 + (xR1 - xR0) * frac;
          const zSub = z1 + (sub === 0 ? 0.15 : 0.35);

          // Back stand crowd
          const backDots = 128;
          for (let k = 1; k < backDots; k++) {
            const hash = (k * 23 + r * 41 + sub * 13) % 19;
            if (hash < 15) {
              const uPos = (k + sub * 0.5) / backDots;
              const xw = xSubL + (xSubR - xSubL) * uPos;
              const pt = projectWorld(xw, ySub, zSub);
              const sz = Math.max(2, Math.round(3.0 * pt.scale));
              ctx.fillStyle = crowdColors[hash % crowdColors.length];
              ctx.fillRect(Math.round(pt.x - sz * 0.5), Math.round(pt.y - sz), sz, sz);
            }
          }

          // Left & Right stand crowd
          const sideDots = 64;
          for (let k = 1; k < sideDots; k++) {
            const hash = (k * 19 + r * 37 + sub * 11) % 17;
            if (hash < 13) {
              const vPos = (k + sub * 0.5) / sideDots;
              const yw = ySub + (yBStand - ySub) * vPos;

              const ptL = projectWorld(xSubL, yw, zSub);
              const szL = Math.max(2, Math.round(3.0 * ptL.scale));
              ctx.fillStyle = crowdColors[hash % crowdColors.length];
              ctx.fillRect(Math.round(ptL.x - szL * 0.5), Math.round(ptL.y - szL), szL, szL);

              const ptR = projectWorld(xSubR, yw, zSub);
              const szR = Math.max(2, Math.round(3.0 * ptR.scale));
              ctx.fillStyle = crowdColors[(hash + 3) % crowdColors.length];
              ctx.fillRect(Math.round(ptR.x - szR * 0.5), Math.round(ptR.y - szR), szR, szR);
            }
          }
        }
      }
    }

    // Straight stair aisles perpendicular to touchlines in true 3D space
    ctx.strokeStyle = 'rgba(6, 14, 32, 0.78)';
    ctx.lineWidth = 3.2;
    const zTop = wallZ + standRows * stepZ;
    const yTopOuter = yTBase - standRows * stepH;
    const xLeftOuter = xLBase - standRows * stepH;
    const xRightOuter = xRBase + standRows * stepH;

    // Back stand aisles (constant X)
    [0.15, 0.32, 0.5, 0.68, 0.85].forEach((fu) => {
      const ax = xLBase + (xRBase - xLBase) * fu;
      const p0 = projectWorld(ax, yTBase, wallZ);
      const p1 = projectWorld(ax, yTopOuter, zTop);
      ctx.beginPath();
      ctx.moveTo(p0.x, p0.y);
      ctx.lineTo(p1.x, p1.y);
      ctx.stroke();
    });

    // Left & right stand aisles (constant Y)
    [0.28, 0.68].forEach((fv) => {
      const ay = yTBase + (yBBase - yTBase) * fv;
      const l0 = projectWorld(xLBase, ay, wallZ);
      const l1 = projectWorld(xLeftOuter, ay, zTop);
      ctx.beginPath();
      ctx.moveTo(l0.x, l0.y);
      ctx.lineTo(l1.x, l1.y);
      ctx.stroke();

      const r0 = projectWorld(xRBase, ay, wallZ);
      const r1 = projectWorld(xRightOuter, ay, zTop);
      ctx.beginPath();
      ctx.moveTo(r0.x, r0.y);
      ctx.lineTo(r1.x, r1.y);
      ctx.stroke();
    });

    // Low perimeter wall around the pitch apron
    const apronTL = projectWorld(xLBase, yTBase, 0);
    const apronTR = projectWorld(xRBase, yTBase, 0);
    const apronBL = projectWorld(xLBase, yBStand, 0);
    const apronBR = projectWorld(xRBase, yBStand, 0);
    const wallTL = projectWorld(xLBase, yTBase, wallZ);
    const wallTR = projectWorld(xRBase, yTBase, wallZ);
    const wallBL = projectWorld(xLBase, yBStand, wallZ);
    const wallBR = projectWorld(xRBase, yBStand, wallZ);

    drawQuad(wallTL, wallTR, apronTR, apronTL, '#0f234a', 'rgba(125,211,252,0.35)', 1.2);
    drawQuad(wallTL, apronTL, apronBL, wallBL, '#0d1e40', 'rgba(125,211,252,0.28)', 1.2);
    drawQuad(wallTR, wallBR, apronBR, apronTR, '#0d1e40', 'rgba(125,211,252,0.28)', 1.2);

    // 3. Dark green grass apron slightly outside touchlines
    drawQuad(apronTL, apronTR, apronBR, apronBL, '#245222');

    // 3. Natural mowed grass stripes in perspective (no grid in 3D mode)
    const stripes = 10;
    for (let i = 0; i < stripes; i++) {
      const u0 = i / stripes;
      const u1 = (i + 1) / stripes;
      drawQuad(
        project(u0, 0),
        project(u1, 0),
        project(u1, 1),
        project(u0, 1),
        i % 2 === 0 ? '#316e2e' : '#397c35'
      );
    }

    // 4. Crisp white regulation pitch lines in perspective
    ctx.strokeStyle = 'rgba(255, 255, 255, 0.88)';
    ctx.lineWidth = 1.8;
    // Outer boundary
    drawQuad(project(0, 0), project(1, 0), project(1, 1), project(0, 1), null, 'rgba(255,255,255,0.9)', 2);

    // Halfway line
    const midTop = project(0.5, 0);
    const midBot = project(0.5, 1);
    ctx.beginPath();
    ctx.moveTo(midTop.x, midTop.y);
    ctx.lineTo(midBot.x, midBot.y);
    ctx.stroke();

    // True perspective center circle
    ctx.beginPath();
    const steps = 40;
    for (let i = 0; i <= steps; i++) {
      const ang = (i / steps) * Math.PI * 2;
      const pt = project(0.5 + 0.088 * Math.cos(ang), 0.5 + 0.135 * Math.sin(ang));
      if (i === 0) ctx.moveTo(pt.x, pt.y);
      else ctx.lineTo(pt.x, pt.y);
    }
    ctx.closePath();
    ctx.stroke();

    // Center spot
    const cSpot = project(0.5, 0.5);
    ctx.fillStyle = '#ffffff';
    ctx.beginPath();
    ctx.arc(cSpot.x, cSpot.y, 2.5, 0, Math.PI * 2);
    ctx.fill();

    // Penalty boxes & 6-yard boxes
    drawQuad(project(0, 0.22), project(0.16, 0.22), project(0.16, 0.78), project(0, 0.78), null, 'rgba(255,255,255,0.88)', 1.6);
    drawQuad(project(0.84, 0.22), project(1, 0.22), project(1, 0.78), project(0.84, 0.78), null, 'rgba(255,255,255,0.88)', 1.6);
    drawQuad(project(0, 0.36), project(0.055, 0.36), project(0.055, 0.64), project(0, 0.64), null, 'rgba(255,255,255,0.82)', 1.4);
    drawQuad(project(0.945, 0.36), project(1, 0.36), project(1, 0.64), project(0.945, 0.64), null, 'rgba(255,255,255,0.82)', 1.4);

    // Helper: draw vertical corner flag
    function drawCornerFlag(u, v, flagDir) {
      const base = project(u, v, 0);
      const top = project(u, v, 2.2);
      ctx.strokeStyle = 'rgba(255, 255, 255, 0.9)';
      ctx.lineWidth = Math.max(1.2, 1.5 * base.scale);
      ctx.beginPath();
      ctx.moveTo(base.x, base.y);
      ctx.lineTo(top.x, top.y);
      ctx.stroke();

      ctx.fillStyle = '#f59e0b';
      ctx.beginPath();
      ctx.moveTo(top.x, top.y);
      ctx.lineTo(top.x + flagDir * 7 * base.scale, top.y + 2.5 * base.scale);
      ctx.lineTo(top.x, top.y + 5 * base.scale);
      ctx.closePath();
      ctx.fill();
    }

    // Helper: draw 3D volumetric goal (side = -1 for left goal, +1 for right goal)
    function drawGoal3D(side) {
      const uLine = side === -1 ? 0 : 1;
      const uBack = side === -1 ? -0.036 : 1.036;
      const vFar = 0.405;
      const vNear = 0.595;
      const goalH = 3.6;

      const gFarBot = project(uLine, vFar, 0);
      const gFarTop = project(uLine, vFar, goalH);
      const gNearBot = project(uLine, vNear, 0);
      const gNearTop = project(uLine, vNear, goalH);

      const bFarBot = project(uBack, vFar, 0);
      const bFarTop = project(uBack, vFar, goalH * 0.86);
      const bNearBot = project(uBack, vNear, 0);
      const bNearTop = project(uBack, vNear, goalH * 0.86);

      // Net fills
      const netFill = 'rgba(255, 255, 255, 0.14)';
      const netStroke = 'rgba(255, 255, 255, 0.28)';
      drawQuad(bFarBot, bFarTop, bNearTop, bNearBot, netFill, netStroke, 1); // back net
      drawQuad(gFarTop, bFarTop, bNearTop, gNearTop, 'rgba(255,255,255,0.10)', netStroke, 1); // roof net
      drawQuad(gFarBot, gFarTop, bFarTop, bFarBot, netFill, netStroke, 1); // far side net
      drawQuad(gNearBot, gNearTop, bNearTop, bNearBot, 'rgba(255,255,255,0.18)', netStroke, 1); // near side net

      // Subtle net mesh lines on back panel
      ctx.strokeStyle = 'rgba(255, 255, 255, 0.18)';
      ctx.lineWidth = 0.8;
      for (let i = 1; i <= 3; i++) {
        const f = i / 4;
        const pA = project(uBack, vFar + (vNear - vFar) * f, 0);
        const pB = project(uBack, vFar + (vNear - vFar) * f, goalH * 0.86);
        ctx.beginPath();
        ctx.moveTo(pA.x, pA.y);
        ctx.lineTo(pB.x, pB.y);
        ctx.stroke();
      }

      // Crisp white posts & crossbar
      ctx.strokeStyle = '#ffffff';
      ctx.lineWidth = 2.4;
      ctx.lineCap = 'round';
      ctx.beginPath();
      ctx.moveTo(gFarBot.x, gFarBot.y);
      ctx.lineTo(gFarTop.x, gFarTop.y);
      ctx.lineTo(gNearTop.x, gNearTop.y);
      ctx.lineTo(gNearBot.x, gNearBot.y);
      ctx.stroke();
    }

    // 5. Far corner flags & 3D goals
    drawCornerFlag(0, 0, 1);
    drawCornerFlag(1, 0, -1);
    drawGoal3D(-1);
    drawGoal3D(1);

    // 6. Z-sorted entities (22 players + ball, scaled proportionally by depth v)
    const { ball, players } = computeMatchEntities(t);
    const basePx = Math.max(1.5, Math.round((baseCell / 7.8) * 2) / 2);
    const baseBallR = Math.max(3.5, baseCell * 0.25);
    const strideFrame = Math.floor(t * 2.4) % 2;

    const renderables = [
      ...players.map((p) => ({ kind: 'player', v: p.v, data: p })),
      { kind: 'ball', v: ball.v, data: ball },
    ].sort((a, b) => a.v - b.v);

    renderables.forEach((item) => {
      if (item.kind === 'player') {
        const p = item.data;
        const pr = project(p.u, p.v, 0);
        const scaledPx = basePx * pr.scale;
        // Anchor feet on ground line (sprite feet sit at iy + 4.4 * scaledPx)
        drawMatchPixelRunner(ctx, pr.x, pr.y - 4.4 * scaledPx, p.shirtColor, p.num, p.phaseOffset, p.dir, scaledPx, strideFrame, monoFont);
      } else {
        const b = item.data;
        const pr = project(b.u, b.v, 0);
        const r = baseBallR * pr.scale;
        drawMatchPixelBall(ctx, pr.x, pr.y - r * 0.7, r, t);
      }
    });

    // 7. Near corner flags on top
    drawCornerFlag(0, 1, 1);
    drawCornerFlag(1, 1, -1);
  }

  function toggleMatchPauseOrReplay() {
    if (!matchState) return;
    if (matchState.simTime >= MATCH_DURATION && matchState.playTime >= MATCH_DURATION) {
      matchState.playTime = 0;
      matchState.paused = false;
    } else {
      matchState.paused = !matchState.paused;
    }
    updateMatchHud();
  }

  document.getElementById('btn-match-pause').addEventListener('click', toggleMatchPauseOrReplay);

  document.querySelectorAll('#match-view-toggle .view-mode-btn').forEach((btn) => {
    btn.addEventListener('click', () => {
      matchViewMode = btn.dataset.view;
      document.querySelectorAll('#match-view-toggle .view-mode-btn').forEach((b) => {
        b.classList.toggle('active', b.dataset.view === matchViewMode);
      });
      if (matchState) drawMatchFrame();
    });
  });

  document.getElementById('btn-match-exit').addEventListener('click', () => {
    if (!state.isDemoMatch && matchState && matchState.simTime > 0 && matchState.simTime < MATCH_DURATION) {
      if (!window.confirm('Прервать текущий матч и вернуться к настройке?')) return;
    }
    stopMatchLoop();
    showScreen(state.matchOrigin || 'home');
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

  // =========================================================================
  // INSTANT CUSTOM TOOLTIP (0ms delay, immune to overflow clipping)
  // =========================================================================
  const tooltipEl = document.getElementById('ui-tooltip');
  let activeTipTarget = null;

  function showTooltip(target) {
    if (!tooltipEl || !target) return;
    const text = target.dataset.tooltip;
    if (!text) return;
    const code = target.dataset.tooltipCode;
    tooltipEl.innerHTML = code
      ? `${text}<span class="tt-code">${code}</span>`
      : text;

    tooltipEl.classList.add('visible');
    const rect = target.getBoundingClientRect();
    const tipRect = tooltipEl.getBoundingClientRect();
    const pad = 8;

    // Prefer right side for vertical icon strips, otherwise below/above
    let left, top;
    if (target.closest('.icon-strip')) {
      left = rect.right + 8;
      top = rect.top + (rect.height - tipRect.height) / 2;
      if (left + tipRect.width > window.innerWidth - pad) {
        left = rect.left - tipRect.width - 8;
      }
    } else {
      left = rect.left + (rect.width - tipRect.width) / 2;
      top = rect.bottom + 8;
      if (top + tipRect.height > window.innerHeight - pad) {
        top = rect.top - tipRect.height - 8;
      }
    }

    left = clamp(left, pad, window.innerWidth - tipRect.width - pad);
    top = clamp(top, pad, window.innerHeight - tipRect.height - pad);
    tooltipEl.style.left = `${Math.round(left)}px`;
    tooltipEl.style.top = `${Math.round(top)}px`;
  }

  function hideTooltip() {
    activeTipTarget = null;
    if (tooltipEl) tooltipEl.classList.remove('visible');
  }

  document.addEventListener('pointerover', (e) => {
    const target = e.target.closest('[data-tooltip]');
    if (!target) return;
    activeTipTarget = target;
    showTooltip(target);
  });

  document.addEventListener('pointerout', (e) => {
    if (!activeTipTarget) return;
    const next = e.relatedTarget ? e.relatedTarget.closest('[data-tooltip]') : null;
    if (next !== activeTipTarget) hideTooltip();
  });

  document.addEventListener('pointerdown', hideTooltip);

  // Initial render of home screen
  renderHomeScreen();
})();

