---
name: quick-task
description: Execute small, localized coding or file-editing tasks directly without creating an OpenSpec change, while still strictly following project rules, conventions, and existing OpenSpec specs. Use when the user asks for a quick fix, small script, refactor, or minor edit bypassing the full OpenSpec workflow.
---

# Quick Task (Bypass OpenSpec Change)

Follow these steps to complete a small task without creating files in `openspec/changes/`:

1. **Load project rules:** Read `openspec/config.yaml` (and `openspec/project.md`, if present). Apply all rules from `context` and `operations.apply.guidance` (including TDD / Test Freeze requirements).
2. **Check relevant specs:** Scan `openspec/specs/` for domains related to the task and read the relevant `spec.md` files so the change does not violate existing contracts.
3. **Skip OpenSpec artifacts:** Do NOT run `openspec new`, do NOT create a change directory, `proposal.md`, or `tasks.md`.
4. **Execute the task:** Perform the requested edits directly, keeping changes minimal and scoped.
5. **Guard against spec drift:**
   - If the task changes documented public behavior, finish the edit and explicitly note which file in `openspec/specs/` now needs a small update (or ask whether to update it in place).
   - If the task only fixes a bug (aligning code with an existing spec), refactors internals, or touches tooling/configs — proceed directly.
