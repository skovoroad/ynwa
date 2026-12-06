# Design

## Context

See `proposal.md`. This change follows `4-stdlib-player-type` and adds the 5 typed equality helpers required by FootballScript code generation for `==` and `!=`.

## Goals / Non-Goals

**Goals:**
- Provide `eq_number`, `eq_position`, `eq_player`, `eq_player_list`, and `eq_area` in `ynwa-scripts/preambles/stdlib.lua`.
- Keep all helpers small, pure, and free of runtime type tags.

**Non-Goals:**
- Cross-variant geometric comparison between a grid `region` and a named `zone` (they are intentionally unequal even if metric bounds coincide).
- `eq_boolean` / `eq_string` (FootballScript codegen emits native Lua `==` / `~=`).

## Decisions

### 1. Epsilon constant
Use a single internal `local EPSILON = 1e-6` in `stdlib.lua` for `eq_number`, `eq_position` (`x`, `z` components, ignoring `y` just like `distance`), and zone-to-zone `eq_area`.

### 2. Structural `eq_player_list`
Compare `#a == #b` first, then loop `1..#a` calling `eq_player(a[i], b[i])`. Order and duplicate counts are preserved, matching `context/football-script/dsl-spec.md` section 3.1.

### 3. Variant-isolated `eq_area`
Because grid regions (`{from, to}`) and named zones (`{min_x, max_x, min_z, max_z}`) have disjoint keys:
- `a.from ~= nil and b.from ~= nil`: compare `a.from == b.from and a.to == b.to`.
- `a.min_x ~= nil and b.min_x ~= nil`: compare `min_x`, `max_x`, `min_z`, `max_z` within `EPSILON`.
- Otherwise return `false`.

## Risks / Trade-offs

- None; purely additive change with zero impact on existing teams.

## Test strategy

- **`eq_number`** (`ynwa-script-tests`): equal values, within `EPSILON` (`true`), outside `EPSILON` (`false`), negative values (traces to *Typed equality helpers*).
- **`eq_position`** (`ynwa-script-tests`): identical positions, within `EPSILON` on `x`/`z` (`true`), outside `EPSILON` on `x` or `z` (`false`), differing `y` ignored (traces to *Typed equality helpers*).
- **`eq_player`** (`ynwa-script-tests`): same side & number (`true`), same number different side (`false`), same side different number (`false`) (traces to *Typed equality helpers*).
- **`eq_player_list`** (`ynwa-script-tests`): equal lists, empty lists (`true`), different order (`false`), different length (`false`), duplicate mismatch (`false`) (traces to *Typed equality helpers*).
- **`eq_area`** (`ynwa-script-tests`): equal grid regions (`true`), different grid regions (`false`), equal named zones and within `EPSILON` (`true`), different named zones (`false`), grid region vs named zone even with matching metric bounds (`false`) (traces to *Typed equality helpers*).

