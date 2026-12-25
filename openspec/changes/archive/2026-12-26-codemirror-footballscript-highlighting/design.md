# Design

## Context

`CodeEditorPane.svelte` currently renders up to 4 handler `<textarea>` elements on the "Игра" tab, 3 on "Стандарты", and 1 large `<textarea>` on "Преамбула". Editing tactics without syntax highlighting, line numbers, or indentation makes non-trivial FootballScript handlers and preambles hard to read and debug against `check_team` line-numbered errors.

The frontend (`ynwa-app/`) may be split into an autonomous repository in the future, so language metadata for syntax highlighting must live as a static artifact inside `ynwa-app/` with zero runtime IPC calls and zero cross-repository imports or tests.

## Goals / Non-Goals

**Goals:**
- Replace plain `<textarea>` elements in `CodeEditorPane.svelte` with a reusable CodeMirror 6 Svelte 5 component (`FootballScriptEditor.svelte`).
- Provide accurate, fast FootballScript syntax highlighting via a custom `StreamLanguage` backed by an autonomous static JSON catalog `ynwa-app/src/editor/footballScriptCatalog.json`.
- Generate `footballScriptCatalog.json` deterministically from compiler truth (`ynwa-fs-compiler::lexer::KEYWORDS` + `StdlibRegistry::builtin()`) via `ynwa-fsc catalog` and a thin monorepo wrapper `tools/generate_fs_catalog.sh`, documented in `openspec/config.yaml` rules.
- Provide line numbers, standard `()` / `[]` bracket matching, subtle active-line highlighting, and 4-space `Tab` indentation aligned with existing `.fs` team files.
- Keep Undo history isolated per player switch (resetting `EditorState` on player/team switch, with a `TODO` for future per-slot `EditorState` caching).
- Achieve thorough, deterministic test coverage across compiler/CLI tests, tokenizer unit tests, Svelte component tests, and Playwright E2E tests.

**Non-Goals:**
- Autocomplete (`@codemirror/autocomplete`) — deferred to a separate change.
- Auto-closing brackets (`closeBrackets`) — intentionally excluded to avoid surprising non-programmer players.
- Block-keyword pair matching (`if`/`for`/`block` <-> `end if`/`end for`/`end block`) — deferred to a later change.
- Inline compiler diagnostics (`@codemirror/lint`) and click-to-jump from the errors panel — deferred.
- Per-slot cached Undo/Redo history across player switches — deferred (tracked by a `TODO` comment).
- Any backend runtime API changes (`ynwa-app-service`, `src-tauri`, `ynwa-core`).

## Decisions

### 1. Compiler-driven catalog export (`ynwa-fsc catalog`) + `tools/generate_fs_catalog.sh`

- Expose `pub const KEYWORDS: &[&str]` in `ynwa-fs-compiler/src/lexer.rs` (unit-tested to match `TokenKind::keyword_name` exhaustively).
- Add a `catalog` subcommand to `ynwa-fsc` (sibling to `registry`, leaving `ynwa-fsc registry` unchanged) that prints deterministic, alphabetically sorted JSON to `stdout`:
  ```json
  {
    "keywords": ["and", "asc", "because", "..."],
    "globals": ["attack_position", "ball", "..."],
    "functions": ["count_opponents_around", "distance", "..."],
    "actions": ["chase_ball", "kick_to", "pass_to", "..."],
    "order_by_keys": ["distance_to_ball", "distance_to_me", "..."]
  }
  ```
- Add `tools/generate_fs_catalog.sh` which runs `cargo run -q -p ynwa-fsc -- catalog > ynwa-app/src/editor/footballScriptCatalog.json`.
- Add a concise rule in `openspec/config.yaml` (`Rules:`) stating that whenever FootballScript keywords or `ynwa-scripts/stdlib.toml` change, `tools/generate_fs_catalog.sh` must be re-run to regenerate `ynwa-app/src/editor/footballScriptCatalog.json`.

**Rationale:**
- **Zero coupling in both directions:** `ynwa-fsc` knows nothing about `ynwa-app/`, and `ynwa-app/` knows nothing about `ynwa-scripts/` or `ynwa-fs-compiler/`. Only the two-line wrapper in `tools/` connects paths in the monorepo.
- **No fragile regex parsing:** keywords and stdlib names come straight from the Rust compiler.
- **Future-ready:** `ynwa-fsc catalog` can later be extended with function parameter names/types for autocomplete without changing the architecture.

### 2. Custom `StreamLanguage` tokenizer (`footballScriptLanguage.ts`)

Use `@codemirror/language`'s `StreamLanguage.define(...)` backed by a pure, testable token-classification helper exported alongside the language definition so unit tests can directly assert token types for arbitrary snippets without needing a browser DOM.

Tokenization rules (aligned with `ynwa-fs-compiler/src/lexer.rs`):
1. **Whitespace:** consumed without token (`null`).
2. **Line comments:** `#` to end of line -> `comment`.
3. **Strings:** `"` until closing `"` (handling `\"` / `\\` escapes; stopping cleanly at EOL if unterminated so highlighting never bleeds across lines) -> `string`.
4. **Numbers:** integer or float literals (`\d+(\.\d+)?`) -> `number`.
5. **Grid cell coordinates:** uppercase column `A`–`Z` followed by row `1`–`40` as a standalone word (e.g. `A1`, `K20`, `Z40`, and ranges `A1:Z40` where `:` is punctuation between two cell tokens) -> `atom` (styled as a positional literal, distinct from plain identifiers). Must reject invalid cells like `A0`, `A41`, `AA1`, or `A1x`.
6. **Words (`[A-Za-z_][A-Za-z0-9_]*`):** classified strictly by exact membership in `Set`s built from `footballScriptCatalog.json`:
   - `true` / `false` -> `bool`
   - other `keywords` -> `keyword`
   - `actions` -> `typeName` (styled with terminal emerald accent)
   - `functions` or `order_by_keys` -> `function(variableName)`
   - `globals` -> `propertyName` / `variableName.special`
   - anything else -> `variableName`
7. **Operators and punctuation:** `...`, `==`, `!=`, `<=`, `>=`, `=`, `<`, `>`, `+`, `-`, `*`, `:`, `,`, `(`, `)`, `[`, `]` -> `operator` / `punctuation` / `bracket`.

### 3. Dark IDE theme (`footballScriptTheme.ts`)

Build a CodeMirror `EditorView.theme(...)` + `HighlightStyle.define(...)` harmonized with `ynwa-app/src/styles/tokens.css`:
- Monospace font `var(--font-mono)`, dark green-tinted editor/gutter background `#080d0b`, and calm base text `#b3c7ba`.
- Line number gutter in muted green-gray with a hairline border.
- Subtle green-tinted active-line background (`rgba(134, 199, 154, 0.045)`) and subtle active-line gutter highlight.
- Matching bracket highlight (`()`, `[]`) using soft emerald outline/tint (`var(--ide-accent-soft)` / `var(--ide-accent-border)`).
- Calm, green-leaning syntax palette collapsed to exactly four semantic colors:
  - `keyword`: soft mint green (`#86c79a`, semibold)
  - standard-library symbols (`action`, `function`, `order_by_key`, `global`): muted emerald (`#58b889`; actions semibold)
  - literals (`string`, `number`, `bool`, `grid cell (atom)`): pale olive green (`#a9c978`)
  - `comment`: dark muted green-gray (`#526b5c`, italic)
- Identifiers, operators, punctuation, and brackets keep the default base text color (`#b3c7ba`), with bracket matching handled by decorations rather than a separate syntax color.

### 4. `FootballScriptEditor.svelte` wrapper and `CodeEditorPane.svelte` integration

Props for `FootballScriptEditor.svelte`:
- `value: string` — controlled source text
- `resetKey: string` — identity key (e.g. `${team.team_id}:${selectedPlayerNumber}:${handler.id}` or `${team.team_id}:preamble`). When `resetKey` changes, recreate `EditorState` via `view.setState(...)` so Undo/Redo history resets cleanly (include a `// TODO: cache EditorState per (playerNumber, handlerId) to preserve undo history across player switches`).
- `testId: string` — placed on the editor wrapper (`data-testid={testId}`) so component and E2E tests locate editors reliably without coupling to internal CM6 DOM classes.
- `variant: 'handler' | 'preamble'` — controls min/max height & flex sizing in CSS.
- `onChange: (value: string) => void` — fired only on user document changes (`update.docChanged`), guarded against feedback loops when syncing external `value` changes (e.g. Revert).

Configured CodeMirror 6 extensions:
- `lineNumbers()`
- `history()` + `keymap.of([...defaultKeymap, ...historyKeymap, indentWithTab])`
- `indentUnit.of('    ')` (4 spaces)
- `bracketMatching()`
- `highlightActiveLine()` + `highlightActiveLineGutter()`
- `footballScriptLanguage` + `syntaxHighlighting(footballScriptHighlightStyle)` + `footballScriptEditorTheme`
- Explicitly **NOT** included: `closeBrackets()`, `autocompletion()`, `linter()`.

### 5. Abstraction boundary verification

- `ynwa-fs-compiler` and `ynwa-fsc` stay completely agnostic of `ynwa-app`.
- `ynwa-app/src/editor/` owns the generated catalog, tokenizer, theme, and code model (pure TS, no Tauri or parent-directory imports).
- `ynwa-app/src/components/FootballScriptEditor.svelte` owns the CM6 lifecycle.
- `ynwa-app/src/api/` and `ynwa-app/src-tauri/` are completely untouched.

## Risks / Trade-offs

- **Manual regeneration discipline:** Because `tools/generate_fs_catalog.sh` is run manually on language/stdlib changes rather than on every test run, forgetting to run it could temporarily leave `footballScriptCatalog.json` behind `stdlib.toml`. Mitigated by adding an explicit rule to `openspec/config.yaml` and a reminder comment in `ynwa-scripts/stdlib.toml`.
- **CM6 in `jsdom`:** `jsdom` does not compute real layout geometry (`getClientRects`), so `EditorView` works for DOM/state/transaction tests in Vitest, while real keyboard typing, visual syntax colors, `Tab` indentation, and `Ctrl+Z` behavior must also be verified in Playwright E2E tests.
- **Updating `CodeEditorPane.test.ts`:** Existing tests query `handler-textarea-*` and `preamble-textarea` and dispatch `fireEvent.input`. Migrating to `FootballScriptEditor.svelte` requires updating test helpers to interact with the CM6 editor cleanly while keeping every existing behavioral assertion intact.

## Test strategy

Every requirement and edge case is covered across four independent layers:

1. **Compiler & CLI generator tests (`ynwa-fs-compiler/src/lexer_tests.rs` and `ynwa-fsc/src/cli_tests.rs`):**
   - *Traces to `Catalog subcommand outputs the editor language catalog as JSON`:*
     - Lexer unit test verifying `KEYWORDS` matches every keyword recognized by `lex()` / `TokenKind::keyword_name()` with zero duplicates and sorted order.
     - `ynwa-fsc catalog` CLI test verifying exit code `0`, valid JSON output containing sorted, duplicate-free `keywords`, `globals`, `functions`, `actions`, and `order_by_keys` matching `KEYWORDS` and `StdlibRegistry::builtin()`, and verifying invalid extra flags/args exit with status `2`.

2. **Pure TypeScript tokenizer & catalog unit tests (`ynwa-app/src/editor/footballScriptLanguage.test.ts`):**
   - *Traces to `FootballScript syntax highlighting classifies language tokens into four semantic colors` and `Autonomous frontend language catalog loads statically without backend or cross-repo coupling`:*
     - Structural integrity test on `footballScriptCatalog.json`: non-empty arrays, sorted entries, zero duplicates within or across disjoint categories.
     - Parameterized test verifying every entry in `footballScriptCatalog.json` (`keywords`, `actions`, `functions`, `order_by_keys`, `globals`) resolves to its expected token class.
     - Parameterized literal & operator tests: integers, floats (`0.5`, `15.25`), booleans (`true`, `false`), strings with spaces/punctuation/escaped quotes (`"say \"hi\""`), unterminated string at end of line (does not bleed into next line), `#` comments (full-line and inline trailing comments containing keywords/quotes).
     - Parameterized grid cell boundary tests: valid cells (`A1`, `Z40`, `M20`, range `I27:R40`) vs invalid lookalikes (`A0`, `A41`, `AA1`, `a1`, `A1_var`, `B99`) which MUST NOT be tagged as grid cells.
     - Prefix/substring isolation tests: identifiers like `if_close`, `for_player`, `end_zone`, `decision_maker`, `ball_speed`, `pass_to_me`, `distance_x` MUST be tagged as plain `variableName`, never as keywords/stdlib symbols.
     - Multi-line realistic FootballScript program test (preamble + `block` + `if ... then ... else ... end if` + `for ... order by ... where ... do ... end for` + `decision: ... because "..."`).

3. **Svelte component tests (`ynwa-app/src/components/FootballScriptEditor.test.ts` and `CodeEditorPane.test.ts`):**
   - *Traces to `Code editor provides line numbers, bracket matching, subtle active-line highlight, 4-space Tab indentation, and no auto-closing brackets`, `Switching players resets editor undo history without leaking edits across players`, and all `Team Editor Code Pane and Compiler Errors Panel` scenarios:*
     - `FootballScriptEditor.test.ts`:
       - Renders initial document text, line-number gutter (`.cm-lineNumbers`), and highlighted syntax spans.
       - Emits `onChange` on document edit and does not emit spurious `onChange` when `value` prop updates externally (e.g. Revert).
       - Synchronizes external `value` updates into the editor content.
       - Pressing `Tab` inserts exactly 4 spaces (`"    "`).
       - Typing `(`, `[`, or `"` inserts only that single character (verifies `closeBrackets` is disabled).
       - Changing `resetKey` replaces `EditorState` so triggering Undo (`undo` command / `Ctrl+Z`) after switching `resetKey` does NOT restore the previous document's text.
       - Destroying the component cleanly destroys `EditorView` without errors.
     - `CodeEditorPane.test.ts`:
       - Retains and passes all existing scenarios (3 tabs, `#NN` pill, 4 play / 3 set-piece handlers open by default, accordion toggling, first-line preview updates on edit, player switching updates handler editors and resets undo history, preamble editing, error auto-expand & badges, splitter drag clamping).

4. **Playwright E2E tests (`ynwa-app/e2e/`):**
   - *Traces to all `Team Editor FootballScript Syntax Highlighting and CodeMirror Integration` and `Team Editor Code Pane and Compiler Errors Panel` scenarios:*
     - Opens Team Editor in real browser, verifies CodeMirror editors mount on "Игра", "Стандарты", and "Преамбула" with line-number gutters.
     - Verifies syntax highlighting renders four semantic colors: keywords, standard-library symbols (actions, functions, globals), literals (strings, numbers, grid cells), and comments, with shared colors inside each group.
     - Types real FootballScript code including `Tab` (verifying 4 spaces inserted) and `(` / `"` (verifying no auto-closing character inserted).
     - Edits handler for player `#1`, switches to player `#9`, presses `Control+z` / `Meta+z`, and verifies player `#9`'s handler is unchanged (no cross-player undo leak).
     - Verifies existing E2E editor flows (Check, Save, Revert, dirty indicators) continue passing cleanly.
