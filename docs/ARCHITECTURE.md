# Architecture | One owner, replaceable windows

**Proposed boundary.** Only the per-user runtime service owns the instance. A signed-in host user can close either window or quit the manager. Only an explicit, authorized lifecycle action requests shutdown.

```text
Rune manager + tray       CLI / shim / local MCP
         |                  |
         +--- scoped IPC ---+
                  |
       Rust per-user service
         |        |         |
      control   viewer    session
        QMP      lease    channel
         |        |         |
         QEMU + display     |
              macOS helper -> imsg -> Messages
```

| Component | Authority and contract |
|---|---|
| Manager / tray | Render a versioned snapshot, then subscribe from its sequence. Offer only valid actions. Re-fetch on a gap. No message database or raw hypervisor control. |
| Service | One instance lock and one disk writer. Serialize mutations by generation. Journal setup, applied settings, grants and operation states. Route secrets through OS storage. |
| Runtime driver | Spawn without a shell using typed options. Confirm process start identity, executable, disk lease and control session before adoption. Report facts, not guessed readiness. |
| Viewer | Attach on explicit request under a short lease. Transfer input only while focused. Disconnect releases keys, not the guest. Cannot issue monitor commands. |
| Guest helper | Signed, least-privileged user-session process. Own the imsg child, fixed command set and private transfer staging. Never export a shell, Apple tokens or the database. |

**Failure boundary.** If the manager dies, reopen it. If the service dies, reconcile the existing runtime before launch. If ownership cannot be proven, enter repair without signaling an unknown process. Each restart increments an epoch and invalidates stale replies and grants tied to the prior session.

# Host strategies and guest transport

## One policy boundary

The [stdio MCP adapter](AGENT-ACCESS.md) calls the same typed service operations as the CLI. Its input never chooses a shell command, host path, arbitrary recipient or VM. Its output never carries media or credentials. If the service cannot verify the caller independently, deny the operation. No ambient authority from a shared user account.

```text
Incoming call (unproven) → verify endpoint, caller, agent and consent
                         → audio in/out ↔ approved voice agent
                         → camera gate → optional live video input
Mute, revoke, hang up    → fence affected senders before cleanup
```

[Call media](CALLS.md) has a separate lifetime, grant and bounded queue. No path through imsg, the management pipe or the viewer. The owner publishes coarse capability changes, not frames. A dropped media worker leaves message cursors and the guest intact.

## Linux first, without assuming a desktop session

Use a systemd user unit for the owner, independent of the graphical session and a separate graphical autostart entry for the tray. Check actual KVM access from the service context, not just CPU flags or file existence. Probe a disposable accelerated launch per Intel and AMD cell. Refuse silent TCG fallback. Use a private runtime directory, Unix sockets and peer credentials. Keep QMP off TCP; handle its greeting, negotiate capabilities and separate events from request IDs.[8][9]

## Windows is a parallel qualification track

Target Windows 11 x64. Distinguish firmware virtualization, SLAT, Windows Hypervisor Platform installation and effective launch. Offer a native elevated feature change only after consent, journal it and resume after any reboot. Do not disable security features. WHPX uses Hyper-V infrastructure; its documented MMIO and display limitations warrant independent CPU, storage and display tests.[7]

Use a per-user logon process, scoped mutex, explicitly secured local named pipe and a process group with a tested crash policy. Avoid accidental kill-on-close when a window exits. Evaluate inherited QMP stdio with separate stderr and a surviving controller process. If supervision cannot reconnect, refuse duplicate launch; qualify a reconnectable private control endpoint before release. Keep service work out of the interactive desktop and avoid a privileged Session 0 UI.

## Trust before traffic

| Candidate | Decision |
|---|---|
| Host-only managed SSH | First comparison against the reference. No manual setup: signed guest package, single-use pairing, pinned host key, restricted command and no agent, shell or broad forwarding. Remote Login consent and correct GUI-session grants are open tests. |
| Helper-initiated private channel | Preferred if it removes Remote Login. Pair through an authentic local confirmation, bind both identities, use an established mutually authenticated library, rotate and revoke. Prove isolation and reachability on both hosts. |
| QGA, serial or vsock | QGA defines management transports, not a ready macOS Messages session. Require proof of guest driver, host support and restricted verbs before use. Do not expose a generic command runner.[30] |

Reject unattended first-use trust. If enrollment cannot be authenticated without one extra confirmation, ask for it. A network address alone proves nothing.
# Headless Linux | A temporary display

**Steady state has no viewer.** The user service runs without a desktop, tray, X server, Wayland compositor or frame polling. The guest may still need an unlocked graphical session. Never hide that dependency behind automatic login. With locked keys, wait for an authorized unlock. Treat server boot without a desktop and operation without an authenticated guest session as separate tests.

## Proposed remote ceremony

1. From a trusted administration session the operator requests `bluebox open --temporary`. Verify the management principal and require fresh authorization. No public listener, cloud rendezvous, web login or universal remote-control privilege.
2. Use the operator's existing authenticated management connection to pair a native viewer. Prefer a packaged client that establishes a pinned, encrypted tunnel to the existing SSH service with negotiated forwarding to a private Unix display socket. No hand-written forwarding command, disabled key checks or general shell grant to Bluebox. Without a pre-established trusted route, require local enrollment; refuse insecure bootstrap.
3. Bind a short-lived, single-use capability to the peer, instance epoch and display only. Pass it in the protected channel, never a URL, shell argument or log. Allow one controlling viewer. Keep QMP, files and clipboard unavailable. Confirm applicability of the remote-session terms before testing with macOS.[3][9]
4. Present authentic guest pixels and direct human input only. No stored frames, diagnostics or keystroke logging. Prefer a trusted system viewer over processing authentication input in Bluebox. The host and viewer are necessarily in the trust boundary. Never claim protection from a compromised endpoint.
5. Proposed limits: redeem within 60 seconds; warn before a 10-minute idle expiry or 30-minute maximum. On expiry, revocation, disconnect or host sleep, release pressed keys, close stream and socket, destroy lease and stop rendering. Reopen with fresh authorization, not a VM restart.

## Acceptance

Exercise peer mismatch, replay, concurrent viewers, timeout, revoked access and a dropped connection during setup. Verify zero untrusted accepts, zero unneeded display listeners and zero continuous frame requests after detach. Repeat status, start, stop, restart, display request, settings, doctor and update from both manager and CLI. No live Apple action is authorized by these tests.
