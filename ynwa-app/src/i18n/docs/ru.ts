import type { HelpDocument } from './types';

export const ruHelpDocs: readonly HelpDocument[] = [
  {
    id: 'stdlib',
    title: 'Справка::Библиотека',
    groups: [
      {
        title: 'Встроенные функции',
        blocks: [
          { kind: 'heading', text: 'Расстояние и относительное положение' },
          {
            kind: 'entries',
            items: [
              {
                signature: 'distance(from: player | position, to: player | position)',
                description: 'Расстояние на плоскости поля в метрах',
              },
              {
                signature: 'is_ahead(pos: player | position, of: player | position)',
                description: '`pos` строго ближе к чужим воротам, чем `of`',
              },
              {
                signature: 'is_behind(pos: player | position, of: player | position)',
                description: '`pos` строго ближе к своим воротам, чем `of`',
              },
              {
                signature: 'is_left(pos: player | position, of: player | position)',
                description: '`pos` строго левее `of`',
              },
              {
                signature: 'is_right(pos: player | position, of: player | position)',
                description: '`pos` строго правее `of`',
              },
            ],
          },
          { kind: 'heading', text: 'Оценка окружения' },
          {
            kind: 'entries',
            items: [
              {
                signature: 'is_free(player: player)',
                description:
                  'Рядом (строго ближе `5` м) нет игроков противоположной команды',
              },
              {
                signature: 'count_teammates_around(pos: player | position, radius: number)',
                description:
                  'Число партнёров (**включая меня**) строго ближе `radius` м к `pos`',
              },
              {
                signature: 'count_opponents_around(pos: player | position, radius: number)',
                description: 'Число соперников строго ближе `radius` м к `pos`',
              },
              {
                signature: 'is_among_closest_to_ball(count: number)',
                description:
                  'Я среди `count` ближайших к мячу игроков своей команды (`count = 1` — ближайший)',
              },
            ],
          },
          { kind: 'heading', text: 'Смещение позиции' },
          {
            kind: 'paragraph',
            text: 'Возвращают точку, сдвинутую на `dist` метров и ограниченную границами поля:',
          },
          {
            kind: 'entries',
            items: [
              {
                signature: 'position_ahead(pos: player | position, dist: number)',
                description: 'Сдвиг к чужим воротам',
              },
              {
                signature: 'position_behind(pos: player | position, dist: number)',
                description: 'Сдвиг к своим воротам',
              },
              {
                signature: 'position_left(pos: player | position, dist: number)',
                description: 'Сдвиг к левой бровке',
              },
              {
                signature: 'position_right(pos: player | position, dist: number)',
                description: 'Сдвиг к правой бровке',
              },
            ],
          },
        ],
      },
      {
        title: 'Действия (`decision:`)',
        blocks: [
          {
            kind: 'paragraph',
            text: 'Синтаксис: `decision: <действие> [аргумент] [because <строка>]`.',
          },
          { kind: 'heading', text: 'Без аргументов' },
          {
            kind: 'entries',
            items: [
              { signature: 'stop', description: 'Остановиться на месте' },
              {
                signature: 'chase_ball',
                description:
                  'Бежать на перехват мяча с упреждением по его движению',
              },
              {
                signature: 'shoot_to_goal',
                description: 'Пробить по чужим воротам с максимальной силой',
              },
              {
                signature: 'default_set_piece_kick',
                description:
                  'Пас ближайшему партнёру (на `kick off` / `goal kick` — с упреждением вперёд)',
              },
              {
                signature: 'default_goalkeeper_cover_position',
                description:
                  'Держать линию ворот по `Z` позиции `defence`, смещаясь по `X` за мячом в створе',
              },
              {
                signature: 'default_goalkeeper_with_ball',
                description:
                  'Пас ближайшему партнёру не ближе `15` м; если таких нет — `shoot_to_goal`',
              },
            ],
          },
          { kind: 'heading', text: 'С одним аргументом' },
          {
            kind: 'entries',
            items: [
              {
                signature: 'run_to',
                meta: 'Аргумент: `position | area`',
                description:
                  'Бежать в точку, регион сетки или центр именованной зоны',
              },
              {
                signature: 'kick_to',
                meta: 'Аргумент: `position | area`',
                description:
                  'Удар со скоростью паса (`17` м/с) в точку или центр зоны (отступ `1` м от границ поля)',
              },
              {
                signature: 'pass_to',
                meta: 'Аргумент: `player` (партнёр)',
                description:
                  'Пас на ход партнёру (`17` м/с, с учётом его скорости, упреждение до `1.5` с)',
              },
            ],
          },
        ],
      },
      {
        title: 'Глобальные переменные',
        blocks: [
          { kind: 'heading', text: 'Позиции (`position`)' },
          {
            kind: 'entries',
            items: [
              {
                signature: 'my_position',
                description: 'Текущая позиция игрока',
              },
              {
                signature: 'ball_position',
                description: 'Текущая позиция мяча',
              },
              {
                signature: 'ball',
                description: 'Псевдоним `ball_position`',
              },
              {
                signature: 'basic_position',
                description: 'Базовая позиция игрока (`basic` из тактики)',
              },
              {
                signature: 'attack_position',
                description: 'Атакующая позиция игрока (`attack` из тактики)',
              },
              {
                signature: 'defence_position',
                description: 'Оборонительная позиция игрока (`defence` из тактики)',
              },
            ],
          },
          { kind: 'heading', text: 'Зоны поля (`area`)' },
          {
            kind: 'entries',
            items: [
              {
                signature: 'own_penalty_area',
                description: 'Своя штрафная (`E1:V7`)',
              },
              {
                signature: 'opponent_penalty_area',
                description: 'Штрафная соперника (`E34:V40`)',
              },
              {
                signature: 'own_half',
                description: 'Своя половина поля (ряды `1`–`20`)',
              },
              {
                signature: 'opponent_half',
                description: 'Половина соперника (ряды `21`–`40`)',
              },
              {
                signature: 'left_half',
                description: 'Левая половина поля (столбцы `A`–`M`)',
              },
              {
                signature: 'right_half',
                description: 'Правая половина поля (столбцы `N`–`Z`)',
              },
            ],
          },
          { kind: 'heading', text: 'Флаги стандартных положений (`boolean`)' },
          {
            kind: 'paragraph',
            text: '`true` во время расстановки соответствующего стандарта',
          },
          {
            kind: 'entries',
            items: [
              { signature: 'is_corner', description: 'Угловой' },
              { signature: 'is_throw_in', description: 'Аут (вбрасывание)' },
              { signature: 'is_goal_kick', description: 'Удар от ворот' },
              { signature: 'is_kick_off', description: 'Начальный удар' },
            ],
          },
        ],
      },
      {
        title: 'Ключи сортировки в цикле (`order by`)',
        blocks: [
          {
            kind: 'paragraph',
            text: 'Для цикла `for p in <список> order by <ключ> [asc | desc] do ... end for`:',
          },
          {
            kind: 'entries',
            items: [
              {
                signature: 'distance_to_me',
                description: 'Расстояние от `my_position` до `p`',
              },
              {
                signature: 'distance_to_ball',
                description: 'Расстояние от `ball_position` до `p`',
              },
              {
                signature: 'distance_to_opponent_goal',
                description: 'Расстояние от центра чужих ворот до `p`',
              },
              {
                signature: 'distance_to_own_goal',
                description: 'Расстояние от центра своих ворот до `p`',
              },
            ],
          },
          {
            kind: 'paragraph',
            text: 'По умолчанию — `asc` (сначала ближайшие).',
          },
        ],
      },
    ],
  },
  {
    id: 'language',
    title: 'Справка::FootballScript',
    intro:
      'Быстрая справка по синтаксису и правилам языка для написания тактики игроков.',
    groups: [
      {
        title: 'Комментарии и литералы',
        blocks: [
          {
            kind: 'paragraph',
            text: '**Комментарии:** начинаются с `#` до конца строки.',
          },
          { kind: 'heading', text: 'Литералы' },
          {
            kind: 'paragraph',
            text: '**Игрок:** `teammate 9`, `opponent 1` — номера от `1` до `11`.',
          },
          { kind: 'paragraph', text: '**Список игроков:**' },
          {
            kind: 'bullets',
            items: [
              '`teammates[...]` — все партнёры **кроме текущего игрока**.',
              '`teammates[9, 10, 11]` — явный список в указанном порядке.',
              '`teammates[]` — пустой список.',
              'Аналогично: `opponents[...]`, `opponents[1, 2]`, `opponents[]`.',
            ],
          },
          { kind: 'paragraph', text: '**Регион сетки (`A1`–`Z40`):**' },
          {
            kind: 'bullets',
            items: [
              '`region M20` — одна клетка.',
              '`region I27:R40` — прямоугольник от `<from>` до `<to>` включительно (`from <= to`).',
            ],
          },
        ],
      },
      {
        title: 'Переменные',
        blocks: [
          {
            kind: 'code',
            code: 'let press_radius = 12\nset press_radius = press_radius + 3',
          },
          {
            kind: 'bullets',
            items: [
              '`let <имя> = <выражение>` — объявляет переменную и фиксирует её тип.',
              '`set <имя> = <выражение>` — меняет значение (тип должен совпадать).',
            ],
          },
        ],
      },
      {
        title: 'Операторы',
        blocks: [
          {
            kind: 'paragraph',
            text: 'От **низкого** приоритета к **высокому** (скобки `( ... )` меняют порядок):',
          },
          {
            kind: 'entries',
            items: [
              {
                signature: 'or',
                meta: 'Приоритет 1 · `boolean, boolean -> boolean` · короткое замыкание',
                description: 'Логическое ИЛИ',
              },
              {
                signature: 'and',
                meta: 'Приоритет 2 · `boolean, boolean -> boolean` · короткое замыкание',
                description: 'Логическое И',
              },
              {
                signature: 'not',
                meta: 'Приоритет 3 · `boolean -> boolean`',
                description: 'Логическое отрицание',
              },
              {
                signature: '==, !=',
                meta: 'Приоритет 4 · `T, T -> boolean` (любой совпадающий тип `T`)',
                description: 'Сравнение на равенство и неравенство',
              },
              {
                signature: '<, <=, >, >=',
                meta: 'Приоритет 4 · `number, number -> boolean`',
                description: 'Сравнение чисел',
              },
              {
                signature: 'in',
                meta: 'Приоритет 4 · `(player | position), area -> boolean`',
                description: 'Проверка принадлежности зоне или области',
              },
              {
                signature: '+',
                meta: 'Приоритет 5 · `number + number` или `string + string`',
                description: 'Сложение чисел или конкатенация строк',
              },
              {
                signature: '-',
                meta: 'Приоритет 5 · `number - number`',
                description: 'Вычитание',
              },
              {
                signature: '*',
                meta: 'Приоритет 6 · `number * number`',
                description: 'Умножение',
              },
              {
                signature: '- (унарный)',
                meta: 'Приоритет 7 · `number -> number`',
                description: 'Смена знака числа',
              },
            ],
          },
          { kind: 'heading', text: 'Важно' },
          {
            kind: 'bullets',
            items: [
              '**Нет деления `/`:** умножайте на дробь (`dist * 0.5` вместо `dist / 2`).',
              '**Нет цепочек сравнений:** пишите `a < b and b < c`, а не `a < b < c`.',
            ],
          },
        ],
      },
      {
        title: 'Функции и глобалы',
        blocks: [
          {
            kind: 'bullets',
            items: [
              '**Аргументы функций — только именованные** (`param = expr`), порядок не важен:',
            ],
          },
          {
            kind: 'code',
            code: 'let d = distance(from = my_position, to = ball_position)\nlet p = position_ahead(dist = 6, pos = ball)',
          },
          {
            kind: 'bullets',
            items: ['**Глобалы — без скобок:**'],
          },
          {
            kind: 'code',
            code: 'if is_corner and my_position in own_half then ... end if\n# НЕВЕРНО: is_corner()',
          },
        ],
      },
      {
        title: 'Условия `if` и цикл `for`',
        blocks: [
          { kind: 'heading', text: 'Ветвление' },
          {
            kind: 'code',
            code: [
              'if my_position in opponent_penalty_area then',
              '    decision: shoot_to_goal because "in box"',
              'else if distance(from = my_position, to = ball) < 10 then',
              '    decision: chase_ball because "press"',
              'else',
              '    decision: run_to defence_position',
              'end if',
            ].join('\n'),
          },
          { kind: 'heading', text: 'Перебор игроков' },
          {
            kind: 'code',
            code: [
              'for p in teammates[9, 10, 11]',
              'where is_free(player = p) and is_ahead(pos = p, of = my_position)',
              'order by distance_to_opponent_goal asc',
              'do',
              '    decision: pass_to p because "forward pass"',
              'end for',
            ].join('\n'),
          },
          {
            kind: 'bullets',
            items: [
              '`where <boolean>` и `order by <ключ> [asc | desc]` необязательны и могут идти в любом порядке.',
              'Направление по умолчанию — `asc` (по возрастанию). Сортировка стабильная.',
              'Ключи `order by`: `distance_to_me`, `distance_to_ball`, `distance_to_opponent_goal`, `distance_to_own_goal`.',
              'Порядок выполнения: источник → фильтрация `where` → сортировка `order by` → тело `do`.',
            ],
          },
        ],
      },
      {
        title: 'Решения (`decision:`)',
        blocks: [
          {
            kind: 'code',
            code: [
              'decision: chase_ball',
              'decision: shoot_to_goal because "clear shot"',
              'decision: pass_to p because "free forward"',
              'decision: run_to position_ahead(pos = ball, dist = 6)',
            ].join('\n'),
          },
          {
            kind: 'bullets',
            items: [
              '`decision:` **сразу завершает** обработчик и выходит из всех `if`, `for` и `use`.',
              '`because <string>` — необязательная причина для логов матча.',
              'Если обработчик дошёл до конца без `decision:`, игрок выполнит `stop` с причиной `"no decision"`.',
            ],
          },
        ],
      },
      {
        title: '`block` и `use`',
        blocks: [
          {
            kind: 'code',
            code: [
              'let forwards = teammates[9, 10, 11]',
              'let press_dist = 12',
              '',
              'block try_forward_pass',
              '    for p in forwards',
              '    where is_free(player = p) and is_ahead(pos = p, of = my_position)',
              '    order by distance_to_me asc',
              '    do',
              '        decision: pass_to p because "pass forward"',
              '    end for',
              'end block',
            ].join('\n'),
          },
          {
            kind: 'code',
            code: 'use try_forward_pass\ndecision: run_to opponent_penalty_area',
          },
        ],
      },
    ],
  },
];
