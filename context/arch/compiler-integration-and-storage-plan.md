# План интеграции компилятора FootballScript и перехода на новую модель хранения команд

Документ фиксирует согласованный архитектурный план после завершения компилятора `ynwa-fs-compiler` (`registry`, `lexer`, `parser`, `sema`, `codegen`, CLI `ynwa-fsc`) и служит основой для серии из 4 последовательных OpenSpec-ченжей (`1-fs-team-assembly` → `2-tactic-sqlite-repository` → `3-integrate-fs-into-engine` → `4-migrate-tools-and-drop-legacy-teams`).

Связанные документы:
- `context/arch/app-architecture-decisions.md` — архитектура приложения (Этап 1: Tauri v2 + `ynwa-app-service`, Этап 2: `ynwa-server` + Web).
- `context/ui/app-v1-scenarios-and-screens.md` — пользовательские сценарии и экраны v1.
- `context/football-script/dsl-spec.md` — спецификация FootballScript (включая §2.1: структура `1 преамбула + 11 игроков x 7 обработчиков`).
- `openspec/specs/football-script/spec.md` — спецификация компилятора FootballScript.
- `openspec/specs/scripting-and-protocols/spec.md` — контракт Lua-рантайма и 7 обязательных обработчиков.
- `openspec/specs/architecture/spec.md` — граф зависимостей и изоляция крейтов workspace.

---

## 1. Цели этапа

1. **Интегрировать компилятор FootballScript в контур запуска матчей** без нарушения sport-agnostic границ `ynwa-core` и `ynwa-decisions`.
2. **Ввести новую модель хранения команд, тактик, версий и шаблонов** на SQLite за трейтом `TeamStore` в `ynwa-repository`, готовую к переходу на UI (Tauri v2 → Web) и дальнейшему расширению (пользователи, приватность, PostgreSQL).
3. **Перевести 4 существующие команды** (`Arsenal`, `Bournemouth`, `Coventry`, `Derby`) на FootballScript в новой БД-модели без разрыва работоспособности матчей между ченжами.

---

## 2. Доменная модель хранения

### Сущности и правила

- **Идентификаторы и имена:**
  - все сущности (`Team`, `Tactic`, `TacticVersion`) имеют первичный ключ `id` в формате **UUID** (`TEXT` в SQLite);
  - отображаемые названия (`display_name` команды, `name` тактики) и `version_number` версии хранятся отдельными полями и не обязаны быть уникальными глобально;
  - в CLI (`ynwa-simulator`, `ynwa-player`) поддерживается резолвер команды: (1) точный UUID, (2) префикс UUID (при `> 1` совпадении сразу возвращается ошибка неоднозначности без перехода к `display_name`), (3) точное совпадение `display_name` без учёта регистра (при совпадении `> 1` команды выводится ошибка неоднозначности со списком кандидатов и их UUID), а также вывод списка доступных команд (`--list-teams`: `UUID | display_name`). Дефолтные значения `"team_a"` / `"team_b"` удаляются — флаги `--team-a` и `--team-b` обязательны в матчевых режимах.
- **Команда (`Team`)**:
  - `id` (UUID), `display_name`, `is_template` (bool), `active_tactic_id` (UUID);
  - владеет составом из **11 игроков (`1..11`)** с их статическими атрибутами (`name`, `reaction_rate`, `speed_rate`, `tackle_rate`, `shot_power`, `shot_accuracy` — при сохранении валидируются непустое имя и диапазоны `10..=100`); тактический номер `1..11` на текущем этапе одновременно задаёт и позицию, и идентичность игрока (разделение тактических и персональных номеров отложено до появления замен);
  - имеет `1..N` тактик (`Tactic`).
  - *Задел на будущее:* `owner_user_id`, `visibility (private | public)`, турниры и статистика матчей.
- **Тактика (`Tactic`)**:
  - `id` (UUID), `team_id` (nullable UUID — `NULL` допускается для самостоятельных шаблонных тактик, не привязанных к конкретной команде), `name`, `is_template` (bool), `active_version_id` (UUID);
  - новая тактика команды создаётся **глубоким копированием (copy-on-create)** из шаблонной тактики (`is_template = true`, командной или самостоятельной) или из другой тактики этой команды;
  - имеет `1..M` версий (`TacticVersion`); удаление последней тактики команды или текущей активной тактики (`active_tactic_id`) запрещено.
- **Версия тактики (`TacticVersion`)**:
  - `id` (UUID), `tactic_id` (UUID), `version_number` (`u32`, монотонно растущий в рамках тактики), `is_template` (bool);
  - новая версия создаётся копированием из **последней версии** тактики; удаление последней версии тактики или текущей активной версии (`active_version_id`) запрещено;
  - **старые версии разрешено редактировать** — версии служат рабочими черновиками;
  - **сохранение некомпилируемых черновиков разрешено:** `TeamStore` сохраняет любой текст FootballScript без запуска компилятора; компиляция выполняется по запросу редактора (`check`) и при сборке матча (`CompiledTeamRepo`, где ошибка компиляции блокирует старт матча);
  - содержит преамбулу команды на FootballScript (`preamble_fs`) и 11 слотов `1..11`, каждый со своими тактическими позициями (`play_positions`, `set_piece_positions`) и 7 обязательными обработчиками FootballScript (`HandlerKind`).
- **Шаблонные команды, тактики и версии (`is_template = true`)**:
  - хранятся в тех же таблицах БД с признаком `is_template = true` (без отдельной таблицы шаблонов), в т. ч. допускаются самостоятельные шаблонные тактики с `team_id = NULL`;
  - на текущем этапе в качестве встроенных шаблонных команд выступают 4 существующие команды (`Arsenal`, `Bournemouth`, `Coventry`, `Derby`), переведённые на FootballScript;
  - записи с `is_template = true` являются **read-only для пользователя** (против них можно играть матчи и копировать их/их тактики себе, но нельзя редактировать, удалять или добавлять дочерние сущности к шаблону напрямую);
  - у встроенных шаблонов фиксированные детерминированные UUID, а их исходники вшиты в `ynwa-repository` через `include_str!` — авто-сидер наполняет пустую БД при первом запуске и может безопасно обновлять/заменять шаблоны в будущих версиях, не затрагивая уже скопированные пользовательские команды и тактики.

### Базовые операции `TeamStore`

- получить список доступных команд (с признаком `is_template`), список шаблонных тактик, список тактик команды и версий тактики;
- прочитать команду / тактику / версию для редактирования (исходники FootballScript, расстановка, атрибуты) или для матча (активная версия активной тактики);
- сохранить отредактированную версию тактики (и/или атрибуты команды) для не-шаблонных записей;
- создать новую команду (в т. ч. копией шаблонной команды);
- создать новую тактику команды копированием из шаблонной тактики или из другой тактики команды;
- создать новую версию тактики копированием из последней версии;
- переключить `active_tactic_id` команды и `active_version_id` тактики;
- найти/разрешить команду для CLI по UUID, префиксу UUID или `display_name`;
- распечатать содержимое тактики/версии в читаемом текстовом виде для инспекции кода;
- все методы `TeamStore` принимают `&self`, а сам трейт требует `Send + Sync` (чтобы `CompiledTeamRepo` мог реализовать `TeamRepository::load_team(&self, ...)`, а Tauri v2 / `ynwa-server` — шарить хранилище через `State`/`Arc`); `SqliteTeamStore` оборачивает `rusqlite::Connection` в `Mutex<Connection>`, а JSON-колонки сериализуются через выделенный DTO-слой (`dto.rs`).

---

## 3. Схема хранения в SQLite

Используется гибридная схема **«реляционный скелет + JSON-документы»** поверх **SQLite (`rusqlite` с фичей `bundled`)**:
- стабильные сущности, связи (`FOREIGN KEY`), индексы, транзакции и поля фильтрации хранятся в реляционных таблицах;
- часто меняющееся в ходе разработки содержимое (`players_json` состава и `payload_json` версии тактики) хранится в JSON-колонках, которые при переезде на PostgreSQL (Этап 2, `ynwa-server`) напрямую переносятся в `JSONB`.

```text
+----------------------------------------------------------------------+
| teams                                                                |
|   id TEXT PRIMARY KEY (UUID)                                         |
|   display_name TEXT NOT NULL                                         |
|   is_template INTEGER NOT NULL DEFAULT 0                             |
|   active_tactic_id TEXT NULL                                         |
|   players_json TEXT NOT NULL          -- 11 игроков (1..11, static)  |
|   created_at TEXT NOT NULL                                           |
|   updated_at TEXT NOT NULL                                           |
|   (позже: owner_user_id, visibility)                                 |
+----------------------------------------------------------------------+
         | 1:N (ON DELETE CASCADE)
         v
+----------------------------------------------------------------------+
| tactics                                                              |
|   id TEXT PRIMARY KEY (UUID)                                         |
|   team_id TEXT NULL REFERENCES teams(id)                             |
|   name TEXT NOT NULL                                                 |
|   is_template INTEGER NOT NULL DEFAULT 0                             |
|   active_version_id TEXT NULL                                        |
|   created_at TEXT NOT NULL                                           |
|   updated_at TEXT NOT NULL                                           |
+----------------------------------------------------------------------+
         | 1:N (ON DELETE CASCADE)
         v
+----------------------------------------------------------------------+
| tactic_versions                                                      |
|   id TEXT PRIMARY KEY (UUID)                                         |
|   tactic_id TEXT NOT NULL REFERENCES tactics(id)                     |
|   version_number INTEGER NOT NULL                                    |
|   is_template INTEGER NOT NULL DEFAULT 0                             |
|   payload_json TEXT NOT NULL          -- preamble_fs + 11 слотов     |
|                                       -- (positions + 7 handlers)    |
|   created_at TEXT NOT NULL                                           |
|   updated_at TEXT NOT NULL                                           |
|   UNIQUE(tactic_id, version_number)                                  |
+----------------------------------------------------------------------+
```

- На Этапе 1 (Tauri v2 + `ynwa-simulator` / `ynwa-player`) `ynwa-simulator` и `ynwa-player` принимают флаг `--db <path>` (по умолчанию `~/.ynwa/ynwa.db`) и автоматически инициализируют БД сидером при отсутствии файла; в `ynwa-player` разбор CLI и `--list-teams` выполняются до запуска окна `macroquad`.
- На Этапе 2 (`ynwa-server` + PostgreSQL) за тем же трейтом `TeamStore` добавляется реализация для PostgreSQL без изменений в `ynwa-app-service`, компиляторе и симуляторе.

---

## 4. Архитектура границ и переименование `FsTeamRepository`

Вводятся **два разных трейта** на двух уровнях абстракции:

```text
  УРОВЕНЬ ПРИЛОЖЕНИЯ / UI                      УРОВЕНЬ СИМУЛЯЦИИ (ynwa-core)
  =======================                      =============================

  trait TeamStore (в ynwa-repository)          trait TeamRepository (в ynwa-core)
    - list_teams / get_team / save               - load_team(id) -> TeamRecord (Lua)
    - tactics CRUD / set_active_tactic
    - versions CRUD / set_active_version
    - is_template read-only guard
    - (позже: owner_user_id, visibility)
                 ^                                            ^
                 |                                            |
                 |                           +----------------+----------------+
                 |                           |                                 |
       +---------+---------+       +---------+----------+          +-----------+-------------+
       | SqliteTeamStore   | <---- | CompiledTeamRepo   |          | LuaFixtureTeamRepository|
       | (завтра: Postgres)|       | (TeamStore +       |          | (бывш. FsTeamRepository:|
       +-------------------+       |  fs-team-assembly) |          |  только сырые Lua-      |
                                   +--------------------+          |  фикстуры для тестов)   |
                                                                   +-------------------------+
```

- **`ynwa-core` и `ynwa-decisions` не меняются:** остаются sport-agnostic и работают с готовым Lua (`TeamRecord`).
- **`CompiledTeamRepo`** загружает активную версию активной тактики команды из любого `TeamStore`, компилирует её на лету через `fs-team-assembly` и возвращает `TeamRecord` с готовым Lua.
- **`FsTeamRepository` переименовывается в `LuaFixtureTeamRepository`** (чтобы убрать конфликт с `fs` = FootballScript и явно отразить его назначение). Его реализация остаётся неизменной и используется исключительно для текстовых Lua-фикстур в `ynwa-integration-testing/scenarios/`.

---

## 5. План OpenSpec-ченжей

Работы разбиты на **4 последовательных ченжа** так, чтобы на каждом этапе workspace собирался, все тесты были зелёными, а матчи работали без простоя:

1. **`1-fs-team-assembly`** (`ynwa-fs-compiler`, `ynwa-script-tests`)
   - Добавить сборщик целой команды в `ynwa-fs-compiler`: типобезопасный вход `TeamSource { preamble, players }` (`11` игроков × `[String; 7]` по `HandlerKind::index()`), fail-fast при ошибках преамбулы, сохранение внутренних warnings преамбулы в `Ok`, группировка ошибок обработчиков по `(player_number, HandlerKind)` (без смешивания с warnings в `Err`), предупреждения уровня команды на неиспользуемые `block` и `let`-константы преамбулы, кодогенерация в `CompiledTeam { preamble_lua, player_scripts: [String; 11] }`.
2. **`2-tactic-sqlite-repository`** (`ynwa-repository`)
   - Определить доменные типы новой модели (`Team`, `Tactic`, `TacticVersion`, `TacticPayload`, `TeamSummary`, и др.), отдельный JSON DTO-слой (`dto.rs`) и потокобезопасный трейт `TeamStore: Send + Sync` (`&self`), обновить спек `architecture` (`ynwa-repository -> ynwa-core, ynwa-fs-compiler`).
   - Реализовать `SqliteTeamStore` на `rusqlite` (`bundled`) поверх `Mutex<Connection>` со схемой `teams` / `tactics` (nullable `team_id`) / `tactic_versions` (с `is_template`), UUID-идентификаторами, `is_template` (read-only для пользователя), запретом удаления последней и активной тактики/версии, валидацией атрибутов, транзакциями, резолвером по UUID / префиксу UUID / `display_name` и текстовым дампом версии для инспекции.
   - Перевести 4 встроенные команды (`Arsenal`, `Bournemouth`, `Coventry`, `Derby`) на FootballScript, вшить их в сидер `ynwa-repository` через `include_str!` (с фиксированными UUID и `is_template = true`) и проверить их компиляцию через `1-fs-team-assembly` в тестах.
3. **`3-integrate-fs-into-engine`** (`ynwa-repository`, `ynwa-football`, `ynwa-simulator`, `ynwa-player`, `ynwa-integration-testing`)
   - Переименовать `FsTeamRepository` → `LuaFixtureTeamRepository` (обновить `ynwa-integration-testing` и спеки).
   - Экспортировать `DEFAULT_GRID_DIMENSIONS` из `ynwa-football` и добавить адаптер `CompiledTeamRepo` (реализует `ynwa_core::repository::TeamRepository` поверх `TeamStore` + `fs-team-assembly`).
   - Переключить `ynwa-simulator`, `ynwa-player` (добавить `--db <path>` с авто-сидером и `--list-teams`, убрать дефолты `"team_a"`/`"team_b"`, вынести парсинг CLI и `--list-teams` до запуска окна `macroquad`) и тесты `ynwa-football` на `SqliteTeamStore` + `CompiledTeamRepo`, убрать устаревшее требование про `<teams_path>` из `integration-testing`.
4. **`4-migrate-tools-and-drop-legacy-teams`** (`tools/`, `ynwa-repository`, `teams/`)
   - Перевести `tools/tournament.py`, `tools/run_tournament.sh`, `tools/record_game.sh` и спек `tournament` с `--teams` / `teams/` на `--db` и `ynwa-simulator --list-teams`.
   - Удалить тесты из `ynwa-repository/src/player_tests.rs`, завязанные на конкретные папки `teams/arsenal` и `teams/bournemouth`.
   - Удалить устаревшую директорию `teams/` и очистить её упоминание из `architecture/spec.md`.
