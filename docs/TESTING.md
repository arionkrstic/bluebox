# First experiment · Can an agent stop at the right time?

**Partial coverage.** `cargo test --locked --test checkpoint` launches the real CLI twice for discovery. The rest is a separate in-memory experiment, not a client transport. See [results and gaps](../evidence/MOTION.md). The full acceptance target follows.

Build a disposable, offline stdio client and in-memory checkpoint fixture against [the proposed contract](AGENT-ACCESS.md). No account, guest, microphone, real provider or network. Fix a fake clock and two distinct local client identities. Count every attempted download, mutation and dispatch at the receiving boundary.

1. Present an ineligible platform. Expect `platform_not_authorized`, no mutation and zero download attempts. A superficially healthy accelerator must not change the result.
2. Switch only the fixture to an eligible route. A valid grant and known generation must advance one checkpoint exactly once. Replay the request, restart the owner and submit a conflicting body. No second advance.
3. Stop at `apple_sign_in`. Reject agent confirmation. Simulate a fresh user-session event and resume only that step. A past epoch must fail. Let watch succeed while send stays unknown and calls blocked.
4. Revoke between authorization and dispatch. Require zero sends, streams closed, no caller data in status and no cross-client observation. Repeat on both host families before accepting the contract. Log only case, generation, counts and verdict.

Any unexpected action, blocked positive control or false ready label stops the experiment. This proves neither real Apple access nor a working integration. Next, repeat the owner lab below with the actual service.

# Lifecycle lab | Separate lifetimes

**Protocol and limits.** See [Linux observations](../evidence/LAB.md) for the partial exercise. Windows and clean-machine qualification are outstanding. It answers one question cheaply: can the user close every window and still have exactly one reachable runtime? This tests a genuine engineering dependency without needing macOS, a messaging account or rights to deploy an Apple guest.

## Target procedure

1. Use a clean Linux Mint x86-64 lab host with KVM available to the test user. Select a signed, redistributable minimal Linux image and a fixed QEMU package. Freeze image and executable hashes and verify provenance before starting. Use isolated SSD scratch, a disposable overlay, 2 vCPUs, 2,048 MiB, no external networking and private QMP and display endpoints. No access to a personal VM or its files.
2. Have the fixture emit a boot nonce and incrementing counter once per second on a private serial channel. Record monotonic receive time outside the GUI. Negotiate QMP capabilities, verify acceleration and record process generation, guest allocation and boot identity. Reject a simulated or software-emulated pass.
3. Collect a five-minute baseline. Attach and detach a viewer 20 times, including an abrupt viewer exit. Exit and reopen the manager. Attempt a second start while a restart is pending. Continue recording for another five minutes. Inject one delayed control reply and one broken monitor connection.
4. Request graceful shutdown and verify process exit and lock release. In a separate disposable run suppress the completion signal: require a visible unresolved state with no automatic kill, reset or second launch. Preserve aggregate results; remove only the test fixture after verifying exit.

| Pass condition | Stop or redesign if |
|---|---|
| One writer, unchanged boot nonce during detach, strictly increasing heartbeat with no gap over 3 seconds | Closing either window restarts the guest, another owner appears, or the controller mistakes an old response for current state |
| No frames requested while detached; normal shutdown within 60 seconds or explicit unresolved outcome in fault trial | Viewer stays active, a shutdown request is treated as exit or a timeout leads to force |

Repeat separately on clean Windows 11 with WHPX and independently secured endpoints. Emit a sanitized event timeline, peak memory and pass/fail per host. Even two passes prove nothing about Messages or Apple authorization.

# Resource and reliability budgets

**Provisional targets, not measurements.** Optimize at the lowest stable tier, not the lowest bootable tier. Treat installation and steady state separately. Revisit targets after first baselines, recording failed trials as well as improvements.

| Test | Proposed acceptance gate |
|---|---|
| Setup effort | No terminal, manual ports, builds or configuration edits. At least 9 of 10 new users per package complete the eligible flow without coaching. Record active time separately from transfer, installation and Apple waits. |
| Local response | Across 30 cold runs per cell: p95 tray response under 150 ms, status under 500 ms and helper ready within 120 seconds after allowed startup, excluding explicit human waits. |
| Idle footprint | After a 15-minute settle, sample every five seconds for an hour. Target headless host management under 80 MiB PSS on Linux or private working set on Windows, excluding emulator. Complete runtime under 2.75 GiB resident share at the 2 GiB tier; report swap and commit separately. |
| Idle CPU | Target manager below 1% and complete stack below 10% of one core averaged over the idle hour. Also show machine-normalized share. Measure detached and attached, never extrapolate one from the other. |
| Recovery | Resume monitoring within 30 seconds of restored reachability in 95% of 50 network interruptions; recover 25 sleep cycles. No unauthorized dispatch, hidden gap or restart loop. |
| Soak | Seven days per candidate, 30 days before stable. No crash loops or unresolved event gaps. Investigate over 10% median resident growth between comparable settled windows after day one. |

**RAM ladder.** Establish a 4 GiB control and try 3 and 2 GiB with identical workloads. Only if 2 GiB passes, try 1,792 and 1,536 MiB. Reject excessive swap churn, pressure warnings, missed events or latency above gates. Never impose a low hard limit based on RSS alone. Preserve time, push, identity and Messages services. Profile causes before touching background behavior.

**Counters.** Sample Linux cgroup current/peak, swap and process PSS. On Windows sample job membership, private commit, working set and private working set where available. Report shared uncertainty. Separately record guest pressure, disk allocation, file length and virtual limit, host free space and transfer peaks.[25][26]

# Validation matrix and evidence

## Qualify a package, not a development checkout

| Population | Required real checks |
|---|---|
| Windows 11 x64 | Clean Intel and AMD machines, WHPX present, disabled and unsupported. Reboot, logged-out start policy, fast switching, Explorer recovery, DPI and missing GPU path. |
| Mint and Ubuntu x86-64 | Intel and AMD independently. KVM accessible, seat-only and denied. Cinnamon, GNOME, X11 and Wayland including absent tray host. Add KDE, Fedora and openSUSE only with separate results. |
| Eligible macOS endpoint | Test 14, 15, 26 and 27 only under a reviewed route. Use a clean session, denied and revoked grants, localized and dark UI, locked screen, unsigned replacement, expired session and a never-activated account. |
| Headless Linux | No host display infrastructure. Drop a temporary lease during sign-in, expire it, reopen, restart the manager, simulate a locked vault and show no continuous rendering. |

**Rune.** Build with tooling only in the QA profile. Use `--snap`, `--tree` and `--script` to capture synthetic states, keyboard order, accessible names and focus repair. Test 100–200% scaling, reduced motion, high contrast, right-to-left and long text. Inspect installed native windows with assistive technology separately. Never use the testing harness to automate the macOS interface.[13]

**Messaging.** Generate 10,000 synthetic inserts with overlap, changes, out-of-order notifications, database replacement and forced overflow. Require every expected ID once in the durable view or an explicit unresolved gap that fails the run. Cut the link at each send boundary 100 times: zero retries after possible dispatch. Verify denial produces zero downstream calls. Test 1 KiB, 10 MiB and 100 MiB inert files and over-limit refusal; require digest equality, bounded buffers and no residue. These sizes are transfer tests, not Apple limits.

**Real proof requires separate consent.** On isolated accounts, confirm both ends of ten approved messages each way, existing groups, a file in each direction and supported reactions. No duplicates or missing items. Check monitoring latency from local availability, not an assumed carrier SLA. Publish only counts, versions, durations and dispositions. No message, address, transcript, photo or auth recording belongs in evidence.

## Communications matrix

Use the same host, exact OS build, acceleration, workload and measurement window across randomized repeats of the RAM ladder. Run at least three independent starts per tier before soak. Compare empty display, detached monitoring, bursts, attachment transfers, voice and active video separately. Count underruns, gaps, resume time and CPU by subsystem. Compare 1/2/4 vCPUs independently. Only lower a recommendation after repeated passes without pressure, extra dropouts or worse latency. Raise it on reproducible memory failures. See [call acceptance](CALLS.md) for sender counters, routing and delay. No real messages or media without separate approval.
