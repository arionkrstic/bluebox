# Next experiment | Rent nothing, create one machine locally

**Question:** can we reuse Nido without losing control of identity, budgets, shutdown or guest isolation? This is an experiment design, not permission to run it. Keep the earlier viewer test as a control, not a provisioning result.

1. On a clean authorized Mint x86-64 KVM lab host, freeze one signed Debian generic cloud image, QEMU, the [Nido revision](COMPARISON.md) and a direct QEMU control. Record versions, artifact hashes, license review and actual free space. Use separate SSD pools, no personal data, same CPU, network policy and fresh keys. If a driver cannot honor the policy, fail that cell; do not weaken the test.
2. For each engine try 1 vCPU, 1 GiB, 16 GiB growable disk; compare at 2 GiB. Time cold creation and warm reuse separately. Check guest identity, SSH host binding, standard account, bounded command output and a workspace file surviving a clean reboot. Measure assigned RAM separately from process PSS, swap and actual disk growth. Include a package update with explicitly isolated repository access. No OOM, missed heartbeats or silent fallback.
3. Disconnect UI and MCP, repeat create with the same request ID, attempt simultaneous admission at the budget limit, restart the owner during launch and revoke a live session. Require one writable instance and one charge; reject a second principal, wrong host key, stale epoch and excess quota before dispatch. Test a second authorized machine keeps operating independently.
4. Stop gracefully, verify exit, reconnect, retire and inspect residual keys, processes, listeners, disk charge and files. A failed shutdown must stay visible. Require zero unintended deletions, duplicate boots, unauthorized calls and leaked secrets. Record failures beside passes and explain who provides each guarantee: upstream, adapter or missing.
5. Run three clean trials per candidate tier before choosing an engine. Compare human interventions, elapsed time, steady overhead, integration code and packaging burden. Prefer the smaller solution that passes every hard gate. No winner if neither passes. A shell demo is not production acceptance.

## New release gates

| Area | Cases and required evidence |
|---|---|
| Preflight | Replay firmware off, false negative, missing feature, reboot pending, nested host, permissions, unsupported architecture, entitlement failure and disk shortage. Zero incorrect firmware prompts. Confirm on real hardware as well as fixtures. |
| Provisioning | Interrupt download, installation, reboot, first SSH and restore. Reject a changed signed manifest and wrong volume; resume completed steps without duplicating a machine. Validate installed boot separately from installer boot. |
| Storage | Use isolated bounded filesystems to test sparse growth, full disk, disconnect, wrong mount, move interruption, rollback and concurrent reservations. Inspect pre-existing sentinels. HDD qualification needs a dedicated approved test drive. |
| Agent | Repeat duplicate, denied and over-budget requests 100 times. Require zero duplicate writers and no cross-VM effects. Exercise both MCP clients, truncated output, malformed inputs and cancel. Target revocation of new calls immediately and channel closure within two seconds; measure guest processes separately. |
| Apple silicon host | Test signed CLI, Rune, menu bar, login helper, arm64 Linux, sleep/wake, locked keys and clean uninstall. Validate Mac restore in a different authorized test. No implied Windows Arm result. |
| Guest lifecycle | On each advertised combination prove display detach, persistence, headless path where declared, SSH pairing and revocation. Test an ordinary user with no agent separately from an agent with no desktop. |

# Earlier experiment | Separate lifetimes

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
| Local response | Across 30 cold runs per cell: p95 tray response under 150 ms, status under 500 ms and profile-specific readiness within 120 seconds after allowed startup, excluding explicit human waits. |
| Idle footprint | After a 15-minute settle, sample every five seconds for an hour. Target headless host management under 80 MiB PSS on Linux or private working set on Windows, excluding emulator. Report macOS physical footprint and pressure separately. For the messaging study only, target complete runtime under 2.75 GiB resident share at the 2 GiB tier; report swap and commit separately. |
| Idle CPU | Target manager below 1% and complete stack below 10% of one core averaged over the idle hour. Also show machine-normalized share. Measure detached and attached, never extrapolate one from the other. |
| Recovery | Resume monitoring within 30 seconds of restored reachability in 95% of 50 network interruptions; recover 25 sleep cycles. No unauthorized dispatch, hidden gap or restart loop. |
| Soak | Seven days per candidate, 30 days before stable. No crash loops or unresolved event gaps. Investigate over 10% median resident growth between comparable settled windows after day one. |

**Optional messaging RAM ladder.** Establish a 4 GiB control and try 3 and 2 GiB with identical workloads. Only if 2 GiB passes, try 1,792 and 1,536 MiB. Reject excessive swap churn, pressure warnings, missed events or latency above gates. Never impose a low hard limit based on RSS alone. Preserve time, push, identity and Messages services. Profile causes before touching background behavior.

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
