# Project map

- README.md: task IDs and live status. AGENTS.md: claim and append format for all contributors. CLAUDE.md routes to it. CONTRIBUTING.md: scope. SECURITY.md: private disclosure.
- agents/BOARD.md: claims. agents/WORKLOG.md: chronological evidence. `python3 agents/test_progress.py`: isolated fixtures. `.githooks/pre-commit` invokes `agents/progress.py` on the index; `.github/workflows/progress.yml` uses its BASE TIP mode.
- docs/upstreams.json: proposal pins; docs/licenses/: verbatim MIT notices. THIRD_PARTY_NOTICES.md: distribution responsibilities. LICENSE: original work only.

## Diagnostic preview

- Cargo.toml and Cargo.lock: one Rust package, CLI by default; `ui` enables native Rune, `qa` adds tooling only for developer captures. No guest binary or service.
- src/main.rs and src/args.rs: C1.1, query dispatch and exact syntax. tests/cli.rs: subprocess output and error contract. `cargo test --locked`.
- src/lib.rs and src/host.rs: build status and L1.1 process-local KVM open. src/evidence.rs: S1.1 epoch, validity window and explicit invalidation; not wired to a helper.
- src/bin/bluebox-ui.rs: R1.1–R1.3, `view`, `State`, launch-time KVM and keyed interaction tests. `cargo test --locked --features ui`.
- evidence/HOST.md and evidence/window.png: scope and actual renders. evidence/LAB.md: E1.1, E1.2, E1.4, H1.2 findings from an external lab, not shipped runtime code. .github/workflows/progress.yml: record guard and host checks.

## Machine platform plan · no implementation implied

- docs/PLAN.md and ROADMAP.md: release boundary and dependency order. docs/COMPARISON.md: B2 evidence and engine selection. evidence/REPLAN.md: review limits.
- docs/PLATFORMS.md: K2 host preflight, Y2 macOS and U2 profiles. docs/INSTALLATION.md: U2 setup and optional V1 extension. docs/STORAGE.md: P2 admission, accounting and offline moves.
- docs/ARCHITECTURE.md: shared owner, journal, drivers and native adapters. docs/AGENT-ACCESS.md: J2 MCP tools, SSH pairing and grants. docs/DESIGN.md: Z2 machine picker, list and consent. docs/TESTING.md: B2 comparison and per-platform gates.

## Related sources and earlier studies

- docs/PLAN.md → decision summary; docs/DECISIONS.md → G1 rights, versions and scope. ROADMAP.md → sequencing plus A1 voice decision. docs/SOURCES.md → numbered references across documents.
- docs/REFERENCE.md → prior architecture and Windows failures. evidence/REFERENCE.md → bounded Linux resource sample. docs/UPSTREAM.md → alternatives, dependency and imessage-box review.
- docs/ARCHITECTURE.md → H1, L1, W1 and N1 ownership, IPC and display lease. docs/INSTALLATION.md → V1 stages. docs/DETECTION.md → S1 state machines and capability matrix. docs/RECOVERY.md → F1 response rules.
- docs/Bluebox-studies.html → earlier R1 messaging study only. Open offline; choose a state and theme. The illustrative controls have no runtime access.
- docs/MESSAGING.md → M1 / C1 CLI, stream, staging and uncertain delivery. docs/SECURITY.md → privacy and grants. docs/TESTING.md → E1 fixture and T1 budgets. docs/RELEASE.md → D1 packaging and removal.
- evidence/REVIEW.md → P0.5 document and mockup checks, scope limits and reproduction criteria. A1.1–A1.5 are in README.md; ROADMAP.md defines the FaceTime Audio boundary.
