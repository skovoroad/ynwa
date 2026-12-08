/* Static configuration: grid dimensions, handlers, pitch modes, templates, help text */
(function (App) {
  'use strict';

  const GRID_COLS = 26; // A..Z (X axis, left to right)
  const GRID_ROWS = 40; // 1..40 (Z axis, 1 = own goal at bottom, 40 = opp goal at top)
  const MATCH_DURATION = 120; // 2:00 demo match

  const TEAM_PALETTE = ['#10b981', '#f97316', '#ec4899', '#38bdf8', '#eab308'];

  const HANDLERS = [
    {
      id: 'i_have_ball',
      ruName: 'Мяч у меня',
      group: 'play',
      svg: `<svg class="ui-icon" viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="square">
        <circle cx="9" cy="9" r="3.2"/>
        <path d="M9 2v2.2M9 13.8V16M2 9h2.2M13.8 9H16"/>
      </svg>`,
    },
    {
      id: 'ball_is_free',
      ruName: 'Мяч свободен',
      group: 'play',
      svg: `<svg class="ui-icon" viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="1.5">
        <circle cx="9" cy="9" r="6" stroke-dasharray="2.5 2.5"/>
        <circle cx="9" cy="9" r="2.2" fill="currentColor" stroke="none"/>
      </svg>`,
    },
    {
      id: 'team_has_ball',
      ruName: 'Мяч у команды',
      group: 'play',
      svg: `<svg class="ui-icon" viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="square" stroke-linejoin="miter">
        <path d="M9 11.5V3.5M5.2 7L9 3.2L12.8 7"/>
        <circle cx="9" cy="14.2" r="1.8" fill="currentColor" stroke="none"/>
      </svg>`,
    },
    {
      id: 'opponent_has_ball',
      ruName: 'Мяч у соперника',
      group: 'play',
      svg: `<svg class="ui-icon" viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="miter">
        <path d="M9 2.5L14.5 4.5V9.2C14.5 12.5 12.1 14.7 9 16C5.9 14.7 3.5 12.5 3.5 9.2V4.5L9 2.5Z"/>
      </svg>`,
    },
    {
      id: 'i_have_set_piece',
      ruName: 'Я исполняю стандарт',
      group: 'setpiece',
      svg: `<svg class="ui-icon" viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="square">
        <path d="M4 15.5V3M4 3l5.5 2-5.5 2"/>
        <path d="M12.5 8.5v5M10 11h5"/>
      </svg>`,
    },
    {
      id: 'team_has_set_piece',
      ruName: 'Стандарт команды',
      group: 'setpiece',
      svg: `<svg class="ui-icon" viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="square">
        <path d="M4 15.5V3M4 3l5.5 2-5.5 2"/>
        <path d="M12.5 15V8.5M10.2 10.8L12.5 8.5l2.3 2.3"/>
      </svg>`,
    },
    {
      id: 'opponent_has_set_piece',
      ruName: 'Стандарт соперника',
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
      kind: 'pair',
      baseKey: 'base',
      shiftKey: 'attack',
      tone: 'attack',
      shiftLabel: 'Атака ↑',
    },
    base_defense: {
      title: 'База и защита',
      kind: 'pair',
      baseKey: 'base',
      shiftKey: 'defense',
      tone: 'defense',
      shiftLabel: 'Защита ↓',
    },
    corner_opp: {
      title: 'Угловой в атаке',
      kind: 'single',
      key: 'cornerOpp',
      tone: 'attack',
      label: 'У ворот соперника',
    },
    corner_own: {
      title: 'Угловой в защите',
      kind: 'single',
      key: 'cornerOwn',
      tone: 'defense',
      label: 'У своих ворот',
    },
    restart_own: {
      title: 'Ввод мяча (свой)',
      kind: 'pair',
      baseKey: 'base',
      shiftKey: 'restartFwd',
      tone: 'attack',
      shiftLabel: 'Свой ввод ↑',
    },
    restart_opp: {
      title: 'Ввод мяча (чужой)',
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
      desc: 'Высокий прессинг тремя игроками и широкие фланги',
    },
    {
      id: 'tpl-442',
      name: '4-4-2 Классика',
      preset: '4-4-2',
      desc: 'Компактные линии и быстрые передачи на пару форвардов',
    },
    {
      id: 'tpl-352',
      name: '3-5-2 Контроль',
      preset: '3-5-2',
      desc: 'Плотный центр поля и активные латерали',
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

  App.Config = {
    GRID_COLS,
    GRID_ROWS,
    MATCH_DURATION,
    TEAM_PALETTE,
    HANDLERS,
    PITCH_MODES,
    TEMPLATES,
    DEFAULT_PREAMBLE,
    HELP_CONTENT,
  };
})(window.YNWA = window.YNWA || {});

