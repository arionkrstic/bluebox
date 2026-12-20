# Linux lifetime experiment · December 19, 2026

**Result:** The disposable Linux guest kept its boot identity and all heartbeats across display disconnects. Separately, a guest that received a shutdown request but withheld completion remained alive and kept the owner lock. These are lab measurements, not Bluebox service or messaging tests. No personal guest was involved.

## Scope and sequence

Linux x86-64 on an existing development host, not a clean machine. QEMU 8.2.2, KVM required (`query-kvm` enabled), two host-model vCPUs and 2,048 MiB verified over QMP. Direct kernel boot, static test init, separate 64 MiB scratch qcow2, no NIC, no inherited guest storage. No desktop backend; QMP and RFB used separate Unix sockets in a private directory. The guest emitted its boot ID and counter over serial. Only aggregates are retained here.

1. Record host monotonic receive time outside the display client. Wait five minutes after first heartbeat.
2. Start 20 short-lived test clients. Each checked QMP status and negotiated RFB, requesting a one-pixel update and checking the update header. One exited abruptly. Recheck the running state between clients. Break one control connection during negotiation, reconnect and defer reading a reply by 400 ms. Verify no attached VNC clients, then observe for five more minutes.
3. Request guest poweroff via the serial fixture and wait for actual process exit. Accept only a contiguous counter from zero, one boot, and no gap over three seconds.

| Observation | Result |
|---|---:|
| Display sessions | 20 |
| Boot identities | 1 |
| Heartbeat samples / span | 602 / 602.11 s |
| Largest interval | 1.0161 s |
| QEMU resident high-water before shutdown | 228,524 KiB |
| Poweroff request to process exit | 0.031 s |

This extremely small guest barely touches the allocation. RSS is not PSS, allocated guest memory or a forecast for macOS. The monitor and viewer were test clients, not production trust boundaries. We did not prove a GUI restart, client isolation, stale-reply rejection across generations, zero renderer work, an overlay install, a concurrent service restart or WHPX. E1.2 therefore remains unverified against the full protocol.

## Shutdown fault and control

The first shell fixture failed to exit on time. A static guest init fixed ordinary shutdown. An ignored input byte was **not** a valid lost-completion trial, and contesting a parent-held lock was **not** evidence of child ownership. An attempted unused extra descriptor also failed contention. None of those trials counts as a pass.

The corrected fixture used the same admission function in a second process, with the lock held through an inherited open file description on QEMU stderr and the parent copy closed. Checked the executable, descriptor inode and QMP peer PID/UID. A normal request exited in 0.064 s. In a separate run, arm the guest, send the same request and require its independent receipt marker. The guest withheld poweroff. After 60 seconds the controller reported unresolved; QMP still reported running and a second admission was rejected. Observed 66 consecutive beats over 63.17 s, maximum gap 1.0043 s. A distinct cleanup command then powered the fixture off and the lock could be acquired. No automatic force, reset or replacement was used. This is not a production locking design.

## Input identity · SHA-256

Installed package integrity checked and kernel signature metadata inspected; this is not independent signature-chain certification. Guest binaries, images and private lab automation are not distributed. Reproduction requires a separately authorized disposable fixture.

| Input | Digest |
|---|---|
| Ubuntu kernel 6.14.0-37 | `39cc3d97d415d99523754af0203f3951fa3bfdace5f3387926ccf2a7fd4fc8f0` |
| QEMU x86-64 | `774bfda7b6e41beece5b3abff3568b08b268e0df126eb3b301c1d533a25f2510` |
| qemu-img | `2009372c8d815295cb54d3866cf55b045433e478fef971475b863ac3dbfb9682` |
| Display trial initramfs | `521fbf7a7d2feb1569ed3e0230ccfb792b94c5f56dc000dfc22ed25f0f50d1c7` |
| Receipt fault initramfs | `241be0005a2b628aa1e2249738c53fbcf4a28554601e4cb06ccb83fa4160f05d` |
