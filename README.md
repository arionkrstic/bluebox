# Bluebox

A small, local-first iMessage utility in development for **Windows and Linux**. The goal is to sign in through genuine macOS, close the viewer and use the connection from the tray or CLI. No Bluebox account, hosted relay or AI subscription.

**Developer preview · not a messaging client yet.** The Rust CLI can check local KVM access. The native Rune window can show that result, expand host details and switch appearances. No installer, background service, macOS provisioning or messaging is included.

![Native Rune window in light and dark mode](evidence/window.png)

The image shows two actual Rune renders in an isolated environment without a KVM device. Device access, a running guest and working messaging are separate facts.

## Try the preview

From a source checkout with a current Rust toolchain and Git (tested on Linux x86-64):

```sh
cargo run --locked -- doctor
cargo run --locked -- status --json
cargo run --locked --features ui --bin bluebox-ui
```

The CLI has no third-party runtime dependency. Cargo may fetch the locked optional Rune source. The first UI build compiles Rune. No command starts a guest, opens Messages or needs elevated privileges.

| Query | Meaning |
|---|---|
| `bluebox doctor [--json]` | Can this process open the Linux KVM device? This does not test acceleration. Other platforms report `unsupported` for this probe. |
| `bluebox status [--json]` | Reports the limits of this build: runtime `unavailable`, messaging `unknown`. Not a scan for personal VMs. |

JSON version 1; exit 0 means the query ran, not that messaging works. Unknown commands exit 2 without repeating arguments. [Validation](evidence/HOST.md) · [Disposable Linux experiment](evidence/LAB.md)

## The no-Mac goal

Apple’s [standard macOS terms](https://www.apple.com/legal/sla/docs/macOS27.pdf) (§§2B, 2J) do not establish permission for the intended non-Apple host. Supplying your own installer does not settle that restriction. No Mac-dependent edition has been substituted. Never enter Apple credentials in Bluebox or an issue. Apple and iMessage are third-party marks; this independent project is not affiliated with Apple.

[Contribute](CONTRIBUTING.md) · [Report a concern](SECURITY.md) · [Work board](agents/BOARD.md) · [Notices](THIRD_PARTY_NOTICES.md) · [MIT](LICENSE)

## Planning guide

[Start here](docs/PLAN.md) · [Decision record](docs/DECISIONS.md) · [Architecture](docs/ARCHITECTURE.md) · [Setup checks](docs/DETECTION.md) · [Proposed interface](docs/Bluebox-studies.html) · [Test plan](docs/TESTING.md) · [Order of work](ROADMAP.md) · [Source index](docs/SOURCES.md)

Open the downloaded HTML study offline to inspect the proposed states. It is not a web frontend. Genuine Apple sign-in, explicit permissions and automatic advancement only on reliable evidence are requirements. Headless Linux is a separate test target. A future FaceTime Audio call to a chosen agent belongs to A1; no supported duplex endpoint has been established.

## Live roadmap

Only this checklist owns status. **Done** means the named evidence exists, **active** means claimed, **ready** needs no technical prerequisite, **blocked** needs a dependency or approval, **unverified** awaits proof, **deferred** is deliberately outside the first release. Readiness never grants permission to run tests.


### B2 · Modular machines · active

- [ ] B2.1 · active · Replan local machines, host support and delegated access

### P0 · Research and review · done

- [x] P0.1 · done · Establish an independent tree, policy, checks and notices
- [x] P0.2 · done · Inspect reference boundaries, primary sources and dependency candidates
- [x] P0.3 · done · Write engineering decisions, release gates and experiment protocol
- [x] P0.4 · done · Draw and inspect compact light and dark state studies
- [x] P0.5 · done · Validate review packet, citations and checklist parity
- [x] P0.6 · done · Exercise the progress workflow on GitHub after push approval

### G1 · Rights and scope · blocked

- [x] G1.1 · done · Review no-Mac grant requirements with the owner
- [ ] G1.2 · blocked · Obtain a written basis covering distribution and enabling non-Apple use
- [ ] G1.3 · blocked · Resolve service automation, remote display and relay interpretation
- [ ] G1.4 · blocked · Approve or decline a separate physical Mac option explicitly
- [ ] G1.5 · unverified · Clear name, trademarks and public-source scope before publication
- [x] G1.6 · done · Approve the exact plan and permitted experiment boundaries

### E1 · First experiment · unverified

- [x] E1.1 · done · Freeze a disposable non-Apple guest fixture and emulator hashes
- [ ] E1.2 · unverified · Test KVM control, heartbeat and viewer separation
- [ ] E1.3 · blocked · Test WHPX control, heartbeat and viewer separation independently
- [x] E1.4 · done · Inject a missing shutdown acknowledgment and prove bounded recovery
- [ ] E1.5 · blocked · Review evidence and decide direct QMP versus delegated lifecycle

### H1 · Host core · blocked

- [ ] H1.1 · blocked · Define versioned service actions, events and error envelopes
- [ ] H1.2 · blocked · Enforce one owner, generation checks and stale process rejection
- [ ] H1.3 · blocked · Separate saved, applied and guest-confirmed settings
- [ ] H1.4 · blocked · Validate atomic config recovery and interrupted migrations
- [ ] H1.5 · blocked · Enforce local peer identity, per-client scopes and revocation
- [ ] H1.6 · blocked · Protect secrets and reject unauthenticated management access

### L1 · Linux integration · unverified

- [ ] L1.1 · unverified · Validate KVM permissions in the actual service session
- [ ] L1.2 · blocked · Test Intel and AMD acceleration on Mint and Ubuntu
- [ ] L1.3 · blocked · Package user unit, graphical launch and safe shutdown
- [ ] L1.4 · blocked · Exercise Cinnamon, X11 and Wayland tray loss and reactivation

### W1 · Windows integration · blocked

- [ ] W1.1 · blocked · Check WHPX availability, elevation and reboot-resume behavior
- [ ] W1.2 · blocked · Validate Intel and AMD separately on clean Windows 11
- [ ] W1.3 · blocked · Prove named-pipe isolation and per-user process containment
- [ ] W1.4 · blocked · Test Explorer restart, fast user switching and signed setup

### V1 · Eligible runtime only · blocked

- [ ] V1.1 · blocked · Approve exact host, OS, media, purpose and firmware matrix
- [ ] V1.2 · blocked · Verify provenance and resumable download journal
- [ ] V1.3 · blocked · Measure sparse growth, capacity preflight and out-of-space behavior
- [ ] V1.4 · blocked · Prove trusted display attach, input release and detach
- [ ] V1.5 · blocked · Pair helper without manual SSH or a reusable enrollment secret
- [ ] V1.6 · blocked · Prove console-session startup, permissions and revocation
- [ ] V1.7 · blocked · Separate account activation, cloud sync and actual service readiness

### S1 · Evidence-driven setup and recovery · unverified

- [ ] S1.1 · unverified · Define capability evidence, expiry, five states and invalidation dependencies
- [ ] S1.2 · blocked · Prove boot, session, helper and transport checks independently
- [ ] S1.3 · blocked · Validate Messages launch versus account and activation evidence per OS
- [ ] S1.4 · blocked · Test effective file access and sender-specific Apple Events grants
- [ ] S1.5 · blocked · Verify watch, read and send independently with no unsolicited traffic
- [ ] S1.6 · blocked · Advance automatically on fresh evidence and reopen only the failed step
- [ ] S1.7 · blocked · Reject visual automation and timer-based completion in every setup path

### N1 · Headless Linux and temporary display · blocked

- [ ] N1.1 · blocked · Prove service-only boot with no graphical host or continuous rendering
- [ ] N1.2 · blocked · Validate private display lease, peer binding, expiry and revocation
- [ ] N1.3 · blocked · Verify CLI and Rune parity, disconnect survival and secure reopen
- [ ] N1.4 · blocked · Qualify locked-start behavior and consented reauthentication without reset

### R1 · Rune shell · unverified

- [ ] R1.1 · unverified · Qualify a shared pinned native revision and locked build graph
- [ ] R1.2 · blocked · Render onboarding, refusal, resume and genuine UI handoff states
- [ ] R1.3 · blocked · Bind main window, tray and diagnostics to independent readiness facts
- [ ] R1.4 · blocked · Implement restart-aware settings and accessible keyboard navigation
- [ ] R1.5 · blocked · Exercise scripted trees, screenshots and interaction failures
- [ ] R1.6 · blocked · Visually inspect packaged mixed-DPI, accessibility and GPU fallback

### M1 · Messaging contract · blocked

- [ ] M1.1 · blocked · Approve imsg release signer, source mapping and guest payload
- [ ] M1.2 · blocked · Negotiate status and read permission without conversation probes
- [ ] M1.3 · blocked · Verify scoped chats, history, group routing and reaction capability
- [ ] M1.4 · blocked · Journal sends and prove no retransmission on unknown outcomes
- [ ] M1.5 · blocked · Reconcile subscriptions, overflow, mutations and database epochs
- [ ] M1.6 · blocked · Stage attachments both ways with quotas, hash checks and expiry
- [ ] M1.7 · blocked · Verify consented end-to-end send, receive and recipient confirmation

### C1 · Developer access · unverified

- [ ] C1.1 · unverified · Freeze management CLI, exit semantics and JSON schemas
- [ ] C1.2 · blocked · Compare shim output, stderr, exit and interrupt behavior to the pin
- [ ] C1.3 · blocked · Exercise persistent RPC, backpressure and revoked clients
- [ ] C1.4 · blocked · Validate OpenClaw and Hermes separately with synthetic fixtures
- [ ] C1.5 · blocked · Test opted-in real integrations without shared global credentials

### F1 · Reliability and privacy · blocked

- [ ] F1.1 · blocked · Test reboot gaps, hangs and bounded crash recovery
- [ ] F1.2 · blocked · Reconcile clock, sleep, network changes and authentication loss
- [ ] F1.3 · blocked · Exercise corruption, disk faults and reversible update interruptions
- [ ] F1.4 · blocked · Prove diagnostic redaction, malicious path denial and safe export
- [ ] F1.5 · blocked · Verify multi-user boundaries and explicit uninstall retention choices

### T1 · Qualification · blocked

- [ ] T1.1 · blocked · Record matched baselines and compare memory tiers under load
- [ ] T1.2 · blocked · Measure first run, cold start, idle, input and transfer latency
- [ ] T1.3 · blocked · Run extended soak, sleep cycles and event accounting
- [ ] T1.4 · blocked · Observe unassisted fresh users on each candidate package
- [ ] T1.5 · blocked · Publish only passing platform cells and explicit exclusions

### D1 · Distribution · unverified

- [ ] D1.1 · blocked · Review component licenses, corresponding source, SBOM and signatures
- [ ] D1.2 · blocked · Validate Linux packages, update rollback and full removal
- [ ] D1.3 · blocked · Validate Windows installer, update rollback and full removal
- [ ] D1.4 · unverified · Test private reporting, branch protection and public-history scan
- [x] D1.5 · done · Obtain explicit publication approval and verify public content and CI
- [ ] D1.6 · blocked · Approve release candidate and verify signed assets from clean machines

### A1 · FaceTime Audio to your agents · deferred

- [ ] A1.1 · deferred · Verify a supported FaceTime Audio endpoint and two-way media entitlement
- [ ] A1.2 · deferred · Map an incoming call to a chosen local agent with caller consent and disclosure
- [ ] A1.3 · deferred · Prove full-duplex voice, interruption, mute and hang-up with synthetic audio
- [ ] A1.4 · deferred · Test denial, wrong-agent isolation, dropped calls and zero retained audio
- [ ] A1.5 · deferred · Verify an approved real FaceTime Audio call independently of ordinary VoIP

### X1 · Later scope · deferred

- [ ] X1.1 · deferred · Qualify additional Linux families and architectures
- [ ] X1.2 · deferred · Consider a separate consumer conversation UI
- [ ] X1.3 · deferred · Evaluate new upstream capabilities only under intact security

## Progress

- 2026-12-19 · P0.1 — Claimed the clean planning repository and contributor checks.
- 2026-12-19 · P0.2 — Reviewed the reference and source snapshots against license and messaging boundaries.
- 2026-12-19 · P0.1 — Completed local progress controls and recorded the candidate dependency lock.
- 2026-12-19 · P0.3 — Engineering plan and source review claimed.
- 2026-12-19 · P0.4 — UI state studies claimed.
- 2026-12-19 · P0.5 — Review packet and evidence checks claimed.
- 2026-12-19 · P0.3 — Added headless operation, detection and FaceTime Audio research gates.
- 2026-12-19 · P0.3 — Documented the platform gates, setup evidence, recovery, sourcing and qualification protocol.
- 2026-12-19 · P0.4 — Rendered and inspected light and dark studies, including denial and interruption.
- 2026-12-19 · P0.5 — Verified PDF, roadmap and source parity, including A1.1–A1.5 for FaceTime Audio to personal agents. Remote checks await publication approval.
- 2026-12-19 · G1.6 — Approved public planning and isolated non-Apple work. Keep the no-Mac goal; do not ship an Apple provisioning path.
- 2026-12-19 · P0.6 — Claimed the source preview, host probe, isolated Linux experiment and independent review.
- 2026-12-19 · P0.6 — Verified the public planning tree and tightened progress checks.
- 2026-12-19 · E1.4 — Corrected the shutdown fault test to prove request receipt before the timeout.
- 2026-12-19 · C1.1 — Integrated the read-only status and doctor commands with a strict argument allowlist.
- 2026-12-19 · S1.1 — Made evidence private and bounded reads by observation, expiry and session.
- 2026-12-19 · R1.1 — Built the native Rune diagnostics with a separate QA feature and no default UI dependency.
- 2026-12-19 · D1.5 — Prepared a sanitized source candidate and retained independent review before push.
- 2026-12-19 · E1.2 — Recorded Linux display continuity and kept the full lifecycle gate open.
- 2026-12-19 · D1.5 — Published the independently reviewed diagnostic source and verified the public tree and all three hosted jobs.
- 2026-12-19 · D1.4 — Claimed repository enforcement and private reporting checks.
- 2026-12-19 · D1.4 — Enabled private security reporting and required all three checks on main, including for administrators.
- 2026-12-22 · B2.1 — Claimed the multi-host, multi-guest redesign and comparison with existing tools.
