# Анализ: обработка неконсистентных решений игроков

Документ фиксирует результаты первичного обсуждения проблемы из `openspec/changes/6-stdlib-inconsistent-decisions/proposal.md`:
- полная таксономия логически неконсистентных игровых решений;
- распределение ответственности между компилятором (`ynwa-fs-compiler`), стандартной библиотекой (`ynwa-scripts/preambles/stdlib.lua`) и движком (`ynwa-core`).

Предназначен для дополнительного ревью и обсуждения перед обновлением `proposal.md` и написанием `design.md` / `specs/`.

---

## 1. Текущее состояние и суть проблемы

В спецификации FootballScript (`context/football-script/dsl-spec.md`, раздел 3.2) зафиксировано: логически неконсистентные игровые решения (пас себе, пас сопернику, удар без мяча и т. д.) **не являются ошибками языка** и не должны аварийно прерывать матч.

Сейчас обработка таких ситуаций разрознена по трём слоям:

1. **`stdlib.lua`:**
   - `pass_to(opponent N)` — бросает жёсткий Lua `error(...)`, из-за чего игрок остаётся в `Idle` с `last_error`;
   - `pass_to(teammate <свой номер>)` — вообще не проверяется; из-за заглушки `length < 0.001` в `rotate_kick_direction` (`ynwa-core/src/physics_util.rs`) мяч улетает строго по `+X` со скоростью `17` м/с;
   - `default_set_piece_kick()` при отсутствии партнёров — бросает `error(...)`;
   - `basic_position()` / `attack_position()` / `defence_position()` при отсутствии тактической позиции бросают `error(...)`, тогда как `default_goalkeeper_cover_position()` возвращает `stop("no_defence_position")`.
2. **`DecisionSystem` (`ynwa-core/src/systems/decision/decision_system.rs`):**
   - в `Setup` (`enforce_stage_allowlist`) перехватывает не-позиционные решения (`Kick` / `Shoot`), подменяет на `Stop` и пишет `last_error`;
   - в `Restart` (`assign_restart_decision`) перехватывает не-ударные решения (`Run` / `Stop`) и ошибки, подменяет на `restart_fallback_kick` (пас ближайшему партнёру), но **отбрасывает исходный `reason`** решения;
   - в `Play` пропускает `Kick` / `Shoot` даже без владения мячом.
3. **`ActionSystem` (`ynwa-core/src/systems/action.rs`):**
   - в `Play` при `Kick` / `Shoot` без владения мячом (`possessed_by != Some(player_index)`) **молча игнорирует** решение — игрок продолжает двигаться с прежней скоростью без какой-либо диагностики.

---

## 2. Таксономия неконсистентных решений

В `ynwa-scripts/stdlib.toml` определены **9 действий** и **7 обработчиков реакции** (`HandlerKind`).

### 2.1. Конфликт «действие <-> обработчик / стадия»

Для компактности обработчики с одинаковыми правилами сгруппированы:
- **Play без мяча** — `ball_is_free`, `team_has_ball`, `opponent_has_ball`;
- **Setup** — `team_has_set_piece`, `opponent_has_set_piece`.

| Действие | `i_have_ball` | Play без мяча | Setup | `i_have_set_piece` |
| --- | --- | --- | --- | --- |
| `pass_to(p)` | OK | X (нет мяча) | X (Setup) | OK |
| `kick_to(t)` | OK | X (нет мяча) | X (Setup) | OK |
| `shoot_to_goal` | OK | X (нет мяча) | X (Setup) | OK |
| `default_goalkeeper_with_ball` | OK | X (нет мяча) | X (Setup) | OK |
| `default_set_piece_kick` | ? (мягк.) | X (нет мяча) | X (Setup) | OK |
| `run_to(t)` | OK | OK | OK | X (нужен удар) |
| `stop` | OK | OK | OK | X (нужен удар) |
| `default_goalkeeper_cover_position` | ? (мягк.) | OK | OK | X (нужен удар) |
| `chase_ball` | X (с мячом) | OK | ? (мягк.) | X (нужен удар) |
| Нет `decision:` (fallthrough) | warn / stop | warn / stop | warn / stop | warn / fallback |

Основные случаи:
1. **Ударные действия без владения мячом** (`pass_to`, `kick_to`, `shoot_to_goal`, `default_goalkeeper_with_ball`, `default_set_piece_kick`) в `ball_is_free`, `team_has_ball`, `opponent_has_ball` (`Play`) и в `team_has_set_piece`, `opponent_has_set_piece` (`Setup`).
2. **Не-ударные действия при розыгрыше стандарта** (`run_to`, `stop`, `chase_ball`, `default_goalkeeper_cover_position`) в `i_have_set_piece` (`Restart`).
3. **`chase_ball` при владении мячом** (`i_have_ball`): игрок уже с мячом, но даёт команду бежать к мячу.
4. **Отсутствие гарантированного `decision:` (fallthrough -> `nil`)**: в любом из 7 обработчиков есть путь выполнения, не заканчивающийся `decision:`.
5. **Мягкие / спорные случаи (`?`)** — требуют уточнения на ревью:
   - `default_set_piece_kick` в `i_have_ball`;
   - `default_goalkeeper_cover_position` в `i_have_ball`;
   - `chase_ball` в `Setup` (`team_has_set_piece`, `opponent_has_set_piece`).

### 2.2. Конфликт «действие <-> аргумент»

1. **Пас сопернику**: `pass_to(opponent N)` или `pass_to(p)` по игроку из `opponents[...]`.
2. **Пас самому себе**: `pass_to(teammate <свой номер>)`.
3. **Замечание по `kick_to` в близкую точку**:
   - В рантайме **не нужно** запрещать `kick_to` по порогу расстояния до мяча — удар на малую дистанцию может быть осознанным коротким пасом близкому партнёру или коротким пробросом.
   - При желании можно рассматривать только статический warning на явные литеральные случаи (`kick_to(my_position)`, `kick_to(ball)`, `kick_to(ball_position)`), но это опционально.

### 2.3. Смежные бессмысленные конструкции (не решения)

- Использование флагов стандартов (`is_corner`, `is_throw_in`, `is_goal_kick`, `is_kick_off`) в игровых обработчиках (`Play`), где они всегда `false`.
- Указание собственного номера в `teammates[...]` — уже реализовано в компиляторе как warning `SelfInTeammatesList`.

### 2.4. Что НЕ считается неконсистентным решением (остаётся жёстким `error(...)`)

Ошибки целостности конфигурации / состояния мира (невозможны в валидном матче 11x11 и указывают на баг в загрузчике или тест-фикстуре):
- отсутствующий на поле игрок (`unknown teammate/opponent number`);
- отсутствие обязательных тактических позиций (`basic`, `attack`, `defence`).

Для консистентности стоит выровнять `default_goalkeeper_cover_position`, который сейчас делает `stop("no_defence_position")`, с `defence_position()`, который бросает `error(...)`.

---

## 3. Рассмотренные архитектурные альтернативы

| Вариант | Суть | Плюсы | Минусы |
|---|---|---|---|
| **1. Двухуровневый: lint-warnings в компиляторе + мягкий рантайм-фолбек** *(выбран)* | Компилятор выдаёт неблокирующие warnings; `stdlib.lua` и движок дают предсказуемый фолбек с диагностикой | Быстрая обратная связь до матча; не ломает переиспользование `block`; полностью соответствует `dsl-spec.md` §3.2; страхует динамические кейсы | Часть правил присутствует и в компиляторе, и в `stdlib.lua` (смягчается декларативностью в `stdlib.toml`) |
| **2. Ошибки компиляции (подтипы `teammate`/`opponent`, запрет действий по `HandlerKind`)** | Невалидные комбинации не компилируются | Невозможно сохранить явно сломанную тактику | Усложняет систему типов DSL; противоречит `dsl-spec.md` §3.2; всё равно не избавляет от рантайм-проверок (`pass_to(self)`, динамические переменные) |
| **3. Только рантайм (`stdlib.lua` + движок)** | Компилятор проверяет только синтаксис и типы | Нет дублирования, 100% точность | Пользователь узнаёт об очевидной ошибке только при просмотре матча/реплея |
| **4. Только движок (`DecisionSystem` / `ActionSystem`)** | Все проверки в Rust-движке | — | **Недостаточно:** движок получает плоский `Decision::Kick { target, speed }` и не знает, что это был `pass_to(opponent)` или `pass_to(self)` |

---

## 4. Предварительно согласованная модель

### 4.1. Уровень компилятора (`ynwa-fs-compiler`)

Все проверки неконсистентных решений выдают **`Severity::Warning`** (не блокируют компиляцию и запуск матча).

1. **Безусловные проверки (работают везде — и в обработчиках, и внутри `block` преамбулы):**
   - `pass_to` с явным `opponent N` или переменной цикла `for p in opponents[...]` (независимо от того, откуда вызывается блок, пас сопернику всегда неконсистентен).

2. **Контекстно-зависимые проверки (работают на уровне обработчика, без транзитивного проваливания в `use block`):**
   - действие, несовместимое с `HandlerKind`:
     - ударные действия в `ball_is_free`, `team_has_ball`, `opponent_has_ball`, `team_has_set_piece`, `opponent_has_set_piece`;
     - не-ударные действия в `i_have_set_piece`;
     - `chase_ball` в `i_have_ball`;
   - `pass_to(teammate <номер текущего игрока>)` (номер известен при сборке команды);
   - флаги стандартов (`is_corner`, `is_throw_in`, `is_goal_kick`, `is_kick_off`) в игровых обработчиках (`Play`).

   *Почему не проваливаемся в `use block` для контекстно-зависимых проверок:* общий блок преамбулы может безопасно разделяться между разными обработчиками (например, ветка с ударом защищена условием). Динамические/транзитивные нарушения страхуются рантаймом.

3. **Отсутствие гарантированного `decision:` (fallthrough) — warning во всех 7 обработчиках:**
   - Проверяется итоговое свойство всего обработчика (используя анализ достижимости/выхода `exited`, уже существующий в `sema` для `UnreachableCode`).
   - `use some_block` считается гарантированно завершающимся решением, только если сам `some_block` гарантированно завершается `decision:` на всех ветках.
   - Паттерн `use try_pass_to_striker` + `decision: default_set_piece_kick` ниже **не** даёт ложного ворнинга, а забытый фолбек после `use` или `if` без `else` — даёт warning.

### 4.2. Уровень рантайма (`stdlib.lua` + движок)

1. **Единый фолбек для неблокирующих ситуаций (`Play` и `Setup`) — `stop` с диагностикой:**
   - `stdlib.lua` проверяет доменные инварианты и вместо Lua `error(...)` (или тихого игнорирования в `ActionSystem`) возвращает `stop(...)` с диагностической причиной:
     - `pass_to` с `player.side ~= "teammate"` → `stop(...)`;
     - `pass_to` с `player.number == my_squad_number()` → `stop(...)`;
     - ударные действия (`pass_to`, `kick_to`, `shoot_to_goal`, `default_goalkeeper_with_ball`, `default_set_piece_kick`) без владения мячом и не в `Restart` → `stop(...)`;
     - `chase_ball` при владении мячом (`am_i_ball_owner()`) → `stop(...)`.
   - `DecisionSystem::enforce_stage_allowlist` (`Setup`) и проверка `possessed_by` в `ActionSystem` остаются как защитные инварианты движка.

2. **Особый фолбек для стандартов (`Restart` / `i_have_set_piece`):**
   - В `Restart` решение `stop` неприемлемо (остановит ввод мяча в игру).
   - `DecisionSystem::assign_restart_decision` по-прежнему заменяет любое не-ударное решение (включая `stop(...)`, пришедший от `stdlib.lua` при динамически невалидном `pass_to`, и `stop("no decision")`) на `restart_fallback_kick`.

3. **Компоновка `reason` (пользовательский + диагностический):**
   - Сохраняется существующий формат склейки через `" | "` (`compose_reason` в `stdlib.lua`).
   - В `Play` / `Setup`: `<user_reason> | <diagnostic_reason>` (например, `"counterattack | invalid: pass_to target is opponent"`).
   - В `Restart`: `DecisionSystem::assign_restart_decision` не отбрасывает `reason` от `non_kick`, а компонует его с фактом фолбека (например, `"counterattack | invalid: pass_to target is opponent | restart_fallback_kick"`).

---

## 5. Сводная матрица поведения

| Ситуация | Компилятор | `stdlib.lua` | Движок (`DecisionSystem` / `ActionSystem`) |
| --- | --- | --- | --- |
| `pass_to(opponent ...)` (в обработчике / `block`) | warning | `stop(compose(reason, diag))` | Play/Setup: `Stop`; Restart: fallback + `reason` |
| `pass_to(teammate <self>)` (в обработчике) | warning | `stop(compose(reason, diag))` | Play/Setup: `Stop`; Restart: fallback + `reason` |
| Ударные действия без мяча (Play / Setup) | warning | `stop(compose(reason, diag))` | Play/Setup: `Stop` (инварианты сохранены) |
| `chase_ball` в `i_have_ball` | warning | `stop(compose(reason, diag))` | `Stop` |
| Не-ударное действие в `i_have_set_piece` | warning | пропускает `Run` / `Stop` | Restart: `restart_fallback_kick` + `reason` |
| Отсутствие гарантированного `decision:` | warning (все 7) | `stop("no decision")` | Play/Setup: `Stop`; Restart: fallback + `reason` |
| `is_corner` / `is_throw_in` / ... в Play | warning | `false` (без изменений) | — |
| Неизвестный игрок / нет такт. позиции | — | `error(...)` (fail-fast) | `DecisionError` -> `Idle` + `last_error` |

---

## 6. Открытые вопросы для дальнейшего ревью

1. **Точный формат диагностических сообщений и кодов:**
   - Формат `builtin`-причины в `stdlib.lua` (например, единый префикс `invalid: ...` или `inconsistent: ...`, чтобы её легко было фильтровать в логах/UI/тестах).
   - Конкретные коды `DiagnosticKind` в `ynwa-fs-compiler`.
2. **Мягкие случаи из матрицы (§2.1, §2.2):**
   - Нужны ли ворнинги для `default_set_piece_kick` в `i_have_ball`, `default_goalkeeper_cover_position` в `i_have_ball`, `chase_ball` в `Setup`, `kick_to(my_position | ball)`?
3. **Единый источник правды для совместимости `action <-> HandlerKind`:**
   - Стоит ли декларировать допустимые обработчики прямо в `ynwa-scripts/stdlib.toml` (например, `allowed_handlers = [...]`), чтобы компилятор, документация и будущий редактор опирались на один реестр?
4. **Тестовые фикстуры и существующие команды:**
   - Проверить, какие ворнинги появятся на существующих командах в `teams/` (особенно по fallthrough) и нужно ли менять дефолт `i_have_set_piece.fs` в `FsTeamStorage::new_partial` с `decision: stop` на `decision: default_set_piece_kick`.
5. **Поведение `default_set_piece_kick` при отсутствии партнёров (1v1 / одиночный игрок):**
   - Оставить `error(...)` (как сейчас) или возвращать `stop(...)` (который в `Restart` автоматически подхватит `restart_fallback_kick` → удар в центр поля)?

