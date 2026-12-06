# Proposal

## Why

FootballScript supports `==` and `!=` on all types, including `number`, `position`, `player`, `player_list`, and `area` (with floating-point tolerance `epsilon` for numbers/coordinates, structural comparison for composite values, and variant-isolated comparison for `area` where regions and named zones are never equal to each other). Because the compiler knows the static types of both operands at code-generation time, `stdlib.lua` should expose small typed equality helpers rather than a generic runtime-tagged comparator.

## What Changes

- Add five typed equality helper functions to `ynwa-scripts/preambles/stdlib.lua`:
  - `eq_number(a, b)` — floating-point comparison within a fixed `EPSILON`.
  - `eq_position(a, b)` — coordinate-wise (`x`, `z`) comparison within `EPSILON`.
  - `eq_player(a, b)` — exact comparison of `side` and `number`.
  - `eq_player_list(a, b)` — exact element-wise comparison preserving order, length, and duplicates.
  - `eq_area(a, b)` — exact `from`/`to` comparison for two grid regions, `EPSILON`-tolerant coordinate comparison for two named zones, and `false` whenever a grid region is compared to a named zone.
- Add co-located tests in `ynwa-script-tests` covering exact equality, epsilon boundary behavior, inequality, order/length sensitivity, empty lists, and `region != zone`.

## Capabilities

### New Capabilities

### Modified Capabilities
- `scripting-and-protocols`:
  - Modify `Engine Preamble Layer Boundaries (Layers 1 and 2)` — add `eq_number`, `eq_position`, `eq_player`, `eq_player_list`, and `eq_area` to the `stdlib.lua` public API catalog and add acceptance scenarios for each helper (including epsilon tolerance, order-sensitive `player_list` equality, and `region != zone`).

## Impact

- `ynwa-scripts/preambles/stdlib.lua`
- `ynwa-script-tests/tests/stdlib_functions.rs`
- `openspec/specs/scripting-and-protocols/spec.md`

