# A single machine service

One Rust package, one per-user service, one writer per VM. GUI, CLI and agent requests execute the same validated operations. A packaging unit is not a security boundary. Keep modules internal until independent release or isolation is justified.

```text
 Rune + tray       CLI         agent client
      |             |               | stdio MCP
      |             |          scoped adapter
      +-------------+---------------+
                    | local authenticated IPC
           per-user machine service
          /           |             \
 policy + grants   journal       resource ledger
                      |
           one driver per machine
          /           |             \
  private viewer   guest OS     pinned SSH channel
                                 optional services
```

The service owns desired state, grants and resource accounting. Only the selected driver controls the hypervisor. Keep privileged provider entry points unreachable to managed agents. A delegated provider, direct QEMU and Apple's framework never manage the same VM simultaneously. Clients cannot supply binaries, monitor commands, shell launch strings or raw paths.

## Boundaries that earn their keep

| Boundary | Contract | Add only when |
|---|---|---|
| Host | Inspect capabilities, protect IPC and secrets, register service, publish tray state. | A new host needs a native primitive. |
| Driver | Probe, validate, create, start, observe, attach display, request shutdown and reconcile. Capabilities are explicit. | Existing driver fails a recorded compatibility or isolation test. |
| Recipe | Versioned data: publisher, digest, architecture, minima, defaults, boot media, allowed bootstrap type, checks and license policy. | A distribution or edition needs a new profile. No downloadable executable plugins. |
| Access | Authenticate a guest, verify a non-admin shell, authorize each operation, revoke the lease. | A different guest protocol has a demonstrated need. |
| Optional service | Attach to one approved machine with its own evidence and grants. | A workload such as Messages passes separate gates. Never a core startup dependency. |

## Identity, concurrency and recovery

Use an OS-protected store for private keys and a transactional local catalog for machine ID, recipe digest, owner, volume ID, selected driver, desired/applied resources, operation journal and grants. Keep user names and display names out of identity comparisons. One private directory per VM owns its disk, mutable firmware variables, TPM or Apple platform state and private endpoints. Immutable verified bases may be shared read-only with reference counts. Never share writable images, host keys or seeded identities.

1. **Plan without writes.** Validate host, rights, recipe, resources, access and policy. Return an expiring plan bound to principal, normalized inputs and current capabilities. No elevation or guest creation during planning.
2. **Admit once.** Revalidate policy and available capacity under a shared reservation transaction. Unique principal plus request ID maps to a plan digest and stable operation. Repeats return that operation; changed input conflicts. Persist intent before launch.
3. **Run independently.** Serialize changes per machine. Issue an epoch per boot, publish sequenced observations and let clients resume by cursor. On gaps fetch a fresh snapshot. Never infer SSH from a running process, or grant agent rights from SSH readiness.
4. **Reconcile before retry.** Match the recorded driver identity, process start, disk lease and control handshake. Ensure the writer exclusion survives service death. If uncertain, quarantine for repair. Never kill by PID alone, relaunch on timeout or release a reservation while a writer might exist.
5. **Retire deliberately.** Revoke access before graceful stop. Confirm exit and release transient budget, but charge retained disk. Delete only after separate confirmation of the machine and dependent data. A stopped machine is not an empty slot on disk.

## Native boundaries

- **Linux:** systemd user service, owner-only Unix sockets with peer checks, KVM. Keep QMP private. No desktop requirement. The graphical autostart entry owns only the tray.
- **Windows:** per-user logon process, caller-checked local named pipes, explicit DACL and remote denial. Validate WHPX and job containment independently. Avoid a privileged desktop service and window-lifetime kill semantics.
- **macOS:** signed user helper, Keychain and authenticated XPC or protected local IPC. Evaluate QEMU/HVF for Linux against Virtualization.framework; prefer the latter for eligible Apple restores. [67] Keep the VM owner independent of the menu bar. Persist compatible hardware model, identifier and auxiliary storage per machine. [54][55]

Keep the [local agent interface](AGENT-ACCESS.md) separate from viewer authority. A personal messaging session gets a restricted helper, not a shell credential. Never enroll a guest on first network contact alone.

## Headless Linux | A temporary display


**Steady state has no viewer.** The user service runs without a desktop, tray, X server, Wayland compositor or frame polling. The guest may still need an unlocked graphical session. Never hide that dependency behind automatic login. With locked keys, wait for an authorized unlock. Treat server boot without a desktop and operation without an authenticated guest session as separate tests.

### Proposed remote ceremony

1. From a trusted administration session the operator requests `bluebox open --temporary`. Verify the management principal and require fresh authorization. No public listener, cloud rendezvous, web login or universal remote-control privilege.
2. Use the operator's existing authenticated management connection to pair a native viewer. Prefer a packaged client that establishes a pinned, encrypted tunnel to the existing SSH service with negotiated forwarding to a private Unix display socket. No hand-written forwarding command, disabled key checks or general shell grant to Bluebox. Without a pre-established trusted route, require local enrollment; refuse insecure bootstrap.
3. Bind a short-lived, single-use capability to the peer, instance epoch and display only. Pass it in the protected channel, never a URL, shell argument or log. Allow one controlling viewer. Keep QMP, files and clipboard unavailable. Confirm applicability of the remote-session terms before testing with macOS.[3][9]
4. Present authentic guest pixels and direct human input only. No stored frames, diagnostics or keystroke logging. Prefer a trusted system viewer over processing authentication input in Bluebox. The host and viewer are necessarily in the trust boundary. Never claim protection from a compromised endpoint.
5. Proposed limits: redeem within 60 seconds; warn before a 10-minute idle expiry or 30-minute maximum. On expiry, revocation, disconnect or host sleep, release pressed keys, close stream and socket, destroy lease and stop rendering. Reopen with fresh authorization, not a VM restart.

### Acceptance

Exercise peer mismatch, replay, concurrent viewers, timeout, revoked access and a dropped connection during setup. Verify zero untrusted accepts, zero unneeded display listeners and zero continuous frame requests after detach. Repeat status, start, stop, restart, display request, settings, doctor and update from both manager and CLI. No live Apple action is authorized by these tests.
