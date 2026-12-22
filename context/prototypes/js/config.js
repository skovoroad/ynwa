/* Static configuration: grid dimensions, handlers, pitch modes, templates, help text */
(function (App) {
  'use strict';

  const GRID_COLS = 26; // A..Z (X axis, left to right)
  const GRID_ROWS = 40; // 1..40 (Z axis, 1 = own goal at bottom, 40 = opp goal at top)
  const MATCH_DURATION = 120; // 2:00 demo match

  const TEAM_PALETTE = ['#10b981', '#f97316', '#ec4899', '#38bdf8', '#eab308'];

  const SKILLS = [
    {
      id: 'speed_rate',
      name: 'Скорость',
      short: 'СКР',
      desc: 'Максимальная скорость бега игрока по полю',
    },
    {
      id: 'reaction_rate',
      name: 'Реакция',
      short: 'РЕА',
      desc: 'Скорость принятия решений и разгона при смене эпизода',
    },
    {
      id: 'tackle_rate',
      name: 'Отбор',
      short: 'ОТБ',
      desc: 'Вероятность успешного отбора мяча в единоборстве',
    },
    {
      id: 'shot_power',
      name: 'Сила удара',
      short: 'СИЛ',
      desc: 'Начальная скорость мяча при ударе по воротам',
    },
    {
      id: 'shot_accuracy',
      name: 'Точность удара',
      short: 'ТОЧ',
      desc: 'Минимальный разброс траектории удара от целевой точки',
    },
  ];

  // 10 discrete tiers (10..100, step 10): 5th cube (50) matches --ide-accent (#10b981)
  const SKILL_LEVEL_COLORS = [
    '#475569', // 10
    '#5c7085', // 20
    '#2e6f6a', // 30
    '#0d9488', // 40
    '#10b981', // 50 (--ide-accent)
    '#34d399', // 60 (--ide-accent-text)
    '#38bdf8', // 70
    '#60a5fa', // 80
    '#f59e0b', // 90
    '#f43f5e', // 100
  ];

  const PLAYER_SKILL_BUDGET = 400;
  const TEAM_SKILL_BUDGET = 3600;

  const HANDLERS = [
    {
      id: 'i_have_ball',
      ruName: 'Мяч у меня',
      shortLabel: 'Мяч у меня',
      group: 'play',
      svg: `<svg class="ui-icon" viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="square">
        <circle cx="9" cy="9" r="3.2"/>
        <path d="M9 2v2.2M9 13.8V16M2 9h2.2M13.8 9H16"/>
      </svg>`,
    },
    {
      id: 'ball_is_free',
      ruName: 'Мяч свободен',
      shortLabel: 'Мяч свободен',
      group: 'play',
      svg: `<svg class="ui-icon" viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="1.5">
        <circle cx="9" cy="9" r="6" stroke-dasharray="2.5 2.5"/>
        <circle cx="9" cy="9" r="2.2" fill="currentColor" stroke="none"/>
      </svg>`,
    },
    {
      id: 'team_has_ball',
      ruName: 'Мяч у команды',
      shortLabel: 'У команды',
      group: 'play',
      svg: `<svg class="ui-icon" viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="square" stroke-linejoin="miter">
        <path d="M9 11.5V3.5M5.2 7L9 3.2L12.8 7"/>
        <circle cx="9" cy="14.2" r="1.8" fill="currentColor" stroke="none"/>
      </svg>`,
    },
    {
      id: 'opponent_has_ball',
      ruName: 'Мяч у соперника',
      shortLabel: 'У соперника',
      group: 'play',
      svg: `<svg class="ui-icon" viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="miter">
        <path d="M9 2.5L14.5 4.5V9.2C14.5 12.5 12.1 14.7 9 16C5.9 14.7 3.5 12.5 3.5 9.2V4.5L9 2.5Z"/>
      </svg>`,
    },
    {
      id: 'i_have_set_piece',
      ruName: 'Я исполняю стандарт',
      shortLabel: 'Исполняю я',
      group: 'setpiece',
      svg: `<svg class="ui-icon" viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="square">
        <path d="M4 15.5V3M4 3l5.5 2-5.5 2"/>
        <path d="M12.5 8.5v5M10 11h5"/>
      </svg>`,
    },
    {
      id: 'team_has_set_piece',
      ruName: 'Стандарт команды',
      shortLabel: 'Наш стандарт',
      group: 'setpiece',
      svg: `<svg class="ui-icon" viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="square">
        <path d="M4 15.5V3M4 3l5.5 2-5.5 2"/>
        <path d="M12.5 15V8.5M10.2 10.8L12.5 8.5l2.3 2.3"/>
      </svg>`,
    },
    {
      id: 'opponent_has_set_piece',
      ruName: 'Стандарт соперника',
      shortLabel: 'Чужой стандарт',
      group: 'setpiece',
      svg: `<svg class="ui-icon" viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="square">
        <path d="M3.5 15.5V3M3.5 3l5 1.8-5 1.8"/>
        <path d="M12.2 8.2L15.5 9.4V12C15.5 13.8 14.1 15 12.2 15.7C10.3 15 8.9 13.8 8.9 12V9.4L12.2 8.2Z"/>
      </svg>`,
    },
  ];

  const PITCH_MODES = {
    base_attack: {
      title: 'База и атака',
      shortLabel: 'Атака',
      group: 'play',
      kind: 'pair',
      baseKey: 'base',
      shiftKey: 'attack',
      tone: 'attack',
      shiftLabel: 'Атака ↑',
    },
    base_defense: {
      title: 'База и защита',
      shortLabel: 'Защита',
      group: 'play',
      kind: 'pair',
      baseKey: 'base',
      shiftKey: 'defense',
      tone: 'defense',
      shiftLabel: 'Защита ↓',
    },
    corner_opp: {
      title: 'Угловой в атаке',
      shortLabel: 'Угл. наш',
      group: 'setpiece',
      kind: 'single',
      key: 'cornerOpp',
      tone: 'attack',
      label: 'У ворот соперника',
    },
    corner_own: {
      title: 'Угловой в защите',
      shortLabel: 'Угл. чужой',
      group: 'setpiece',
      kind: 'single',
      key: 'cornerOwn',
      tone: 'defense',
      label: 'У своих ворот',
    },
    restart_own: {
      title: 'Ввод мяча (свой)',
      shortLabel: 'Ввод свой',
      group: 'setpiece',
      kind: 'pair',
      baseKey: 'base',
      shiftKey: 'restartFwd',
      tone: 'attack',
      shiftLabel: 'Свой ввод ↑',
    },
    restart_opp: {
      title: 'Ввод мяча (чужой)',
      shortLabel: 'Ввод чужой',
      group: 'setpiece',
      kind: 'pair',
      baseKey: 'base',
      shiftKey: 'restartBack',
      tone: 'defense',
      shiftLabel: 'Чужой ввод ↓',
    },
  };

  const TEMPLATES = [
    {
      id: 'tpl-433',
      name: '4-3-3 Прессинг',
      preset: '4-3-3',
    },
    {
      id: 'tpl-442',
      name: '4-4-2 Классика',
      preset: '4-4-2',
    },
    {
      id: 'tpl-352',
      name: '3-5-2 Контроль',
      preset: '3-5-2',
    },
  ];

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

  const HELP_CONTENT = {
    pitch: {
      title: 'Справка · Тактическое поле',
      html: `
        <p>Поле отображается в ориентации «от себя» (свои ворота снизу, чужие сверху) с дискретной сеткой <code>26×40</code> (<code>A1..Z40</code>).</p>
        <ul>
          <li><b>Клик по игроку</b> — выбирает его для редактирования обработчиков справа.</li>
          <li><b>Перетаскивание</b> — привязывается к клеткам сетки.</li>
          <li><b>Кнопки режимов над полем</b> — переключают игровые смещения (атака/защита) и стандарты (угловые, ввод мяча).</li>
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
    skills: {
      title: 'Справка · Скиллы и бюджет команды',
      html: `
        <p>Скиллы относятся ко всей команде (общие для всех тактик). У каждого из 11 игроков 5 умений со значениями от <code>10</code> до <code>100</code> (шаг <code>10</code>).</p>
        <ul>
          <li><b>Двойной бюджет:</b> действуют два ограничения — суммарный бюджет на команду (<code>${TEAM_SKILL_BUDGET}</code>) и лимит на одного игрока (<code>${PLAYER_SKILL_BUDGET}</code>).</li>
          <li><b>Мягкий лимит:</b> можно временно превысить бюджет при перераспределении очков, но сохранить изменения можно только в пределах обоих лимитов.</li>
          <li><b>Цвет квадратов:</b> 5-й уровень (<code>50</code>) соответствует базовому зелёному акценту интерфейса.</li>
        </ul>
      `,
    },
  };

  App.Config = {
    GRID_COLS,
    GRID_ROWS,
    MATCH_DURATION,
    TEAM_PALETTE,
    SKILLS,
    SKILL_LEVEL_COLORS,
    PLAYER_SKILL_BUDGET,
    TEAM_SKILL_BUDGET,
    HANDLERS,
    PITCH_MODES,
    TEMPLATES,
    DEFAULT_PREAMBLE,
    HELP_CONTENT,
  };
})(window.YNWA = window.YNWA || {});

