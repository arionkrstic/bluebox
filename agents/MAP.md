# Project map

- README.md: task IDs and live status. AGENTS.md: claim and append format for all contributors. CLAUDE.md routes to it. CONTRIBUTING.md: scope. SECURITY.md: private disclosure.
- agents/BOARD.md: claims. agents/WORKLOG.md: chronological evidence. `python3 agents/test_progress.py`: isolated fixtures. `.githooks/pre-commit` invokes `agents/progress.py` on the index; `.github/workflows/progress.yml` uses its BASE TIP mode.
- docs/upstreams.json: proposal pins; docs/licenses/: verbatim MIT notices. THIRD_PARTY_NOTICES.md: distribution responsibilities. LICENSE: original work only.

## Diagnostic preview

- Cargo.toml and Cargo.lock: one Rust package, CLI by default; `ui` enables native Rune, `qa` adds tooling only for developer captures. No guest binary or service.
- src/main.rs and src/args.rs: C1.1 and J3.1, query dispatch and exact syntax. tests/cli.rs: subprocess output and error contract. tests/checkpoint.rs: two discovery processes and a separate synthetic checkpoint model (`cargo test --locked --test checkpoint`). `cargo test --locked`.
- src/lib.rs and src/host.rs: build status and L1.1 process-local KVM open. src/evidence.rs: S1.1 epoch, validity window and explicit invalidation; not wired to a helper.
- src/bin/bluebox-ui.rs: Q3.3 and R1.1–R1.3, `view`, `State`, launch-time KVM and keyed interaction tests. `cargo test --locked --features ui`.
- evidence/HOST.md and evidence/window.png (v02), evidence/compact.png and evidence/COMMUNICATIONS.md (Q3.2), evidence/motion.png and evidence/MOTION.md (Q3.3 and J3.1): scope and actual renders. evidence/LAB.md: E1.1, E1.2, E1.4, H1.2 findings from an external lab, not shipped runtime code. .github/workflows/progress.yml: record guard and host checks.

## Single communications runtime

- docs/PLAN.md and ROADMAP.md: Q3 goals, acceptance order, retired IDs and prior study at 08e7b52. docs/COMPARISON.md: alternatives. evidence/REPLAN.md is historical only.
- docs/PLATFORMS.md: K2 firmware guidance and release evidence. docs/STORAGE.md: P3 allocations, display cost and disk migration. docs/DESIGN.md: compact Rune view.
- docs/AGENT-ACCESS.md: J3 proposed MCP tools, grants, refusal and human handoff. docs/CALLS.md: A1/A3 research, audio, camera gate, provider and measurements. docs/TESTING.md: next offline experiment.

## Related sources and earlier studies

- docs/PLAN.md → decision summary; docs/DECISIONS.md → G1 rights, versions and scope. ROADMAP.md → sequencing plus A1 voice decision. docs/SOURCES.md → numbered references across documents.
- docs/REFERENCE.md → prior architecture and Windows failures. evidence/REFERENCE.md → bounded Linux resource sample. docs/UPSTREAM.md → alternatives, dependency and imessage-box review.
- docs/ARCHITECTURE.md → H1, L1, W1 and N1 ownership, IPC and display lease. docs/INSTALLATION.md → V1 stages. docs/DETECTION.md → S1 state machines and capability matrix. docs/RECOVERY.md → F1 response rules.
- docs/Bluebox-Workspace.html → Q3.5 four-tab study, sample charts, draft permissions and inline logo alternatives. Open offline; checks in evidence/WORKSPACE.md.
- docs/Bluebox-Window.html → Q3.4 desktop design only. Open offline; see evidence/WINDOW.md for browser checks.
- docs/Bluebox-studies.html → earlier R1 messaging study only. Open offline; choose a state and theme. The illustrative controls have no runtime access.
- docs/MESSAGING.md → M1 / C1 CLI, stream, staging and uncertain delivery. docs/SECURITY.md → privacy and grants. docs/TESTING.md → E1 fixture and T1 budgets. docs/RELEASE.md → D1 packaging and removal.
- evidence/REVIEW.md → P0.5 document and mockup checks, scope limits and reproduction criteria. A1.1–A1.5 are in README.md; docs/CALLS.md defines both call boundaries.
- docs/marks/ → standalone cube lettering candidates. See evidence/MARKS.md for vector and render checks.
- docs/Bluebox-Resources.html → Q3.7 Info study with inline box marks and simulated history. Open offline; evidence/RESOURCES.md describes checks.
- docs/marks/wordmarks/ → adjacent and inline 3D box candidates. See evidence/WORDMARKS.md for visual checks.
- assets/brand/ → approved Facet wordmarks for light and dark backgrounds and standalone cube. See docs/DESIGN.md.
