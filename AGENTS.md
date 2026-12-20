# Working on Bluebox

1. Humans and automated contributors: read this file, agents/BOARD.md, agents/MAP.md, the relevant README items, ROADMAP and linked decisions before starting. Inspect status, diff and active claims. Coordinate overlap and preserve unrelated edits. A roadmap is not permission to publish, access messages, start a guest or change a machine.
2. Claim an exact ID before work. Record owner, branch, affected files, last verified state, blocker and next check on the board. Append the start record. Checkpoint at meaningful boundaries and before long pauses. Only push to an authorized branch.
3. Log attempts as they happen, including failed approaches, evidence, fixes, decisions, residual risks, rollback and exact resume command or experiment. No private reasoning, prompts, paths, conversations, machine identities, credentials or unsanitized outputs. Never import a personal implementation or its history. See SECURITY.md.
4. Test the behavior you change, including negative paths. Use failing fixtures before changes. Keep sanitized results under evidence/ with platform, scope, revision and skipped checks. Neither compilation nor simulation nor a green documentation workflow proves an installed product or real messaging. Map every new module, entry point and test command. Resolve dependency rights before reuse.
5. On **every work commit**, refresh README checkboxes and parent state, add a new dated Progress line, update agents/BOARD.md and append agents/WORKLOG.md. Never edit old log text; append corrections. Clear active claims on completion. If paused, leave owner, exact blocker and next action. Use a neutral public alias and a non-personal commit email.
6. Enable `git config --local core.hooksPath .githooks`. Review staged content, run `git diff --cached --check`, `python3 agents/test_progress.py` and `sh .githooks/pre-commit`. The index and every non-merge commit (including roots, across all reachable history for a new branch) are checked by the same script. No work in merge commits. Require linear history and protected checks before public collaboration. Review policy changes manually; hooks can be bypassed and structural checks cannot prove truth. Verify remote checks only after an authorized push. Keep independent local milestone history. This project's checkout, planning, scratch, builds, worker copies and recovery repository are SSD-only. Do not use the 4 TB drive or its checkpoint tools. Confirm actual storage before creating a new working directory.

## Record format

Under README Progress add `- YYYY-MM-DD · P0.1 — Factual delta.` with the actual task ID and date. Keep the same ID on the board for that commit. Append one matching block per entry:

```text
## YYYY-MM-DD · P0.1 · contributor · branch · active
- Work: Scope, change and why.
- Evidence: Tests, actual results and limitations.
- Blockers: Remaining risk or none.
- Next: Exact action; rollback where relevant.
```

Use active, paused, blocked or done for records. Only done roadmap children have an x. A parent is done only when every child is done. Use active for ongoing work, ready for unblocked work, blocked for missing decisions or prerequisites, unverified for work awaiting proof and deferred for intentionally later scope.

## Keep changes small

Use the smallest patch that proves the behavior. Prefer standard library facilities and one shared source of truth. No placeholder subsystems or speculative extension points. Isolated contributors update the same records in their own branch; the integrator reconciles them into a single linear commit with evidence. Read-only reviewers have their claim and disposition logged by the integrator.
