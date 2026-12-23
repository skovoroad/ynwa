## ADDED Requirements

### Requirement: Boundary Validation of Team Tactical Positions

Both `TeamService` (`get_team`, `save_team`) and the Team Editor frontend load path SHALL validate tactical positions against the canonical football rules: every player declares all 3 `play_positions` keys (`basic`, `attack`, `defence`) and all 8 `set_piece_positions` keys with valid `26×40` `GridCell` strings (`A1..Z40`), every `own` set-piece key has exactly one `"on_ball"` player, and no `opp` set-piece key has `"on_ball"`.

#### Scenario: Backend `get_team` rejects corrupted or incomplete tactical positions as storage errors
- **WHEN** `TeamService::get_team` loads a team from storage whose `tactical.toml` is missing a required play or set-piece key, contains an invalid/out-of-bounds cell or range, assigns `"on_ball"` on a play or `opp` key, or has zero or multiple `"on_ball"` players on an `own` set-piece key
- **THEN** `get_team` returns `Err(ServiceError::Storage(...))` with a descriptive message without panicking

#### Scenario: Backend `save_team` rejects invalid tactical position payloads as invalid-input errors
- **WHEN** `TeamService::save_team` is invoked with a team payload missing a required play or set-piece key, containing an invalid/out-of-bounds cell or range, assigning `"on_ball"` on a play or `opp` key, or having zero or multiple `"on_ball"` players on an `own` set-piece key
- **THEN** `save_team` rejects the request upfront with `Err(ServiceError::InvalidInput(...))` without writing to storage

#### Scenario: Frontend editor validates loaded tactical positions at load time and surfaces a load error modal on failure
- **WHEN** `EditorScreen` receives a `TeamDetails` payload from `getTeam` that violates any tactical position rule (missing key, invalid cell, `"on_ball"` on `opp`/play key, or `!= 1` `"on_ball"` on an `own` key)
- **THEN** `EditorScreen` rejects the loaded payload at load time without rendering the tactical pitch, displays the localized load error modal (`EditorErrorModal`), and returns to the Home screen when the modal is closed

