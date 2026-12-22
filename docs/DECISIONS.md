# Decisions | Machines first · December 22, 2026

| ID | Decision | Revisit on |
|---|---|---|
| D07 | Host, guest, recipe, access and optional services are separate dimensions. Linux delivery is independent of Apple rights. | Require a working per-cell test before promoting support. |
| D08 | Benchmark Nido first, use one engine per qualified path and keep Rune native. | A measured gap with a reproducible failing case. |
| D09 | Local stdio MCP delegates to the same service as the CLI. Guest SSH is optional per machine and mandatory for the initial agent workspace. | An alternate channel proves equivalent identity, revocation and OS coverage. |
| D10 | Small Linux is headless; Mint is a separate desktop recipe. Disks are finite and budgeted. | Measurements on a named image justify another preset. |
| D11 | macOS host support is a core target. macOS guest creation, Messages and physical Mac pairing are separate decisions. | Exact license scope, hardware and session evidence. |

The earlier Apple-specific decisions below apply to the **optional Apple integration**. Native Rune and MIT remain project-wide choices. D01 does not block general Linux or Windows provisioning. D02 concerns a remote physical messaging endpoint, not the local macOS app. No-Mac service access remains unresolved.

# The distribution boundary

US planning assessment, December 19, 2026. Review the actual terms accepted for the version, territory, acquisition and intended use with counsel. This is a release recommendation, not a legal opinion.

## Which permission is missing?

The Sonoma, Tahoe and macOS 27 English agreements distinguish a preinstalled grant (§2A) from the applicable §2B(iii) virtual instance grant. The latter permits up to two additional instances on an owned or controlled Apple-branded computer already running the licensed software, for development, development testing, macOS Server or personal noncommercial use. §2J separately restricts non-Apple installation, use and enablement. §2D system requirements still apply. Recheck any express written authorization against **all** applicable clauses.[1][2][3]

| Candidate route | Release decision and reason |
|---|---|
| Windows or Linux on an ordinary PC | **Blocked.** Personal media, free source, an external script or hiding setup does not supply authority to enable this use. Do not build or ship that path without a new basis. |
| Linux or Windows booted on Apple hardware | Not enough by itself: the already-running software condition still matters. Do not infer permission from the case badge. |
| User-controlled Mac running macOS, no VM | Separate scope choice. Removes the guest distribution problem, not service, automation or consent review. Requires an available Mac; it misses the original audience. |
| Apple silicon Mac with a new guest | Conditional evaluation only. Audit purpose, access and relay use first. Apple documents iCloud in qualifying new VMs, not universal iMessage activation.[4] |
| Leased Mac or pooled cloud bridge | Reject as baseline. §2B limits relay, time sharing and similar services. §3 is a restricted developer-services arrangement with notice, control and duration conditions, not a consumer relay grant.[3] |

**Ask counsel specifically** whether a single owner's local forwarding is a restricted relay, whether §2I remote desktop limits apply to this viewer, and how service restrictions apply to agent-triggered actions. Keep publication of tools designed to enable restricted uses on hold; a general status UI or inert lifecycle fixture is a different deliverable.

# Identity, consent and decisions

## A usable account is not a boot property

Apple describes iCloud support for macOS 15 or later on Apple silicon using Virtualization with a qualifying fresh image and host-derived identity. An upgraded older VM does not acquire that capability. Moving hosts or running a second clone may cause identity changes and reauthentication. This material is not an entitlement for KVM or WHPX, and it does not establish iMessage availability.[4][36]

Apple's Messages instructions require account sign-in. Activation can fail despite a valid login; check service health, time and network separately. Optional cloud history synchronization is not proof that a new message can be sent or received. Review the separate iCloud terms on device requirements, automated access and interference; do not treat them as an affirmative iMessage API license or assume every local automation call is cloud scraping.[31][5][6]

## Decision register

| ID | Recommendation | Reopen when |
|---|---|---|
| D01 | Preserve the original goal and refuse unsupported provisioning before download. | Written authority covering platform, use, distribution and service operation has been independently reviewed. |
| D02 | Do not adopt a physical Mac edition by default. | Owner accepts the hardware tradeoff and approves an opt-in pairing study. |
| D03 | Keep native Rust Rune, upstream imsg and a replaceable runtime boundary. | Exact pins fail qualifying tests. Escalate; no UI substitution. |
| D04 | Start the user service at sign-in. No automatic host or guest login. | A secure locked-start path with available keys and a usable Messages session is demonstrated. |
| D05 | Use MIT for original work and separately licensed external tools. | Distribution changes to include binaries, libraries or firmware. |
| D06 | Keep advanced private messaging hooks off. | Upstream provides a supported, narrowly authorized path with intact protections. |

If D01 stays blocked and D02 is declined, retain the independent runtime research and stop before an Apple-specific product. A partner grant or a supported Apple interface could change that decision. No party has been contacted.
