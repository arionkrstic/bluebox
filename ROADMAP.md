# Delivery order | One complete path before more combinations

Use the [README](README.md#live-roadmap) for current status. This is the dependency and acceptance guide. No roadmap item grants access to a host, guest, account or license.

| Order | Depends on | Exit evidence |
|---|---|---|
| 1 · Reuse decision (B2, E1) | Existing P0 research and Linux lab evidence | Run [the comparison](docs/TESTING.md) on a disposable Linux host. Record the smallest path that passes, or stop and propose an upstream fix. E1.5 decides per platform. No second permanent backend by default. |
| 2 · Preflight and ownership (K2, H1, L1, S1) | Schemas and negative fixtures can start now. Live owner uses the selected engine. | A real service reports exact blockers, persists operation identity and survives window loss or a conflicting launch without duplicating a writer. |
| 3 · First working machine (P2, U2, N1, R1, C1) | Linux acceleration, pool reservations and owner | An ordinary user can create, reopen, stop and remove one headless Linux machine without terminal steps. GUI and CLI agree after failure and restart. |
| 4 · Agent workspace (J2) | Trusted SSH bootstrap, identity and budget policy | A preapproved agent creates its own machine through MCP, runs a bounded task and releases it. Another agent cannot discover it; revocation works live. |
| 5 · Expansion (W1, Y2, U2, Z2) | Reuse the same contracts and fixtures, not Linux assumptions | Qualify Linux guests independently on Windows and Mac. In parallel validate Mint and Windows desktops on eligible hosts. Mac restore needs the separate G1 review. Publish each exact matrix cell separately. |
| 6 · Release per cell (F1, T1, D1) | Applicable functional, license and package gates | Repeat clean install, failure, update, removal and novice tests. Publish only tested capabilities. A failed optional integration does not block unrelated releases. |

## What is independent

- K2 diagnostics, H1 operation schemas and native host packaging investigations can proceed without a real guest. J2 policy fixtures can precede SSH; they cannot prove SSH. Windows and Mac may run in parallel when hardware is available.
- S1.1, S1.2 and S1.6–7 apply generally. S1.3–5 and C1.2–5 are service-specific where they refer to Messages. C1.1 preserves the old read-only syntax while adding explicit machine selection.
- G1.2–4 are specific to restricted Apple routes. V1 and M1 require a permitted endpoint, independent session and permission proof, and separate test consent. G1.5 and ordinary license review still apply to distribution. The earlier G1.6 approval is not blanket authorization for new experiments.
- P0 and earlier evidence remain historical. X1 is later scope. The [machine access contract](docs/AGENT-ACCESS.md) is separate from the [messaging contract](docs/MESSAGING.md).

## FaceTime Audio to your agents · A1

The intended experience is a real FaceTime Audio call to a selected personal agent, with two-way speech, interruption, mute and hang-up. Keep this independent of the messaging release. CallKit integrates an app’s own VoIP service; it does not establish a FaceTime media endpoint. The reviewed Live Assistance provision is for invited accessibility services, not general agent calls.[49][50]

First establish a permitted call-control and duplex audio interface. If none qualifies, leave the feature blocked. No silent answering, simulated UI, call recording or relabeling another voice service as FaceTime. Require explicit caller awareness, per-agent isolation, visible mic state, revocation and separate consent for a real test. X1 stays outside this release.
