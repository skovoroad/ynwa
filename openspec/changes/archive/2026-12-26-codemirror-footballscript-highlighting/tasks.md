# Tasks

## 1. Compiler catalog export (`ynwa-fsc catalog`) and generator script

- [x] 1.1 (Red) Add unit tests in `ynwa-fs-compiler/src/lexer_tests.rs` asserting that `KEYWORDS` is sorted, duplicate-free, and matches every keyword lexed by `lex()` / `TokenKind::keyword_name()`; confirm failure via `cargo test -p ynwa-fs-compiler`.
- [x] 1.2 (Green) Expose `pub const KEYWORDS: &[&str]` in `ynwa-fs-compiler/src/lexer.rs` and confirm `cargo test -p ynwa-fs-compiler` passes.
- [x] 1.3 (Red) Add CLI tests in `ynwa-fsc/src/cli_tests.rs` for `ynwa-fsc catalog` (valid sorted JSON with `keywords`, `globals`, `functions`, `actions`, `order_by_keys` matching `KEYWORDS` and `StdlibRegistry::builtin()`, exit `0`; invalid extra args exit `2`); confirm failure via `cargo test -p ynwa-fsc`.
- [x] 1.4 (Green) Implement the `catalog` subcommand in `ynwa-fsc/src/cli.rs` and `ynwa-fsc/src/main.rs`; confirm `cargo test -p ynwa-fsc` passes.
- [x] 1.5 Add `tools/generate_fs_catalog.sh` invoking `cargo run -q -p ynwa-fsc -- catalog > ynwa-app/src/editor/footballScriptCatalog.json`, run it to generate `ynwa-app/src/editor/footballScriptCatalog.json`, and add the brief reminder rule to `openspec/config.yaml` (and a comment in `ynwa-scripts/stdlib.toml`) to re-run the generator when FootballScript keywords or stdlib change.

## 2. CodeMirror 6 dependencies, FootballScript `StreamLanguage`, and dark IDE theme

- [x] 2.1 Install CodeMirror 6 packages (`@codemirror/state`, `@codemirror/view`, `@codemirror/commands`, `@codemirror/language`, `@lezer/highlight`) in `ynwa-app/package.json` and confirm `npm --prefix ynwa-app run check` passes.
- [x] 2.2 (Red) Write comprehensive parameterized unit tests in `ynwa-app/src/editor/footballScriptLanguage.test.ts` covering catalog structural integrity (non-empty, sorted, no duplicates/overlaps), every catalog entry's token class, integers/floats/booleans, strings with escapes and unterminated EOL safety, `#` line/inline comments, valid vs invalid grid cells (`A1`, `Z40`, `I27:R40` vs `A0`, `A41`, `AA1`, `a1`, `A1_var`), keyword-prefix identifiers (`if_close`, `end_zone`, `ball_speed`, `pass_to_me`), operators/punctuation, and a realistic multi-line FootballScript program; confirm tests fail via `npm --prefix ynwa-app test`.
- [x] 2.3 (Green) Implement `ynwa-app/src/editor/footballScriptLanguage.ts` (`StreamLanguage` + exported pure tokenization helper) and `ynwa-app/src/editor/footballScriptTheme.ts` (dark IDE `EditorView.theme` + `HighlightStyle` using a calm four-color green palette and subtle active-line highlight); confirm `npm --prefix ynwa-app test` passes.

## 3. Reusable `FootballScriptEditor.svelte` component

- [x] 3.1 (Red) Write component tests in `ynwa-app/src/components/FootballScriptEditor.test.ts` covering initial text rendering, line-number gutter, syntax-highlighted token spans, `onChange` emission on user edit, no spurious `onChange` on external `value` updates, external `value` synchronization, 4-space `Tab` indentation, verification that typing `(`, `[`, or `"` does NOT auto-insert closing characters, `resetKey` resetting Undo history without leaking edits across keys, and clean teardown on unmount; confirm tests fail via `npm --prefix ynwa-app test`.
- [x] 3.2 (Green) Implement `ynwa-app/src/components/FootballScriptEditor.svelte` (with `lineNumbers`, `bracketMatching`, subtle `highlightActiveLine`, 4-space `Tab`, no `closeBrackets`, `resetKey`-triggered `EditorState` reset, and a `TODO` for per-slot undo history caching) plus supporting styles in `ynwa-app/src/styles/editor.css`; confirm `npm --prefix ynwa-app test` and `npm --prefix ynwa-app run check` pass.

## 4. `CodeEditorPane.svelte` integration and component tests

- [x] 4.1 (Red) Update `ynwa-app/src/components/CodeEditorPane.test.ts` to assert CodeMirror editor mounting for all 7 handlers and the preamble (preserving stable `data-testid` hooks), first-line preview updates on code edits, player-switch undo history isolation, and all existing code pane/errors panel/splitter scenarios; confirm tests fail via `npm --prefix ynwa-app test`.
- [x] 4.2 (Green) Replace handler and preamble `<textarea>` elements in `ynwa-app/src/components/CodeEditorPane.svelte` with `FootballScriptEditor.svelte` wired with per-player/per-handler `resetKey` values and clean `editor.css` styling; confirm all unit and component tests pass via `npm --prefix ynwa-app test` and `npm --prefix ynwa-app run check`.

## 5. Playwright E2E tests and full verification

- [x] 5.1 (Red) Add Playwright E2E tests in `ynwa-app/e2e/` verifying real-browser CodeMirror rendering in the Team Editor (handlers and preamble), visible line numbers, four-color semantic syntax highlighting (keywords, standard-library symbols, literals, comments), 4-space `Tab` insertion, absence of auto-closing brackets on `(` / `"`, and player-switch Undo isolation (`#1` -> `#9` + Undo); update any existing E2E editor selectors if needed.
- [x] 5.2 (Green) Ensure all Playwright E2E tests pass via `npm --prefix ynwa-app run test:e2e`.
- [x] 5.3 Run the complete verification checklist: `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`, `npm --prefix ynwa-app run check`, `npm --prefix ynwa-app test`, `npx --prefix ynwa-app vitest bench --run --reporter=verbose` (compare playback benchmark before/after), and `npm --prefix ynwa-app run test:e2e`.
