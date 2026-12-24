# Proposal

## Why

The architecture rules require `ynwa-app-service` to own every type in its public API (except `ynwa_replay_format::MatchReplay`) and never expose or `pub use` types from engine, storage, recording, or compiler crates. Today this is verified manually during review: the Tauri crate compiles without engine crates, but that does not catch a newly added `pub use ynwa_core::...` or a new public signature/field in `ynwa-app-service` that leaks an engine type. A checklist limited to currently known types would not prevent regressions as new service contracts and types are added.

## What Changes

- Add automated architectural boundary checks for `ynwa-app-service` that enforce the ownership invariant over the whole public surface, including future types, rather than enumerating existing structs and functions.
- Scope the checks to the service-owned contract boundary: public types, traits, fields, function parameters/returns, and `pub use` re-exports, with `ynwa_replay_format::MatchReplay` as the only allowed external presentation type.
- Keep the enforcement approach open for discussion; candidate mechanisms are:
  - an AST-based source test (e.g. parsing `ynwa-app-service` sources) that fails when a public item or re-export references a forbidden crate, and restricts `contracts.rs` to allowed dependencies;
  - a lightweight textual source invariant test as a simpler but less precise alternative;
  - structural compile-time separation (a dedicated contracts crate with no engine/storage/compiler dependencies), which gives the strongest guarantee but is a larger architectural change.
- Do not change runtime behavior or the existing `ynwa-app-service` public API.

## Capabilities

### New Capabilities

<!-- None -->

### Modified Capabilities

- `architecture`: Add a requirement that the service-owned application service boundary is enforced by automated checks covering all current and future public items, not only an enumerated list of existing types.

## Proposed Acceptance Scenarios

- **Automated check rejects a leaked public type:** when a new public item (struct, enum, trait, field, parameter, return type, or `pub use` re-export) in `ynwa-app-service` exposes a type from `ynwa-core`, `ynwa-football`, `ynwa-repository`, `ynwa-recording`, `ynwa-decisions`, or `ynwa-fs-compiler`, the boundary check fails with a message naming the offending item and crate path.
- **Automated check accepts compliant additions:** when a new service-owned public type is added to `ynwa-app-service` without forbidden crate references (with `ynwa_replay_format::MatchReplay` still allowed), the boundary check passes without requiring a hardcoded allowlist update.
- **Contract module dependency constraint is enforced:** `ynwa-app-service/src/contracts.rs` is verified to import only `std`, `async_trait`, and `ynwa_replay_format::MatchReplay`, so new contract types cannot acquire engine/storage/compiler dependencies.

## Impact

- Affects `ynwa-app-service` tests and possibly dev-dependencies; the exact mechanism may also affect workspace structure or `ynwa-app/src-tauri` dependencies if compile-time crate separation is chosen.
- May add a spec requirement under the `architecture` capability for automated boundary enforcement.
- No runtime behavior, IPC shapes, or frontend code changes are intended.

## Open Questions for Discussion

- Which enforcement level is preferred: an AST source test now, a lightweight textual check, or moving contracts into a separate crate?
- Should the check cover the entire public surface of `ynwa-app-service` (including `FsTeamService` and `LocalSimulationService` public methods), or specifically module-level rules for `contracts.rs` and `lib.rs` re-exports?
- Should the check also validate the dependency graph (for example, that `ynwa-app/src-tauri` never depends on engine crates) and module dependency rules such as adapters not importing each other?
- Is a new general capability needed, or should this remain a requirement of the existing `architecture` capability?
