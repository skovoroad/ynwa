# Краткое руководство по FootballScript

Быстрая справка по синтаксису и правилам языка для написания тактики игроков.

---

## Комментарии

**Комментарии:** начинаются с `#` до конца строки.

### Литералы

- **Игрок:** `teammate 9`, `opponent 1` — номера от `1` до `11`.
- **Список игроков:**
  - `teammates[...]` — все партнёры **кроме текущего игрока**.
  - `teammates[9, 10, 11]` — явный список в указанном порядке 
  - `teammates[]` — пустой список.
  - Аналогично: `opponents[...]`, `opponents[1, 2]`, `opponents[]`.
- **Регион сетки (`A1`–`Z40`):**
  - `region M20` — одна клетка.
  - `region I27:R40` — прямоугольник от `<from>` до `<to>` включительно (`from <= to`).

---

## Переменные

```fs
let press_radius = 12
set press_radius = press_radius + 3
```

- `let <имя> = <выражение>` — объявляет переменную и фиксирует её тип.
- `set <имя> = <выражение>` — меняет значение (тип должен совпадать).

---

## Операторы

От **низкого** приоритета к **высокому** (скобки `( ... )` меняют порядок):

| Приоритет | Операторы | Типы |
|---|---|---|
| 1 | `or` | `boolean, boolean -> boolean` *(короткое замыкание)* |
| 2 | `and` | `boolean, boolean -> boolean` *(короткое замыкание)* |
| 3 | `not` | `boolean -> boolean` |
| 4 | `==`, `!=` | `T, T -> boolean` *(любой совпадающий тип `T`)* |
| 4 | `<`, `<=`, `>`, `>=` | `number, number -> boolean` |
| 4 | `in` | `(player \| position), area -> boolean` |
| 5 | `+` | `number + number` или `string + string` |
| 5 | `-` | `number - number` |
| 6 | `*` | `number * number` |
| 7 | `-` *(унарный)* | `number -> number` |

**Важно:**
- **Нет деления `/`:** умножайте на дробь (`dist * 0.5` вместо `dist / 2`).
- **Нет цепочек сравнений:** пишите `a < b and b < c`, а не `a < b < c`.

---

## Функции и глобалы

- **Аргументы функций — только именованные** (`param = expr`), порядок не важен:
  ```fs
  let d = distance(from = my_position, to = ball_position)
  let p = position_ahead(dist = 6, pos = ball)
  ```
- **Глобалы — без скобок:**
  ```fs
  if is_corner and my_position in own_half then ... end if
  # НЕВЕРНО: is_corner()
  ```

---

## Условия `if` и цикл `for`

### Ветвление

```fs
if my_position in opponent_penalty_area then
    decision: shoot_to_goal because "in box"
else if distance(from = my_position, to = ball) < 10 then
    decision: chase_ball because "press"
else
    decision: run_to defence_position
end if
```

### Перебор игроков

```fs
for p in teammates[9, 10, 11]
where is_free(player = p) and is_ahead(pos = p, of = my_position)
order by distance_to_opponent_goal asc
do
    decision: pass_to p because "forward pass"
end for
```

- `where <boolean>` и `order by <ключ> [asc | desc]` необязательны и могут идти в любом порядке.
- Направление по умолчанию — `asc` (по возрастанию). Сортировка стабильная.
- Ключи `order by`: `distance_to_me`, `distance_to_ball`, `distance_to_opponent_goal`, `distance_to_own_goal`.
- Порядок выполнения: источник → фильтрация `where` → сортировка `order by` → тело `do`.

---

## Решения (`decision:`)

```fs
decision: chase_ball
decision: shoot_to_goal because "clear shot"
decision: pass_to p because "free forward"
decision: run_to position_ahead(pos = ball, dist = 6)
```

- `decision:` **сразу завершает** обработчик и выходит из всех `if`, `for` и `use`.
- `because <string>` — необязательная причина для логов матча.
- Если обработчик дошёл до конца без `decision:`, игрок выполнит `stop` с причиной `"no decision"`.

---

## `block` и `use`

```fs
let forwards = teammates[9, 10, 11]
let press_dist = 12

block try_forward_pass
    for p in forwards
    where is_free(player = p) and is_ahead(pos = p, of = my_position)
    order by distance_to_me asc
    do
        decision: pass_to p because "pass forward"
    end for
end block
```

```fs
use try_forward_pass
decision: run_to opponent_penalty_area
```

