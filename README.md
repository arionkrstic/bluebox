# Bluebox

**A small, local-first iMessage utility for Linux and Windows.** The goal is to sign in through macOS once, close the window and keep messaging. One managed runtime, not a general VM manager. No Bluebox account or AI subscription required.

**Source preview only.** The native Rune window now has Display, Info, Settings and Agents. Info reads supported local resource counters; the CLI still reports the same host and setup diagnostics. No installer, guest provisioning, message access, MCP server or calling yet. The proposed no-Mac route is [blocked by the standard terms we reviewed](docs/DECISIONS.md). No Apple software is included.

![Earlier compact Rune preview on Linux, light and dark](evidence/motion.png)

[Plan](docs/PLAN.md) · [Alternatives](docs/COMPARISON.md) · [Host and version checks](docs/PLATFORMS.md) · [Agent setup](docs/AGENT-ACCESS.md) · [Live roadmap](#live-roadmap)

## Design goals

- **iMessage first.** Check monitoring, sending and permissions separately. Keep the VM out of the way.
- **3 GiB by default.** Offer 2 GiB for messages only and a warning below it. These are guest targets, not measured total system costs.
- **Personal agents.** Let an approved agent guide setup with local MCP, never a shell or Apple credentials.
- **[FaceTime Audio and Video](docs/CALLS.md).** Talk to an agent and optionally show it something. Camera off means no new video to the model. A supported FaceTime media path is not established.

**[Native integration and test evidence](evidence/NATIVE-INTEGRATION.md)** · The [resource study](docs/Bluebox-Resources.html) is the visual reference, not an embedded browser. Its sample history and guest illustration never enter the executable.

## Try the preview

From a source checkout with a current Rust toolchain and Git (tested on Linux x86-64):

```sh
cargo run --locked -- doctor
cargo run --locked -- status --json
cargo run --locked -- setup-status --json
cargo run --locked --features ui --bin bluebox-ui
```

The CLI has no third-party runtime dependency. Cargo may fetch the locked optional Rune source. The first UI build compiles Rune. No command starts a guest, opens Messages or needs elevated privileges.

| Query | Meaning |
|---|---|
| `bluebox doctor [--json]` | Can this process open the Linux KVM device? This does not test acceleration. Other platforms report `unsupported` for this probe. |
| `bluebox status [--json]` | Reports the limits of this build: runtime `unavailable`, messaging `unknown`. Not a scan for personal VMs. |
| `bluebox setup-status [--json]` | Always reports `blocked` and `stop` in this build. No probe, download or guest access. |

In the app, **Info** shows Linux window-process and host measurements when available. CPU, disk and network rates need two suitable observations. Unknown is not zero. Choose a graph to inspect recent seconds or minute summaries; Escape returns to its card. Sampling pauses when Rune reports the window hidden or Info is not selected. Repeated refreshes wait for a full measurement interval. A backward system-clock change starts a fresh history window. History is session-only. Windows resource collectors are not implemented.

**Display** has no connected guest or pixels. **Settings** can save local appearance and an optional resource/port proposal; saving neither applies settings to a runtime nor binds ports. **Agents** lets you review separate in-memory permission drafts. No draft links a client or grants access. An unsupported or externally changed settings file is preserved. If another Bluebox window saves first, reopen before applying your change.

JSON version 1; exit 0 means the query ran, not that messaging works. Unknown commands exit 2 without repeating arguments. [Motion and setup checks](evidence/MOTION.md) · [Host validation](evidence/HOST.md) · [Disposable Linux experiment](evidence/LAB.md)

[Architecture](docs/ARCHITECTURE.md) · [Setup](docs/INSTALLATION.md) · [Storage](docs/STORAGE.md) · [Design](docs/DESIGN.md) · [Testing](docs/TESTING.md) · [Delivery order](ROADMAP.md) · [Sources](docs/SOURCES.md)

[Contribute](CONTRIBUTING.md) · [Security](SECURITY.md) · [Work board](agents/BOARD.md) · [Notices](THIRD_PARTY_NOTICES.md) · [MIT](LICENSE)

## Live roadmap

Only this checklist owns status. **Done** means the named evidence exists, **active** means claimed, **ready** needs no technical prerequisite, **blocked** needs a dependency or approval, **unverified** awaits proof, **deferred** is deliberately outside the first release. Readiness never grants permission to run tests.

### Q3 · Communications refocus · done

- [x] Q3.1 · done · Refocus the plan on one communications runtime, call targets and compact status design
- [x] Q3.2 · done · Replace diagnostic cards with compact native Rune status and verify light and dark
- [x] Q3.3 · done · Animate native controls and disclosure, verify settling and reduced motion
- [x] Q3.4 · done · Explore a full desktop window, tab navigation and quick status in an offline design study
- [x] Q3.5 · done · Verify the four-tab workspace study, viewer teardown and sample resource graphs
- [x] Q3.6 · done · Draw and check two cube lettering studies
- [x] Q3.7 · done · Verify a resource-first Info tab and box logo studies; integrate the offline native desktop slice

### G1 · Apple permissions and project clearance · blocked

- [x] G1.1 · done · Review no-Mac grant requirements with the owner
- [ ] G1.2 · blocked · Obtain a written basis covering distribution and enabling non-Apple use
- [ ] G1.3 · blocked · Resolve service automation, remote display and relay interpretation
- [ ] G1.4 · blocked · Approve or decline a separate physical Mac option explicitly
- [ ] G1.5 · unverified · Clear name, trademarks and public-source scope before publication
- [x] G1.6 · done · Approve original study and its limited experiment boundaries

### J3 · Agent-guided setup without a shell · ready

- [ ] J3.1 · ready · Freeze discovery, checkpoint and next-action schemas; run two offline clients
- [ ] J3.2 · blocked · Enforce identity, narrow grants, explicit local consent and live revocation
- [ ] J3.3 · blocked · Reconcile replay, cancellation, epoch changes and interrupted setup
- [ ] J3.4 · blocked · Pause at sign-in, permissions or ineligible host without capturing private input
- [ ] J3.5 · blocked · Prove scoped runtime management cannot interrupt an active call silently
- [ ] J3.6 · blocked · Qualify Hermes and OpenClaw against the local MCP guide independently

### K2 · Compatibility and firmware guidance · ready

- [ ] K2.1 · ready · Define stable reason codes, evidence age and restart-aware remediation fixtures
- [ ] K2.2 · ready · Separate VT-x or SVM disabled from unsupported CPU, policy and nested hosts
- [ ] K2.3 · blocked · Distinguish KVM device, permission, API and actual acceleration failures
- [ ] K2.4 · blocked · Check WHPX feature, hypervisor, SLAT and reboot state without false BIOS advice
- [ ] K2.5 · deferred · Retired: check Mac architecture, entitlement, framework and restore compatibility
- [ ] K2.6 · blocked · Resume after a confirmed change without silently switching to software emulation

### H1 · Host core · ready

- [ ] H1.1 · ready · Define versioned service actions, events and error envelopes
- [ ] H1.2 · blocked · Enforce one owner, generation checks and stale process rejection
- [ ] H1.3 · blocked · Separate saved, applied and guest-confirmed settings
- [ ] H1.4 · blocked · Validate atomic config recovery and interrupted migrations
- [ ] H1.5 · blocked · Enforce local peer identity, per-client scopes and revocation
- [ ] H1.6 · blocked · Protect secrets and reject unauthenticated management access

### E1 · Viewer and ownership experiment · unverified

- [x] E1.1 · done · Freeze a disposable non-Apple guest fixture and emulator hashes
- [ ] E1.2 · unverified · Test KVM control, heartbeat and viewer separation
- [ ] E1.3 · blocked · Test WHPX control, heartbeat and viewer separation independently
- [x] E1.4 · done · Inject a missing shutdown acknowledgment and prove bounded recovery
- [ ] E1.5 · blocked · Verify a single lifecycle owner per host without a general VM manager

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

### N1 · Headless Linux and temporary display · blocked

- [ ] N1.1 · blocked · Prove service-only boot with no graphical host or continuous rendering
- [ ] N1.2 · blocked · Validate private display lease, peer binding, expiry and revocation
- [ ] N1.3 · blocked · Verify CLI and Rune parity, disconnect survival and secure reopen
- [ ] N1.4 · blocked · Qualify locked-start behavior and consented reauthentication without reset

### V1 · One eligible macOS runtime · blocked

- [ ] V1.1 · blocked · Approve exact host, OS, media, purpose and firmware matrix
- [ ] V1.2 · blocked · Verify provenance and resumable download journal
- [ ] V1.3 · blocked · Measure sparse growth, capacity preflight and out-of-space behavior
- [ ] V1.4 · blocked · Prove trusted display attach, input release and detach
- [ ] V1.5 · blocked · Pair helper without manual SSH or a reusable enrollment secret
- [ ] V1.6 · blocked · Prove console-session startup, permissions and revocation
- [ ] V1.7 · blocked · Separate account activation, cloud sync and actual service readiness

### P3 · Memory and macOS choice · ready

- [ ] P3.1 · ready · Specify 3 GiB default, 2 GiB messaging, custom warnings and safe restoration fixtures
- [ ] P3.2 · blocked · Validate headroom, lower settings and restart readback for each build
- [ ] P3.3 · blocked · Measure detached CPU, swap, audio, display and transfers across RAM tiers
- [ ] P3.4 · blocked · Publish measured build comparison with native versus agent capability evidence
- [ ] P3.5 · blocked · Verify offline disk move, release migration, rollback and reauthorization

### R1 · Rune shell · unverified

- [ ] R1.1 · unverified · Qualify a shared pinned native revision and locked build graph
- [ ] R1.2 · blocked · Render onboarding, refusal, resume and genuine UI handoff states
- [ ] R1.3 · blocked · Bind main window, tray and diagnostics to independent readiness facts
- [ ] R1.4 · blocked · Implement restart-aware settings and accessible keyboard navigation
- [ ] R1.5 · blocked · Exercise scripted trees, screenshots and interaction failures
- [ ] R1.6 · blocked · Visually inspect packaged mixed-DPI, accessibility and GPU fallback

### S1 · Readiness and Messages checks · unverified

- [ ] S1.1 · unverified · Define capability evidence, expiry, five states and invalidation dependencies
- [ ] S1.2 · blocked · Prove boot, session, helper and transport checks independently
- [ ] S1.3 · blocked · Validate Messages launch versus account and activation evidence per OS
- [ ] S1.4 · blocked · Test effective file access and sender-specific Apple Events grants
- [ ] S1.5 · blocked · Verify watch, read and send independently with no unsolicited traffic
- [ ] S1.6 · blocked · Advance automatically on fresh evidence and reopen only the failed step
- [ ] S1.7 · blocked · Reject visual automation and timer-based completion in every setup path

### M1 · Messaging contract · blocked

- [ ] M1.1 · blocked · Approve imsg release signer, source mapping and guest payload
- [ ] M1.2 · blocked · Negotiate status and read permission without conversation probes
- [ ] M1.3 · blocked · Verify scoped chats, history, group routing and reaction capability
- [ ] M1.4 · blocked · Journal sends and prove no retransmission on unknown outcomes
- [ ] M1.5 · blocked · Reconcile subscriptions, overflow, mutations and database epochs
- [ ] M1.6 · blocked · Stage attachments both ways with quotas, hash checks and expiry
- [ ] M1.7 · blocked · Verify consented end-to-end send, receive and recipient confirmation

### C1 · CLI and messaging compatibility · unverified

- [ ] C1.1 · unverified · Freeze single-runtime management CLI, exit semantics and JSON schemas
- [ ] C1.2 · blocked · Compare shim output, stderr, exit and interrupt behavior to the pin
- [ ] C1.3 · blocked · Exercise persistent RPC, backpressure and revoked clients
- [ ] C1.4 · blocked · Validate OpenClaw and Hermes separately with synthetic fixtures
- [ ] C1.5 · blocked · Test opted-in real integrations without shared global credentials

### A1 · FaceTime Audio to a personal agent · ready

- [ ] A1.1 · ready · Verify a supported FaceTime Audio endpoint and two-way media entitlement
- [ ] A1.2 · blocked · Map an incoming call to a chosen local agent with caller consent and disclosure
- [ ] A1.3 · ready · Prove full-duplex voice, interruption, mute and hang-up with synthetic audio
- [ ] A1.4 · blocked · Test denial, wrong-agent isolation, dropped calls and zero retained audio
- [ ] A1.5 · blocked · Verify an approved real FaceTime Audio call independently of ordinary VoIP

### A3 · FaceTime Video and model handoff · ready

- [ ] A3.1 · ready · Establish a permitted camera track and authoritative remote state signal
- [ ] A3.2 · blocked · Validate an opt-in GPT-Live-1.2 audio session with inactive video negotiation
- [ ] A3.3 · blocked · Test audio continuity, zero video egress while off and fresh consent on reconnect
- [ ] A3.4 · blocked · Prove call-bound routing, context reset, tool isolation and teardown on revocation
- [ ] A3.5 · blocked · Measure bridge latency, interruptions and provider usage by modality
- [ ] A3.6 · blocked · Verify an approved live camera call on each exact supported combination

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

### X1 · Later scope · deferred

- [ ] X1.1 · deferred · Qualify additional Linux families and architectures
- [ ] X1.2 · deferred · Consider a separate consumer conversation UI
- [ ] X1.3 · deferred · Evaluate new upstream capabilities only under intact security

### P0 · Original messaging study · done

- [x] P0.1 · done · Establish an independent tree, policy, checks and notices
- [x] P0.2 · done · Inspect reference boundaries, primary sources and dependency candidates
- [x] P0.3 · done · Write engineering decisions, release gates and experiment protocol
- [x] P0.4 · done · Draw and inspect compact light and dark state studies
- [x] P0.5 · done · Validate review packet, citations and checklist parity
- [x] P0.6 · done · Exercise the progress workflow on GitHub after push approval

<details>
<summary>Retired VM-manager work · historical IDs only, not planned</summary>

### B2 · Retired: Reuse before building · deferred

- [x] B2.1 · done · Replan local machines, host support and delegated access
- [ ] B2.2 · deferred · Benchmark pinned Nido against direct QEMU with the same approved Linux fixture
- [ ] B2.3 · deferred · Compare App Sandbox setup and recovery on a supported host
- [ ] B2.4 · deferred · Record integration, upstream contribution or stop decision and measured costs

### P2 · Retired: Storage pools and resource limits · deferred

- [ ] P2.1 · deferred · Model volume identity, disk cap, real allocation, free space and reserve
- [ ] P2.2 · deferred · Admit concurrent RAM, vCPU, disk and retained-machine reservations atomically
- [ ] P2.3 · deferred · Prove sparse growth, quota enforcement and read-only shared base accounting
- [ ] P2.4 · deferred · Reject a missing or replaced volume without creating a fallback on another drive
- [ ] P2.5 · deferred · Verify offline move, interrupted copy, disk growth and recovery on SSD and HDD
- [ ] P2.6 · deferred · Validate retention, export, explicit erase and safe shared-cache removal

### U2 · Retired: Guest profiles and setup · deferred

- [ ] U2.1 · deferred · Define versioned recipe data, supported architectures, media provenance and rights
- [ ] U2.2 · deferred · Verify signed downloads, resume, cancellation and reboot checkpoints
- [ ] U2.3 · deferred · Provision Debian cloud with unique seed, SSH identity and installed reboot
- [ ] U2.4 · deferred · Compare 1 GiB and 2 GiB Linux under update and agent workload
- [ ] U2.5 · deferred · Qualify Mint Xfce desktop installer and SSH opt-in independently of cloud-init
- [ ] U2.6 · deferred · Prove Windows 11 license, media, UEFI, persistent TPM, drivers and installed boot
- [ ] U2.7 · deferred · Pair a standard Windows OpenSSH account and verify it after reboot
- [ ] U2.8 · deferred · Validate an eligible Apple restore, persistent platform state and Remote Login choice
- [ ] U2.9 · deferred · Prove adding another Linux recipe without changing the core service

### J2 · Retired: Agent-created machines over MCP and SSH · deferred

- [ ] J2.1 · deferred · Specify local stdio tools, structured errors and per-client capability fixtures
- [ ] J2.2 · deferred · Bind a time-limited grant to exact templates, budgets, network and retention
- [ ] J2.3 · deferred · Make create idempotent through collisions, cancellation and service crashes
- [ ] J2.4 · deferred · Enroll unique guest keys; reject wrong host, stale epoch and cloned identity
- [ ] J2.5 · deferred · Verify bounded non-admin commands, output truncation and uncertain execution
- [ ] J2.6 · deferred · Stage file transfers with directional grants, safe paths and byte limits
- [ ] J2.7 · deferred · Reject cross-agent enumeration, host access and policy escalation
- [ ] J2.8 · deferred · Exercise expiry, live revocation, release and retained disk accounting
- [ ] J2.9 · deferred · Verify two real MCP clients against one local service without shared credentials

### Z2 · Retired: Multi-machine experience · deferred

- [ ] Z2.1 · deferred · Specify the picker, resource summary, access consent and blocked states
- [ ] Z2.2 · deferred · Render native machine list with explicit target and per-machine controls
- [ ] Z2.3 · deferred · Test two simultaneous guests, independent viewers, stop and failure isolation
- [ ] Z2.4 · deferred · Match CLI, tray and Rune actions without implicit mutation targets
- [ ] Z2.5 · deferred · Verify screen readers, keyboard, scaling and restart recovery on all three hosts

### Y2 · Retired: macOS host · deferred

- [ ] Y2.1 · deferred · Define Apple silicon build, entitlement and signed helper checks
- [ ] Y2.2 · deferred · Prove native arm64 Linux boot, authenticated SSH and independent viewer on Mac
- [ ] Y2.3 · deferred · Verify Keychain, owner isolation, login session, menu bar and wake recovery
- [ ] Y2.4 · deferred · Test notarized installation, update, rollback and uninstall on a clean Mac

</details>

## Progress

- 2026-12-23 · Q3.7 — Release the reviewed offline integration to the return branch after the owner approved account attribution. No change to application code or test fixtures since review.

- 2026-12-23 · Q3.7 — Independently rechecked the native integration: 45 locked Linux tests, 71 with UI, Linux native link and Windows MSVC cross-type check. [Scope and evidence](evidence/NATIVE-INTEGRATION.md).

- 2026-12-23 · Q3.7 — Apply the independent-review corrections for settings conflicts, chart sampling and unsupported platforms; final verification pending.

- 2026-12-23 · Q3.7 — Wire four native panes to real offline application facts, local settings and bounded observations; independent acceptance pending.

- 2026-12-23 · Q3.7 — Locked Linux baseline passed: 13 CLI/library and 19 UI-feature tests; native integration in progress.

- 2026-12-23 · Q3.7 — Claim the isolated native resource and settings integration; guest and communications gates remain blocked.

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
- 2026-12-22 · B2.1 — Reframed Bluebox around personal and agent VMs, with firmware guidance, storage budgets and an engine comparison before implementation.
- 2026-12-22 · Q3.1 — Claimed a communications-only plan and archived the prior UI baseline.
- 2026-12-22 · Q3.1 — Closed C01–C03 design reads; claimed the compact native preview under Q3.2.
- 2026-12-22 · Q3.1 — Replaced the VM-manager plan with one iMessage runtime, independent call gates, resource choices and guided agent setup.
- 2026-12-22 · Q3.2 — Prepared a compact Rune source preview with separate iMessage and FaceTime labels, preserving the previous window.
- 2026-12-22 · Q3.3 — Claimed finite native motion and reduced-motion checks.
- 2026-12-22 · J3.1 — Claimed read-only setup discovery and offline client tests.
- 2026-12-22 · Q3.3 — Added hover and press feedback, turning icons and a short details reveal. Verified settling and reduced motion on Linux.
- 2026-12-22 · J3.1 — Added read-only setup discovery and a synthetic replay test. Authenticated clients and durable checkpoints remain open.
- 2026-12-22 · Q3.4 — Claimed a desktop window design study independent of the compact native build.
- 2026-12-22 · Q3.4 — Added a [full-window study](docs/Bluebox-Window.html) with an illustrated display. The Rune build is unchanged.
- 2026-12-22 · Q3.5 — Claimed a display-first workspace study with four tabs and alternate marks.
- 2026-12-23 · Q3.5 — Verified [four-tab interactions](evidence/WORKSPACE.md), illustrated display teardown, sample charts and four logo options. No native changes.
- 2026-12-23 · Q3.6 — Claimed a three-face cube lettering study.
- 2026-12-23 · Q3.6 — Added [Folded B](docs/marks/Folded-B.svg) and [Double B](docs/marks/Double-B.svg) as standalone logo candidates.
- 2026-12-23 · Q3.7 — Claimed a standalone monitor and box mark study.
- 2026-12-23 · Q3.7 — Verified [paired resource history](evidence/RESOURCES.md), spike navigation and six box studies using illustrative data.
