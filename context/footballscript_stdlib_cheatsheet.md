# Шпаргалка по стандартной библиотеке FootballScript

## 1. Глобальные переменные

### Позиции (`position`)

| Имя | Значение |
|---|---|
| `my_position` | Текущая позиция игрока |
| `ball_position` | Текущая позиция мяча |
| `ball` | Псевдоним `ball_position` |
| `basic_position` | Базовая позиция игрока (`basic` из тактики) |
| `attack_position` | Атакующая позиция игрока (`attack` из тактики) |
| `defence_position` | Оборонительная позиция игрока (`defence` из тактики) |

### Зоны поля (`area`)

| Имя | Значение |
|---|---|
| `own_penalty_area` | Своя штрафная (`E1:V7`) |
| `opponent_penalty_area` | Штрафная соперника (`E34:V40`) |
| `own_half` | Своя половина поля (ряды `1`–`20`) |
| `opponent_half` | Половина соперника (ряды `21`–`40`) |
| `left_half` | Левая половина поля (столбцы `A`–`M`) |
| `right_half` | Правая половина поля (столбцы `N`–`Z`) |

### Флаги стандартных положений (`boolean`)

`true` во время расстановки соответствующего стандарта 

| Имя | Стандарт |
|---|---|
| `is_corner` | Угловой |
| `is_throw_in` | Аут (вбрасывание) |
| `is_goal_kick` | Удар от ворот |
| `is_kick_off` | Начальный удар |

---

## 2. Встроенные функции

### Расстояние и относительное положение

| Функция | Параметры | Возвращает | Описание |
|---|---|---|---|
| `distance` | `from: player \| position`, `to: player \| position` | `number` | Расстояние на плоскости поля в метрах |
| `is_ahead` | `pos: player \| position`, `of: player \| position` | `boolean` | `pos` строго ближе к чужим воротам, чем `of` |
| `is_behind` | `pos: player \| position`, `of: player \| position` | `boolean` | `pos` строго ближе к своим воротам, чем `of` |
| `is_left` | `pos: player \| position`, `of: player \| position` | `boolean` | `pos` строго левее `of` |
| `is_right` | `pos: player \| position`, `of: player \| position` | `boolean` | `pos` строго правее `of` |

### Оценка окружения

| Функция | Параметры | Возвращает | Описание |
|---|---|---|---|
| `is_free` | `player: player` | `boolean` | Рядом (строго ближе `5` м) нет игроков противоположной команды |
| `count_teammates_around` | `pos: player \| position`, `radius: number` | `number` | Число партнёров (**включая меня**) строго ближе `radius` м к `pos` |
| `count_opponents_around` | `pos: player \| position`, `radius: number` | `number` | Число соперников строго ближе `radius` м к `pos` |
| `is_among_closest_to_ball` | `count: number` | `boolean` | Я среди `count` ближайших к мячу игроков своей команды (`count = 1` — ближайший) |

### Смещение позиции

Возвращают точку, сдвинутую на `dist` метров и ограниченную границами поля:

| Функция | Параметры | Возвращает | Направление сдвига |
|---|---|---|---|
| `position_ahead` | `pos: player \| position`, `dist: number` | `position` | К чужим воротам |
| `position_behind` | `pos: player \| position`, `dist: number` | `position` | К своим воротам |
| `position_left` | `pos: player \| position`, `dist: number` | `position` | К левой бровке |
| `position_right` | `pos: player \| position`, `dist: number` | `position` | К правой бровке |

---

## 3. Действия (`decision:`)

Синтаксис: `decision: <действие> [аргумент] [because <строка>]`.

### Без аргументов

| Действие | Что делает |
|---|---|
| `stop` | Остановиться на месте |
| `chase_ball` | Бежать на перехват мяча с упреждением по его движению |
| `shoot_to_goal` | Пробить по чужим воротам с максимальной силой |
| `default_set_piece_kick` | Пас ближайшему партнёру (на `kick off` / `goal kick` — с упреждением вперёд) |
| `default_goalkeeper_cover_position` | Держать линию ворот по `Z` позиции `defence`, смещаясь по `X` за мячом в створе |
| `default_goalkeeper_with_ball` | Пас ближайшему партнёру не ближе `15` м; если таких нет — `shoot_to_goal` |

### С одним аргументом

| Действие | Тип аргумента | Что делает |
|---|---|---|
| `run_to` | `position \| area` | Бежать в точку, регион сетки или центр именованной зоны |
| `kick_to` | `position \| area` | Удар со скоростью паса (`17` м/с) в точку или центр зоны (отступ `1` м от границ поля) |
| `pass_to` | `player` *(партнёр)* | Пас на ход партнёру (`17` м/с, с учётом его скорости, упреждение до `1.5` с) |

## 4. Ключи сортировки в цикле (`order by`)

Для цикла `for p in <список> order by <ключ> [asc | desc] do ... end for`:

| Ключ | По чему сортирует |
|---|---|
| `distance_to_me` | Расстояние от `my_position` до `p` |
| `distance_to_ball` | Расстояние от `ball_position` до `p` |
| `distance_to_opponent_goal` | Расстояние от центра чужих ворот до `p` |
| `distance_to_own_goal` | Расстояние от центра своих ворот до `p` |

По умолчанию — `asc` (сначала ближайшие).