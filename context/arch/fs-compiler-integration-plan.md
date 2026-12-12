# План миграции на FootballScript и интеграции компилятора в движок

Документ фиксирует согласованный план интеграции компилятора `ynwa-fs-compiler` (`registry`, `lexer`, `parser`, `sema`, `codegen`, CLI `ynwa-fsc`) в контур запуска матчей и перевода команд `teams/` на FootballScript.

Связанные документы:
- `context/arch/app-architecture-decisions.md` — архитектура приложения (Этап 1: Tauri v2 + `ynwa-app-service`, Этап 2: `ynwa-server` + Web).
- `context/arch/tactic-storage-model.md` — целевая модель хранения с множественными тактиками, версионированием и БД (этап после MVP UI).
- `context/football-script/dsl-spec.md` — спецификация FootballScript (включая §2.1: структура `1 преамбула + 11 игроков x 7 обработчиков`).
- `openspec/specs/football-script/spec.md` — спецификация компилятора FootballScript.
- `openspec/specs/scripting-and-protocols/spec.md` — контракт Lua-рантайма и 7 обязательных обработчиков.
- `openspec/specs/architecture/spec.md` — граф зависимостей и изоляция крейтов workspace.

---

## 1. Цели этапа

1. **Интегрировать компилятор FootballScript в контур запуска матчей** без нарушения sport-agnostic границ `ynwa-core` и `ynwa-decisions`.
2. **Перевести 4 существующие команды в `teams/`** (`Arsenal`, `Bournemouth`, `Coventry`, `Derby`) на FootballScript (`preamble.fs` + 7 `<handler>.fs` файлов на игрока), сохранив удобное редактирование тактик в IDE и работу `ynwa-player`, `ynwa-simulator` и `tools/run_tournament.sh`.
3. **Подготовить файловое хранилище (`FsTeamStorage`)** с операциями `list_teams`, `load_team` и `save_team` (включая сохранение некомпилируемых черновиков), чтобы можно было итерационно начать разработку MVP UI поверх `teams/` без ожидания БД.

---

## 2. Файловый формат команд (`teams/<id>/`)

```text
teams/<id>/
  meta.toml                      # display_name (без изменений)
  preamble.fs                    # преамбула команды на FootballScript
  players/
    01/
      static.toml                # статические атрибуты (без изменений)
      tactical.toml              # позиции и номер 1..=11 (без изменений)
      i_have_ball.fs             # 7 поименованных обработчиков
      ball_is_free.fs            # по HandlerKind::ALL
      team_has_ball.fs
      opponent_has_ball.fs
      team_has_set_piece.fs
      opponent_has_set_piece.fs
      i_have_set_piece.fs
    ...
    11/
```

- Требуется ровно `11` игроков с номерами `1..=11`, `preamble.fs` и все `7` файлов обработчиков для каждого игрока.
- Разбиение на 7 `.fs`-файлов удобно в дереве файлов IDE и даёт чистый `git diff` по конкретному обработчику игрока.

---

## 3. Архитектура границ в `ynwa-repository`

```text
  MVP UI / ynwa-app-service                УРОВЕНЬ СИМУЛЯЦИИ (ynwa-core)
  =========================                =============================

  FsTeamStorage (ynwa-repository)          trait TeamRepository (ynwa-core)
    - list_teams() -> Vec<FsTeamEntry>       - load_team(id) -> TeamRecord (Lua)
    - load_team(id) -> FsTeamData                         ^
    - save_team(id, &FsTeamData)                          |
      (без запуска компилятора)              +------------+------------+
                 |                           |                         |
                 |                 +---------+----------+   +----------+--------------+
                 +---------------> | FsCompiledTeamRepo |   | LuaFixtureTeamRepository|
                                   | (FsTeamStorage +   |   | (бывш. FsTeamRepository:|
                                   |  assemble_team)    |   |  сырые Lua-фикстуры     |
                                   +--------------------+   |  ynwa-integration-test) |
                                                            +-------------------------+
```

- **`ynwa-core` и `ynwa-decisions` не меняются:** остаются sport-agnostic и работают с готовым Lua (`TeamRecord`).
- **`ynwa-repository` не зависит от `ynwa-football`:** размеры сетки поля (`ynwa_football::DEFAULT_GRID_DIMENSIONS`) передаются клиентами через `AnalysisConfig` в конструктор `FsCompiledTeamRepository`.
- **`FsTeamStorage`** отвечает только за чтение, перечисление и сохранение исходников FootballScript в `teams/` (валидируя атрибуты `10..=100` и непустые имена, но позволяя сохранять некомпилируемые черновики).
- **`FsCompiledTeamRepository`** — тонкая обёртка над `FsTeamStorage` + `ynwa_fs_compiler::team::assemble_team`, реализующая `TeamRepository` для `ynwa-player`, `ynwa-simulator`, `tools/run_tournament.sh`, тестов `ynwa-football` и запуска матчей из MVP UI.
- **`FsTeamRepository` переименовывается в `LuaFixtureTeamRepository`** и используется исключительно для 108 сырых Lua-фикстур в `ynwa-integration-testing/scenarios/`.

---

## 4. План OpenSpec-ченжей и дальнейших шагов

1. **`1-fs-team-assembly`** (`ynwa-fs-compiler`, `ynwa-script-tests`) — **выполнен**
   - Сборщик целой команды в `ynwa-fs-compiler`: типобезопасный вход `TeamSource { preamble, players }` (`11` игроков × `[String; 7]` по `HandlerKind::index()`), fail-fast при ошибках преамбулы, сохранение внутренних warnings преамбулы в `Ok`, группировка ошибок обработчиков по `(player_number, HandlerKind)` (без смешивания с warnings в `Err`), предупреждения уровня команды на неиспользуемые `block` и `let`-константы преамбулы, кодогенерация в `CompiledTeam { preamble_lua, player_scripts: [String; 11] }`.
2. **`2-fs-teams-and-engine-integration`** (`ynwa-repository`, `ynwa-football`, `ynwa-simulator`, `ynwa-player`, `ynwa-integration-testing`, `teams/`) — **следующий ченж**
   - Переименовать `FsTeamRepository` → `LuaFixtureTeamRepository` (обновить `ynwa-integration-testing`, убрать `teams/`-зависимые тесты из `ynwa-repository/src/player_tests.rs`).
   - Обновить спек `architecture` (`ynwa-repository -> ynwa-core, ynwa-fs-compiler`), экспортировать `DEFAULT_GRID_DIMENSIONS` из `ynwa-football`.
   - Реализовать `FsTeamStorage` (`list_teams`, `load_team`, `save_team`) и `FsCompiledTeamRepository` (обёртка над `FsTeamStorage` + `assemble_team`).
   - Перевести `teams/{arsenal,bournemouth,coventry,derby}/` на FootballScript (`preamble.fs` + 7 `<handler>.fs` файлов на игрока).
   - Переключить `ynwa-football` тесты, `ynwa-simulator` и `ynwa-player` на `FsCompiledTeamRepository` (существующие CLI-флаги и `tools/tournament.py` / `tools/run_tournament.sh` продолжают работать без изменений).
3. **MVP UI поверх `teams/`** *(следующий продуктовый шаг после ченжа 2)*
   - `ynwa-app-service` + `ynwa-tauri` + `ui/`: просмотр списка команд, редактирование состава/расстановки/FootballScript (одна тактика без версионирования, история правок в git) через `FsTeamStorage`, проверка ошибок через `ynwa-fs-compiler`, запуск и просмотр матчей через `FsCompiledTeamRepository`.

*Отдельное предложение для будущего обсуждения:*
- **`migrate-integration-tests-to-fs`** (proposal-only) — перевод 108 сценариев `ynwa-integration-testing` с сырого Lua на FootballScript и возможное удаление `LuaFixtureTeamRepository`.

