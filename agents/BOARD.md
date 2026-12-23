# Work board

README owns status. This file records claims and handoffs. SSD only for this project, including all workspaces and local history.

- P0.1 / P0.2 · Planning editor · main · governance, reference, research lock · complete. No software built.
- P0.3 / P0.4 · Planning editor · main · docs, evidence, ROADMAP.md and studies · source and visual checks complete. G1, S1, N1 and A1 boundaries recorded.
- P0.5 · Planning editor · main · review and evidence/REVIEW.md · complete. At that review A1 was deferred; no call-control or audio access tested.
- G1.6 / E1.1 / E1.2 / E1.4 · Integrator · main · evidence/LAB.md · Linux lab only; next use a clean host and real manager. No Windows equivalence.
- P0.6 / G1.5 / D1.5 · Integrator · main · source preview · source tree 9e50149 and all three jobs verified. Mark review, installation and release remain separate.
- H1.1 / L1.1 / S1.1 / R1.1 / R1.2 / C1.1 · Integrator · main · Cargo, src, tests and evidence · preview only. Next: a single owner in a private lab, no existing VM. No messaging authorization.

- B2.1 · Integrator · docs/modular-machines · README, ROADMAP, agents, docs and evidence · design handoff. No active implementation. Superseded by Q3.1; no backend bake-off. Do not use a personal guest.

## Q3.1 · Communications review · docs/communications · closed

Integrator · README, ROADMAP, agents, docs and evidence. C01 reviewed call isolation, C02 resource evidence and C03 the guided setup contract on 5aec0af. Accepted sender counters, measured tiers and per-client grants. No active assignments. Next: claim J3.1 and run the offline fixture from docs/TESTING.md. G1 still gates Apple provisioning.

Q3.2 · Integrator · docs/communications · src/bin/bluebox-ui.rs, map and evidence. C04 cleared the frozen native patch for source only. Verified Linux X11 disclosure and themes; Windows UI and packaged scaling remain open. See evidence/COMMUNICATIONS.md. No live permissions granted.

## Preview assignment ledger

All 15 assignments closed. B15 approved the exact source tree only. See the D1.5 record and [host evidence](../evidence/HOST.md). No remaining preview claims. Future work uses a short branch, the progress hook and verified GitHub checks.

- B01 · L1.1 · bb-01 · src/host.rs · KVM access probe.
- B02 · S1.1 · bb-02 · src/evidence.rs · Evidence freshness and invalidation.
- B03 · C1.1 · bb-03 · src/args.rs · Read-only arguments.
- B04 · R1.2 · bb-04 · src/bin/bluebox-ui.rs · Native diagnostic window.
- B05 · P0.6 · bb-05 · agents/progress.py agents/test_progress.py · Progress guard and regression suite.
- B06 · C1.1 · bb-06 · tests/cli.rs · CLI contract tests.
- B07 · E1.2 · bb-07 · review · Experiment protocol.
- B08 · G1.5 · bb-08 · review · Source privacy and notices.
- B09 · E1.4 · bb-09 · review · Fault injection.
- B10 · H1.2 · bb-10 · review · Ownership isolation.
- B11 · R1.1 · bb-11 · review · Rune dependency graph.
- B12 · C1.1 · bb-12 · review · CLI behavior.
- B13 · S1.1 · bb-13 · review · Stale evidence.
- B14 · R1.3 · bb-14 · review · Desktop accessibility.
- B15 · D1.5 · bb-15 · review · Independent source review.

- E1.2 · Linux continuity observed; full protocol still open. E1.3 awaits a Windows 11 WHPX lab. Source-only preview; D1.6 not approved.
- D1.4 · Integrator · docs/preview-verification · SECURITY.md, CONTRIBUTING.md and repository settings · required checks and private reporting enabled. Next: verify advisory delivery with an authorized reporter before release.

## Native motion and offline discovery · feat/native-motion · closed

- Q3.3 · Integrator · Cargo.toml, Rune window, design and evidence. M01 recommended fixed status rows and atomic theme colors. M03 cleared the frozen source patch. Linux checks passed; next qualify native Windows rendering separately.
- J3.1 · Integrator · CLI, tests and setup guide. M02 proposed static refusal and counted offline cases. M03 confirmed partial scope. No active assignments. Next claim: freeze checkpoint messages and drive two isolated clients through a test-only stdio owner. No live setup route.

## Q3.4 · Desktop window · design/desktop-window · closed

Integrator · docs/Bluebox-Window.html, design notes and records. Compact Rune build verified at 0b3ab49. No attached display or live permissions. Browser checks passed; see evidence/WINDOW.md. Next: review the layout before a Rune port. No active assignments.

## Q3.5 · Four-tab workspace · design/desktop-window · closed

Integrator · docs/Bluebox-Workspace.html, design notes, tests and records. Q3.4 verified at 8b59698. No guest, network or native changes. Browser checks passed (evidence/WORKSPACE.md). Next: evaluate the Rust shell with an isolated surface before any native display integration. No assignments open for Q3.5.

## Q3.6 · Cube lettering · design/desktop-window · closed

Integrator · docs/marks, design records. Base ba4f359. Compare a folded B and repeated B with lowercase outlines on the right. Verified both standalone vectors (evidence/MARKS.md). Next: choose a mark before changing the app.

## Q3.7 · Resource monitor and box marks · design/desktop-window · closed

Integrator · docs/Bluebox-Resources.html, design notes, evidence and records. Base 93513ea. Passed paired sample history, spike grouping, expansion and mark checks (evidence/RESOURCES.md). Next: qualify attribution separately before native telemetry. No host, runtime or guest access.

## Q3.7 · Native integration · dot/bluebox-integration-r1 · done (offline)

Bluebox Contributor · native Rust entry point, Rune panes, resource fixtures, safe local preferences, records. Verified exact resource-design source. Locked baseline: 13 default and 19 UI-feature tests. Independent findings resolved. Exact Linux suites 45 / 71, native link and Windows cross-check passed. The owner cleared account attribution for the separate return branch; keep main and the design branch unchanged. See evidence/NATIVE-INTEGRATION.md. No guest or account actions.
