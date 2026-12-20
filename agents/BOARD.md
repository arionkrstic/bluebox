# Work board

README owns status. This file records claims and handoffs. SSD only for this project, including all workspaces and local history.

- P0.1 / P0.2 · Planning editor · main · governance, reference, research lock · complete. No software built.
- P0.3 / P0.4 · Planning editor · main · docs, evidence, ROADMAP.md and studies · source and visual checks complete. G1, S1, N1 and A1 boundaries recorded.
- P0.5 · Planning editor · main · review and evidence/REVIEW.md · complete. All A1 items remain deferred; no call-control or audio access tested.
- G1.6 / E1.1 / E1.2 / E1.4 · Integrator · main · lab & evidence · prepare a disposable Linux guest and verify lifecycle; never use an existing VM. Windows is separate.
- P0.6 / D1.5 · Integrator · main · governance and source preview · verify history, CI and anonymous readback. No installer or Apple guest.
- H1.1 / R1.1 / C1.1 · Integrator · main · Cargo, src/lib.rs, src/main.rs, docs · integrate small read-only host probes and Rune only after tests. Recheck actual build.

## Isolated assignments

Each claim starts from the recorded planning baseline plus this roster. No direct pushes. Review owners return a finding for the integrator to record. Code owners maintain their own local records before handoff. No other file overlaps except isolated progress records. All pending independent verification.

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
