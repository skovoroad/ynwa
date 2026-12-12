# Целевая модель данных (тактики, версии, шаблоны) и хранение в БД

Документ фиксирует согласованную целевую модель хранения команд, множественных тактик, версий и шаблонов в реляционной БД (`SQLite` → `PostgreSQL`) за трейтом `TeamStore`. Реализация этого этапа запланирована **после запуска MVP UI поверх `teams/`** (см. `context/arch/fs-compiler-integration-plan.md`) и будет оформлена отдельным OpenSpec-ченжем по факту готовности MVP UI.

Связанные документы:
- `context/arch/app-architecture-decisions.md` — архитектура приложения (Этап 1: Tauri v2 + `ynwa-app-service`, Этап 2: `ynwa-server` + Web).
- `context/arch/fs-compiler-integration-plan.md` — текущий этап миграции на FootballScript и MVP UI поверх `teams/`.
- `context/ui/app-v1-scenarios-and-screens.md` — пользовательские сценарии и экраны v1.

---

## 1. Доменная модель (`TeamStore`)

### Сущности и правила

- **Идентификаторы и имена:**
  - все сущности (`Team`, `Tactic`, `TacticVersion`) имеют первичный ключ `id` в формате **UUID** (`TEXT` в SQLite);
  - отображаемые названия (`display_name` команды, `name` тактики) и `version_number` версии хранятся отдельными полями и не обязаны быть уникальными глобально;
  - резолвер команды `resolve_team(query)` ищет в порядке приоритета: (1) точный UUID, (2) префикс UUID (при `> 1` совпадении сразу возвращается `AmbiguousTeam` без перехода к `display_name`), (3) точное совпадение `display_name` без учёта регистра (при совпадении `> 1` команды возвращается `AmbiguousTeam` со списком кандидатов и их UUID).
- **Команда (`Team` и проекция `TeamSummary`)**:
  - `TeamSummary`: `id` (UUID), `display_name`, `is_template` (bool), `active_tactic_id` (UUID) — лёгкая проекция для списков и резолвера без чтения `players_json`;
  - `Team`: метаданные + состав из **11 игроков (`1..11`)** с их статическими атрибутами (`name`, `reaction_rate`, `speed_rate`, `tackle_rate`, `shot_power`, `shot_accuracy` — при сохранении валидируются непустое имя и диапазоны `10..=100`); тактический номер `1..11` на текущем этапе одновременно задаёт и позицию, и идентичность игрока (разделение тактических и персональных номеров отложено до появления замен);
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
  - встроенные шаблонные команды (`Arsenal`, `Bournemouth`, `Coventry`, `Derby`) вшиваются в `ynwa-repository` на этапе сборки (`build.rs`) из `teams/` с фиксированными детерминированными UUID;
  - записи с `is_template = true` являются **read-only для пользователя** (против них можно играть матчи и копировать их/их тактики себе, но нельзя редактировать, удалять или добавлять дочерние сущности к шаблону напрямую);
  - явный идемпотентный метод `seed_builtin_templates()` вставляет/обновляет только шаблонные строки (`is_template = true`), не затрагивая пользовательские записи, а `open_in_memory()` оставляет БД пустой для изолированных юнит-тестов на синтетических фикстурах.

### Базовые операции и контракт `TeamStore`

- получить список доступных команд (`TeamSummary`), список шаблонных тактик, список тактик команды и версий тактики;
- прочитать команду (`Team`) / тактику / версию для редактирования (исходники FootballScript, расстановка, атрибуты) или для матча (активная версия активной тактики);
- сохранить отредактированную версию тактики (и/или атрибуты команды) для не-шаблонных записей;
- создать новую команду (в т. ч. копией шаблонной команды);
- создать новую тактику команды копированием из шаблонной тактики или из другой тактики команды;
- создать новую версию тактики копированием из последней версии;
- переключить `active_tactic_id` команды и `active_version_id` тактики;
- безопасно удалить неактивную тактику/версию (если остаётся хотя бы одна другая);
- найти/разрешить команду по UUID, префиксу UUID или `display_name` (`resolve_team`);
- распечатать содержимое тактики/версии в читаемом текстовом виде для инспекции кода (`format_version_dump`);
- все методы `TeamStore` принимают `&self`, а сам трейт требует `Send + Sync` (чтобы `CompiledTeamRepo` мог реализовать `TeamRepository::load_team(&self, ...)`, а Tauri v2 / `ynwa-server` — шарить хранилище через `State`/`Arc`); `SqliteTeamStore` оборачивает `rusqlite::Connection` в `Mutex<Connection>`, а JSON-колонки сериализуются через выделенный DTO-слой (`dto.rs`).

---

## 2. Схема хранения в SQLite (и переход на PostgreSQL)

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

---

## 3. Адаптер к движку (`CompiledTeamRepo<S: TeamStore>`)

```text
  УРОВЕНЬ ПРИЛОЖЕНИЯ / UI                      УРОВЕНЬ СИМУЛЯЦИИ (ynwa-core)
  =======================                      =============================

  trait TeamStore (Send + Sync, &self)         trait TeamRepository (ynwa-core)
                 ^                                            ^
                 |                                            |
       +---------+---------+                       +----------+---------+
       | SqliteTeamStore   | <-------------------- | CompiledTeamRepo   |
       | (завтра: Postgres)|                       | (TeamStore +       |
       +-------------------+                       |  assemble_team)    |
                                                   +--------------------+
```

- **`CompiledTeamRepo<S: TeamStore>`** загружает активную версию активной тактики команды из любого `TeamStore` (`SqliteTeamStore` / будущий `PostgresTeamStore`), компилирует её через `assemble_team` (с `AnalysisConfig`, переданным снаружи) и возвращает `TeamRecord` для `ynwa-football`.
- На Этапе 1 (Tauri v2) приложение открывает локальный файл БД (`SqliteTeamStore::open(path)`) и при старте вызывает `seed_builtin_templates()`.
- На Этапе 2 (`ynwa-server` + PostgreSQL) за тем же трейтом `TeamStore` добавляется реализация для PostgreSQL без изменений в `ynwa-app-service`, компиляторе и движке.

