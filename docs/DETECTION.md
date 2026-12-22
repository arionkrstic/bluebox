# Machine readiness precedes optional services

Read [host evidence](PLATFORMS.md) before downloading. Machine facts are keyed by ID, driver epoch and boot identity. Require live process and control handshake for **Running**; a new guest boot signal for **Booted**; interactive session proof for **Desktop ready**; pinned identity and a fresh command for **SSH ready**; an active scoped grant as well for **Agent ready**. These branches are independent. Revoke affects access immediately, not desktop state. A viewer is never a probe for account activation.

On conflict or sleep, invalidate dependent facts, request a fresh snapshot and show the affected action only. Reuse the preview's evidence type, not a second status tree per OS. The rest of this document specifies **optional Messages enrollment**, not ordinary VM setup.

# Onboarding | Advance on evidence

One reducer consumes versioned observations from the runtime and the helper. Store the observation, source, endpoint epoch, expiry and next safe action. A signal wakes the reducer; only a fresh postcondition advances it. Host and guest interfaces below are research candidates, not tested capabilities.

```text
Get Started → rights + host checks → verified staging
       fail ↳ explain unsupported       ↳ resume journal
                         ↓
        boot identity → console session → paired helper
                         ↓
           pre-open Messages via native workspace
                         ↓
           genuine sign-in · human input only
                         ↓
         check independent grants and activation
        ↙                    ↓                   ↘
 denied → guide      unknown → limited       confirmed
        ↖ re-probe      ↑                        ↓
                   missing proof ← DB + RPC + watch
                                                 ↓
                            detach setup viewer → tray
```

**No sign-in completion checkbox.** If a qualified account signal is unavailable, allow independent permission setup and monitoring without declaring activation. Show “Monitoring on · activation unverified”. The user can close the viewer normally; closing is not a claim. An ordinary user-authorized event can later update the matching capability without repeating onboarding. Do not keep a viewer open just to wait for a message.

## Trigger policy

Listen to QMP events, helper channel changes, workspace launch or termination, session activation, changes in RPC health and explicit grant results. Observe first and then reconcile a snapshot to close subscription races. If no reliable change event exists, probe after focus returns and try at 1, 2, 4, 8 and 15 seconds with a 30-second elapsed cap. Cancel on a new epoch. Then stop probing until a relevant event or user-initiated reopen. A timer is never evidence of success.

No coordinates, synthetic input, tab sequences, OCR, screenshots, visual classification, AI control, fixed geometry, translated labels or timer-based advancement. Only the person drives macOS. Automated tests control synthetic Bluebox states, not the Apple interface.

# Detection matrix | Runtime and session

**Reading key.** Public = documented platform or upstream surface; own = proposed Bluebox protocol; conditional = behavior must be qualified for a given OS, launch identity or build. No cell below asserts cross-version testing. All guest rows require separate test records on macOS 14, 15, 26 and 27 where eligible and supported by the selected pin.

| Capability / authoritative signal | Interface, support and privilege | False result, recovery and user action |
|---|---|---|
| Virtualization available | KVM device access and real accelerated fixture from user service; WHPX feature and launch. Public, host-specific.[7][9] | CPU flags can mislead; a seat grant may vanish. Use the actual runtime account. Guide firmware, OS consent or reboot only if needed. |
| Boot completed | Fresh guest boot identifier via authenticated startup component. Own, guest startup context. QMP only confirms execution.[8] | Old hello can survive restart; missing transport can hide a boot. Match nonce and epoch. Reconcile before restart. |
| OS session usable | Per-user launch agent handshake plus workspace session events. Public plus own; graphical user required, version test. | Login window is not an unlocked session. A logged-in but locked account may still monitor. Request unlock only for blocked interactive actions. |
| Helper alive | Signed build identity and fresh protocol heartbeat. Own, no root in ordinary use. | A live PID may hang. A sleeping host may mimic failure. Resume and renegotiate; replace only the failed helper if safe. |
| Transport available | Authenticated request/response with challenge and version. Own, enrolled peer. | Open socket can reach wrong instance. Stale key or network change may resemble outage. Reject mismatch, ask to re-pair only on confirmed identity change. |
| Dependencies installed | Verified package receipt, signature, digest and runtime capability handshake. Own plus publisher checks. | File presence hides architecture or bundle failure. Repair the affected package, not the disk; prompt on privileged install. |
| Messages launched | NSWorkspace lifecycle and NSRunningApplication.isFinishedLaunching. Public AppKit in the active user session.[40][48] | Running is not usable or signed in. A delayed launch can miss a notification. Reconcile running apps; open Messages normally if needed. |

# Detection matrix | Authentication and consent

**Key limitation:** no supported general-purpose live Apple Account or iMessage activation getter was established for this design. An app-specific iCloud result and historical chat records are not substitutes. Do not read account identifiers to guess state.[42][45]

| Capability / evidence | Interface, support and privilege | Ambiguity and next action |
|---|---|---|
| Apple Account authenticated | Genuine Apple UI is authoritative to the person. CloudKit accountStatus concerns the caller's iCloud access, with its container configuration. Do not add it as a proxy.[42] | iCloud may work without Messages or the reverse. Unknown across target versions. Open the actual sign-in interface only when needed. Never intercept credentials. |
| iMessage activated | Apple service and Messages are authoritative. No public general check verified. Treat a fresh service-specific event as evidence for that direction only.[31][45] | Old rows, synced devices or SMS can mislead. Silence is not failure. On explicit error show time/network checks and genuine reauthentication. No test send. |
| Effective Full Disk Access | Test actual required access from the shipping process via imsg database-check. Upstream, not a public grant getter. User authorizes in Privacy & Security.[17][46] | A narrower grant may suffice. Missing database, lock or wrong parent is not proof of denial. Open supported Settings location or guide by name; recheck after relaunch. |
| Automation to Messages | Public AEDeterminePermissionToAutomateTarget with prompting off, from the responsible sender to that target and event. Check usage description and applicable entitlements.[41] | Wrong process or event can lie; inactive target can fail. Only prompt on explicit enablement. Classify consent needed separately from denial; recheck after settings change. |
| Other permissions | No Accessibility or Screen Recording for host management. No Contacts by default. Optional enrichment is a separate scoped grant. Remote Login only for the SSH candidate.[17] | A denied optional grant must not block core operation. Remove feature or request only its genuine approval. Validate helper attribution after updates. |

Never query or edit TCC storage. macOS 27 documents loss of direct access; the 27.3 beta announcement describes more granular controls. Test actual operation per version rather than hardcoding pane URLs, labels or assuming a single switch.[43][44]

# Detection matrix | Messaging and recovery

| Capability / evidence | Interface, support and privilege | Ambiguity and next action |
|---|---|---|
| imsg operational | Upstream initialize and status under the signed helper. Use current methods, not just supported_methods. Guest pin and protocol specific.[18] | Child can answer in degraded mode. Filter status before export. Reopen once on child loss; pause on incompatibility. |
| Database usable | Upstream database-check with explicit approved path plus database.ready for the actual child. Metadata only, effective file permission required.[17][18] | Readable schema does not prove activation or history completeness. On missing store await Messages initialization. On lock back off; never alter the database. |
| Incoming monitoring | Authorized watch.subscribe acknowledgment, live connection and overflow handling. Upstream; access plus scoped consent.[18] | Registration does not prove new arrivals. Check failure signals, reattach and reconcile. Mark inbound proof only on an authorized fresh event. |
| Outgoing capability | Explicit send grant, qualified Automation target and allowed method. Upstream + own. Proof is per operation, never an automatic probe.[18][19] | Accepted is not delivered. A timeout can follow dispatch. Keep unknown, never replay. A person initiates every functional test. |
| Overall integration | Compute per-direction readiness from current evidence. Own, no extra privilege. Invalidate on boot, grant, dependency or account change. | Never promote unknown to green. Keep healthy functions usable; ask only for the affected consent or sign-in. |

## Runtime health transitions

```text
Stopped → Starting → Connected → Monitoring → Verified scope
               ↘          ↓           ↓            ↓
         Repair ← retry exhausted ← Degraded ← lost evidence
                                      ↓
                 Action needed ← denial / expired session
                         ↓
             Relevant event → recheck affected facts only
```

**Confirmed** needs current positive evidence. **Denied** needs an explicit refusal. **Unavailable** means absent or unsupported. **Pending** means an in-flight check or human prompt. **Unknown** includes contradictory, expired or insufficient evidence. Keep last observation time separately. Suspected expiry is not a confirmed logout. A successful recheck returns directly to the highest evidenced state.
