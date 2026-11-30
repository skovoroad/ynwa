# Tasks

## 1. Enforce `Setup(_)` Decision Allowlist (`ynwa-core`)

- [ ] 1.1 Red: add unit tests in `ynwa-core` verifying that during `GameStage::Setup(_)`, `Decision::Run(_)` and `Decision::Stop` are accepted without error, whereas a disallowed variant (`Decision::Kick`) records a descriptive `last_error`, assigns `Decision::Stop` (`decision_processed = false`, `needs_decision = false`), and emits `JournalEvent::DecisionAssigned { decision: Stop, reason: None }`, while `Decision::Kick` in `GameStage::Play` remains accepted; run `cargo test -p ynwa-core` and confirm the disallowed-decision `Setup` test fails.
- [ ] 1.2 Green: update `DecisionSystem::update` in `ynwa-core/src/systems/decision/decision_system.rs` to check `!matches!(decision, Decision::Run(_) | Decision::Stop)` during `GameStage::Setup(_)` and fall back to `Decision::Stop` with `last_error`; run `cargo test -p ynwa-core` and confirm all tests pass.

## 2. Workspace Verification

- [ ] 2.1 Run `cargo test --workspace`, `cargo clippy --workspace --all-targets`, and `cargo fmt --check` and confirm all tests pass with no warnings.

## Workflow follow-up

- Apply and archive only after `scripted-setup-decisions` is archived.
- Archive the change after the project's review requirements are satisfied.
