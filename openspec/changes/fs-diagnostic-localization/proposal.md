# Proposal

## Why

`ynwa-fs-compiler` produces structured diagnostics (`DiagnosticKind` with stable `code` and typed parameters) with an inline English `Display` fallback. Because FootballScript targets non-programmer players in a multilingual UI, diagnostic message templates should live in external localization files rather than being hard-coded in Rust source.

This proposal captures the localization mechanism at a high level for design discussion after `fs-lexer-parser` establishes the structured `DiagnosticKind` model.

## What Changes

- Extract human-readable diagnostic message templates out of Rust `Display` implementations into external locale files (e.g., English and Russian) keyed by `DiagnosticKind`'s stable `code` and named parameters.
- Open design questions to resolve before writing specs/design:
  - Template format and crate choice: Mozilla Fluent (`.ftl` via `fluent-bundle`, supporting Russian pluralization/cases) vs lightweight TOML/JSON templates.
  - Whether template rendering lives inside `ynwa-fs-compiler` (behind a thin formatter module) or in a separate localization/UI crate.
  - Compile-time / test-time completeness check guaranteeing every `DiagnosticKind` variant has a valid template in every supported locale file.

## Capabilities

### New Capabilities

### Modified Capabilities
- `football-script`:
  - Modify `Structured Compiler Diagnostics` — add scenarios for rendering localized diagnostic messages from external locale files and verifying template coverage for every `DiagnosticKind` variant (exact scenarios to be finalized during design discussion).

## Impact

- `ynwa-fs-compiler` (diagnostic formatting layer and tests)
- New locale template files (path/format TBD during design)
- `openspec/specs/football-script/spec.md`

