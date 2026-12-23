# Memory, CPU and storage for one runtime

| Setting | Proposed behavior |
|---|---|
| Standard · 3 GiB | Default guest allocation. Candidate for messaging and calls, not proof of video performance or a grant to place calls. |
| Messages only · 2 GiB | Offer explicitly. No call worker or media pipeline. Recheck pressure before enabling calls. |
| Custom | Allow lower valid values on eligible builds. Below 2 GiB show “Messages may be delayed or stop. Use 2 GiB to restore the messaging preset.” Require confirmation. Below 3 GiB with calls selected, warn again and offer 3 GiB. |

Validate a positive integer MiB value against driver bounds, the installation phase, guest build and host reserve. Distinguish a warning from an unsafe or impossible allocation. Keep the prior working value. Apply only on confirmed restart; read back launch, monitor and guest facts independently. Do not raise or reduce memory silently.

## Minimize idle cost without delaying messages

Start with two vCPUs as a reference, not a minimum. Compare one, two and four. Use a persistent watch stream, event-driven lifecycle notifications, bounded queues and low-frequency health checks with backoff. Detach the viewer completely; compare the lowest genuinely supported guest display mode against the normal one. Do not mistake viewer scaling for a framebuffer change. Stop all idle encoding, polling for camera frames and paid model sessions. Avoid repeated CLI launches. Preserve time sync, security, push and identity services.

Keep the display, host owner and RPC reader independently measurable. After wake, invalidate stale timestamps, compare clocks, resubscribe by cursor and reconcile before declaring readiness. The [reference](../evidence/REFERENCE.md) observed 2,048 MiB allocated, 1,888.93 MiB median combined proportional resident share and 9.17% of one CPU core. A short uncontrolled sample cannot establish idle or call budgets. Use [matched trials](TESTING.md).

## One expandable disk

A private sparse qcow2 file has a finite cap. Show allocated host blocks, logical capacity, available space and reserve separately. Budget installer, staging, updates and backup. Refuse a missing or replaced volume. At low space pause new transfers and updates; do not delete conversations. Move offline only: release writer, copy, verify bytes and image health, atomically switch the manifest, verify reopen, then ask before removing the old copy. Never implicitly shrink or erase.
