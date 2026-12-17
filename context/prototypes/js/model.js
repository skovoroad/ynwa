/* Domain model: formatting helpers, formations, entity factories, and mock compiler */
(function (App) {
  'use strict';

  const { HANDLERS, TEMPLATES, DEFAULT_PREAMBLE } = App.Config;

  function clamp(val, min, max) {
    return Math.max(min, Math.min(max, val));
  }

  function colToLetter(col) {
    return String.fromCharCode(64 + col); // 1 -> A, 26 -> Z
  }

  function formatCell(col, row) {
    return `${colToLetter(col)}${row}`;
  }

  function formatClock(sec) {
    const s = Math.max(0, Math.floor(sec));
    const mm = String(Math.floor(s / 60)).padStart(2, '0');
    const ss = String(s % 60).padStart(2, '0');
    return `${mm}:${ss}`;
  }

  function pluralizeTactics(n) {
    const mod10 = n % 10;
    const mod100 = n % 100;
    if (mod10 === 1 && mod100 !== 11) return `${n} тактика`;
    if (mod10 >= 2 && mod10 <= 4 && (mod100 < 10 || mod100 >= 20)) return `${n} тактики`;
    return `${n} тактик`;
  }

  function shortId(prefix) {
    return `${prefix}-${Math.random().toString(36).slice(2, 8)}`;
  }

  function buildDefaultHandlers(num) {
    const isGk = num === 1;
    const isDef = num >= 2 && num <= 5;
    const isFwd = num >= 9;

    const iHaveBall = isGk
      ? 'let targets = teammates[2, 3, 4, 5]\nfor p in targets\norder by distance_to_me asc\ndo\n    decision: pass_to p\nend for'
      : isDef
        ? 'use defender_with_ball'
        : isFwd
          ? 'use forward_with_ball'
          : 'let targets = teammates[9, 10, 11]\nfor p in targets\norder by distance_to_me asc\ndo\n    decision: pass_to p\nend for';

    return {
      i_have_ball: iHaveBall,
      ball_is_free: isGk ? 'decision: run_to_defence_position' : 'use press_or_attack',
      team_has_ball: isGk ? 'decision: run_to_defence_position' : 'decision: run_to_attack_position',
      opponent_has_ball: isGk ? 'decision: run_to_defence_position' : 'use press_or_defend',
      team_has_set_piece: 'decision: run_to_attack_position because "set-piece shape"',
      opponent_has_set_piece: 'decision: run_to_defence_position because "defend set piece"',
      i_have_set_piece: 'decision: run_to ball_position because "take set piece"',
    };
  }

  // Each row: [num, role, baseCol, baseRow, atkCol, atkRow, defCol, defRow]
  const FORMATION_LAYOUTS = {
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

  function makeFormation(preset) {
    const rows = FORMATION_LAYOUTS[preset] || FORMATION_LAYOUTS['4-3-3'];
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

  function createVersionFromPreset(name, preset, isPrimary = true) {
    return {
      id: shortId('ver'),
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
      id: shortId('ver'),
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
      id: shortId('tac'),
      name,
      versions: [createVersionFromPreset('v1', tpl.preset, true)],
    };
  }

  function buildDefaultRoster() {
    const defaults = [
      [1, 'Вратарь', 'ВР', { speed_rate: 40, reaction_rate: 80, tackle_rate: 60, shot_power: 50, shot_accuracy: 30 }],
      [2, 'Правый защ.', 'ПЗ', { speed_rate: 70, reaction_rate: 60, tackle_rate: 70, shot_power: 50, shot_accuracy: 40 }],
      [3, 'Центр. защ.', 'ЦЗ', { speed_rate: 50, reaction_rate: 60, tackle_rate: 80, shot_power: 60, shot_accuracy: 40 }],
      [4, 'Центр. защ.', 'ЦЗ', { speed_rate: 50, reaction_rate: 60, tackle_rate: 80, shot_power: 60, shot_accuracy: 40 }],
      [5, 'Левый защ.', 'ЛЗ', { speed_rate: 70, reaction_rate: 60, tackle_rate: 70, shot_power: 50, shot_accuracy: 40 }],
      [6, 'Опорный', 'ОП', { speed_rate: 60, reaction_rate: 70, tackle_rate: 80, shot_power: 60, shot_accuracy: 50 }],
      [7, 'Центр. п/з', 'ЦП', { speed_rate: 70, reaction_rate: 70, tackle_rate: 60, shot_power: 60, shot_accuracy: 60 }],
      [8, 'Центр. п/з', 'ЦП', { speed_rate: 70, reaction_rate: 70, tackle_rate: 60, shot_power: 60, shot_accuracy: 60 }],
      [9, 'Правый нап.', 'ПН', { speed_rate: 90, reaction_rate: 80, tackle_rate: 40, shot_power: 70, shot_accuracy: 70 }],
      [10, 'Центр. нап.', 'ЦН', { speed_rate: 80, reaction_rate: 80, tackle_rate: 30, shot_power: 90, shot_accuracy: 80 }],
      [11, 'Левый нап.', 'ЛН', { speed_rate: 90, reaction_rate: 70, tackle_rate: 40, shot_power: 70, shot_accuracy: 70 }],
    ];
    return defaults.map(([num, name, role, skills]) => ({
      num,
      name,
      role,
      skills: { ...skills },
    }));
  }

  function ensureTeamRoster(team) {
    if (!team.roster || team.roster.length !== 11) {
      team.roster = buildDefaultRoster();
    }
    return team.roster;
  }

  function buildSampleTeams() {
    return [
      {
        id: 'arsenal',
        name: 'Arsenal',
        short: 'ARS',
        color: '#ef4444',
        roster: buildDefaultRoster(),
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
        roster: buildDefaultRoster(),
        tactics: [createTacticFromTemplate('4-4-2 Классика', TEMPLATES[1])],
      },
      {
        id: 'coventry',
        name: 'Coventry',
        short: 'COV',
        color: '#a78bfa',
        roster: buildDefaultRoster(),
        tactics: [createTacticFromTemplate('3-5-2 Контроль', TEMPLATES[2])],
      },
      {
        id: 'derby',
        name: 'Derby',
        short: 'DER',
        color: '#fbbf24',
        roster: buildDefaultRoster(),
        tactics: [createTacticFromTemplate('4-3-3 Прессинг', TEMPLATES[0])],
      },
    ];
  }

  // Lightweight mock checks matching FootballScript rules (e.g. `/` and empty handlers are forbidden)
  function compileVersion(version) {
    const errors = [];

    if (version.preamble.includes('/')) {
      errors.push({
        scope: 'preamble',
        msg: 'Преамбула: оператор деления "/" не поддерживается в FootballScript (DivisionNotSupported)',
      });
    }
    if (version.preamble.toLowerCase().includes('error')) {
      errors.push({
        scope: 'preamble',
        msg: 'Преамбула: неизвестный идентификатор "error"',
      });
    }

    version.players.forEach((p) => {
      const pNum = String(p.num).padStart(2, '0');
      HANDLERS.forEach((h) => {
        const src = (p.handlers[h.id] || '').trim();
        if (!src) {
          errors.push({
            scope: h.id,
            player: p.num,
            msg: `Игрок #${pNum} [${h.id}]: обязательный обработчик не может быть пустым`,
          });
        } else if (src.includes('/')) {
          errors.push({
            scope: h.id,
            player: p.num,
            msg: `Игрок #${pNum} [${h.id}]: оператор "/" не поддерживается в FootballScript`,
          });
        } else if (src.toLowerCase().includes('error')) {
          errors.push({
            scope: h.id,
            player: p.num,
            msg: `Игрок #${pNum} [${h.id}]: синтаксическая ошибка около "error"`,
          });
        }
      });
    });

    version.errors = errors;
    version.valid = errors.length === 0;
    return version.valid;
  }

  App.Model = {
    clamp,
    colToLetter,
    formatCell,
    formatClock,
    pluralizeTactics,
    makeFormation,
    createVersionFromPreset,
    cloneVersion,
    createTacticFromTemplate,
    buildDefaultRoster,
    ensureTeamRoster,
    buildSampleTeams,
    compileVersion,
  };
})(window.YNWA = window.YNWA || {});

