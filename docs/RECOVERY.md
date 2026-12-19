# Readiness and bounded recovery

Report each dimension as confirmed, denied, unavailable, pending or unknown with observation time and epoch. A lower-layer failure invalidates downstream claims, not the user's configuration. Reads can remain usable when sends are denied.

| Fact | Positive evidence | If absent |
|---|---|---|
| Runtime running | Verified owner and QMP running state | Reconcile lease; never duplicate a disk writer. |
| Guest booted | Fresh boot identity and user-session milestone | Show startup phase or unlock request. |
| Reachable | Authenticated channel round trip | Reconnect transport, not the whole VM. |
| Helper active | Versioned heartbeat for this epoch | Reopen the helper once if authorized. |
| imsg responds | Valid initialize and status exchange | Diagnose child version, framing and errors. |
| Permissions | Schema-only database check; separate observed Automation outcome | Explain the missing grant, permit read-only where possible.[17] |
| Messages account | Qualified activation signal only; never a manual checkbox | Show unverified rather than infer from old rows. |
| Verified messaging | Time-stamped authorized outbound and inbound evidence with independent confirmation | Keep last proof separate from current readiness. No background test sends. |

## Recovery policy to test

After timeout, retry read-only transport after 1, 3 and 10 seconds with jitter. Stop and surface repair after the budget. Persist a rolling cap across restarts. No replay of mutations. Do not relaunch for denial, authentication loss, clock mismatch, disk pressure or an incompatible protocol. A user-requested stop takes precedence over any pending restart.

On wake or a network switch, invalidate freshness, wait for connectivity and compare monotonic elapsed intervals with guest wall time, allowing for round-trip uncertainty. Flag sustained skew over five seconds on two probes as a proposed diagnostic, not an Apple threshold. Advise trusted time sync. Do not force clock or CPU changes. Reconcile watches before declaring recovery.

For a hang, drain operations and request graceful shutdown. Confirm exit, not just command acknowledgment. If still alive, explain the risk before any forced stop. For low space, pause downloads and transfers, preserve a reserve for shutdown and never auto-delete a disk. Never modify a live image with offline disk tools.[10] Quarantine broken configuration and offer a validated previous version.
