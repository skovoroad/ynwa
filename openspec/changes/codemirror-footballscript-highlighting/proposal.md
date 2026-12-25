# Proposal

## Why

The Team Editor currently renders FootballScript handlers and the team preamble inside plain `<textarea>` elements without syntax highlighting, line numbers, bracket matching, or indentation support. Migrating these code inputs to CodeMirror 6 with FootballScript syntax highlighting makes tactics dramatically easier to read and edit while keeping the frontend repository completely autonomous from engine/compiler files at build and runtime.

## What Changes

- Expose `pub const KEYWORDS: &[&str]` in `ynwa-fs-compiler::lexer` and add a `catalog` subcommand to `ynwa-fsc` that emits a sorted JSON language catalog (`keywords`, `globals`, `functions`, `actions`, `order_by_keys`) from compiler metadata (`KEYWORDS` + `StdlibRegistry::builtin()`).
- Add a monorepo generator script `tools/generate_fs_catalog.sh` that invokes `ynwa-fsc catalog` to regenerate the autonomous static file `ynwa-app/src/editor/footballScriptCatalog.json`, and add a brief rule in `openspec/config.yaml` reminding developers/agents to re-run it whenever FootballScript keywords or `ynwa-scripts/stdlib.toml` change.
- Integrate CodeMirror 6 (`@codemirror/state`, `@codemirror/view`, `@codemirror/commands`, `@codemirror/language`, `@lezer/highlight`) into `ynwa-app` with a custom FootballScript `StreamLanguage` tokenizer and a calm green dark-IDE theme aligned with `src/styles/tokens.css`, collapsing syntax highlighting to four semantic colors: keywords, standard-library symbols, literals, and comments.
- Create a reusable Svelte 5 `FootballScriptEditor.svelte` wrapper providing line numbers, standard bracket matching (`()` / `[]`), subtle active-line highlighting, and 4-space `Tab` indentation—explicitly excluding auto-closing brackets (`closeBrackets`), block-keyword pair matching (`if`/`end if`), autocomplete, and inline lint diagnostics.
- Replace all handler and preamble `<textarea>` elements in `CodeEditorPane.svelte` with `FootballScriptEditor.svelte`, resetting editor undo history when switching players (with a `TODO` for per-slot state caching) and preserving immutable draft updates and existing editor workflows.
- Add thorough multi-layer test coverage: `ynwa-fs-compiler` keyword coverage tests, `ynwa-fsc catalog` CLI tests, parameterized pure-TS tokenizer and catalog unit tests, Svelte component tests, and Playwright E2E tests verifying real typing, syntax highlighting tokens, 4-space indentation, and player-switch history isolation.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `football-script`:
  - Modifies `FootballScript Compiler CLI (ynwa-fsc)` to add the `catalog` subcommand and scenario `Catalog subcommand outputs the editor language catalog as JSON`.
- `desktop-app`:
  - Modifies `Team Editor Code Pane and Compiler Errors Panel` (scenario `Switching between Handlers and Preamble tabs displays the selected player's 7 handlers and the team preamble without prototype-only clutter` and scenario `Editing handler or preamble code updates the draft, activates Check, Save, and Revert, and clears any red error dot`) so handler and preamble inputs are rendered as CodeMirror 6 code editors instead of plain `<textarea>` elements.
  - Adds requirement `Team Editor FootballScript Syntax Highlighting and CodeMirror Integration` with acceptance scenarios:
    - `FootballScript syntax highlighting classifies language tokens into four semantic colors`
    - `Code editor provides line numbers, bracket matching, subtle active-line highlight, 4-space Tab indentation, and no auto-closing brackets`
    - `Switching players resets editor undo history without leaking edits across players`
    - `Autonomous frontend language catalog loads statically without backend or cross-repo coupling`

## Impact

- `ynwa-fs-compiler/src/lexer.rs`: exports `pub const KEYWORDS: &[&str]` with unit test verifying exact match with `TokenKind::keyword_name`.
- `ynwa-fsc/src/`: adds `catalog` subcommand (`cli.rs`, `main.rs`, `cli_tests.rs`).
- `tools/generate_fs_catalog.sh`: thin wrapper regenerating `ynwa-app/src/editor/footballScriptCatalog.json` via `cargo run -p ynwa-fsc -- catalog`.
- `openspec/config.yaml`: adds a short rule to run `tools/generate_fs_catalog.sh` when FootballScript syntax keywords or `ynwa-scripts/stdlib.toml` change.
- `ynwa-app/package.json`: adds CodeMirror 6 packages (`@codemirror/state`, `@codemirror/view`, `@codemirror/commands`, `@codemirror/language`, `@lezer/highlight`).
- `ynwa-app/src/editor/`: new generated `footballScriptCatalog.json`, `footballScriptLanguage.ts` (+ unit tests), `footballScriptTheme.ts`.
- `ynwa-app/src/components/`: new `FootballScriptEditor.svelte` (+ component tests) and updated `CodeEditorPane.svelte` (+ updated component tests).
- `ynwa-app/src/styles/editor.css`: CodeMirror 6 layout and theme integration styles.
- `ynwa-app/e2e/`: Playwright E2E tests for FootballScript code editing, syntax highlighting, 4-space `Tab`, and undo isolation across player switches.
- No changes to `ynwa-core`, `ynwa-football`, `ynwa-app-service`, `ynwa-app/src-tauri`, `ynwa-script-tests`, or runtime IPC/HTTP contracts.
