# Machines for agents | Proposed contract

**One local MCP server, a different grant per machine.** An agent can ask for a workspace without asking a human for every boot. It cannot approve its own budget. The server is a thin stdio client of the same service as Rune and the CLI. No network MCP endpoint by default, no management daemon inside every guest, no mandatory AI provider. MCP transports requests; SSH carries authorized guest operations. [59]

## The approval a person sees

> Allow Build Assistant to create one Linux Small machine on Projects? Up to 1 vCPU, 1 GiB memory and 16 GiB virtual disk. No host folders or network access beyond the management link. Guest commands as a standard user for 60 minutes. At expiry: disconnect, request shutdown, keep the disk.

Example policy, not a live grant. A user may preapprove a limited template pool with lifetime, total retained machines, concurrent guests, CPU, RAM, allocated bytes, virtual caps, transfer limits and network policy. Count pending requests. Recognize the enrolled client via a protected launcher and a distinct service-issued credential, never an agent-supplied name or a PID alone. Same-account malicious software may defeat ordinary user-level isolation; require OS separation for adversarial clients. An agent with unrestricted host shell access is **not** contained by MCP policy.

## Proposed surface, not available commands

| MCP tool | Inputs and response | Required authority |
|---|---|---|
| `machine_plan` | Approved recipe, size class, pool and lease → plan ID, cost, blockers, expiry | Enumerate approved choices only |
| `machine_create` | Plan ID and request ID → machine ID, operation ID, phase | Create in policy or return `approval_required` |
| `machine_list`, `machine_status` | Own visible IDs and capability facts; optional operation ID | Inspect assigned machines only |
| `machine_start`, `machine_stop` | Machine ID, epoch and request ID → operation ID | Lifecycle, scoped to that VM; no force |
| `guest_exec` | Machine ID, epoch, command, timeout → bounded stdout, stderr, exit or unknown result | Separate guest execution grant |
| `guest_put`, `guest_get` | Machine ID, relative guest workspace path and transfer handle | Directional file grant and byte cap; never an arbitrary host path |
| `machine_release` | End lease and apply its approved retention policy | Own lease only. Never silently erase a persistent disk |

Human CLI equivalents: `bluebox create`, `list`, `status <id>`, `start <id>`, `open <id>`, `ssh <id>`, `stop <id>` and `mcp`. Preserve the diagnostic v1 queries. New mutating calls return versioned operation IDs; no implicit selection when multiple machines exist. Deletion, raw port forwarding, arbitrary image URLs, nested virtualization, host mounts and changing budgets are absent from the initial agent API.

## Walkthrough and trust boundaries

1. Agent plans a workspace. Service filters recipes and volumes to the principal, returns blockers, then atomically reserves the approved budget on create. Replaying the same request cannot create a second machine.
2. Boot on an isolated management link. Seed a unique public key for a standard guest account using an authenticated provisioning path. Bind a fresh SSH host key to machine ID and boot via a private, per-instance boot channel with a one-time challenge, or require human fingerprint comparison in the trusted console. Never disable verification. Refuse enrollment on ambiguity. Rotate identity after clone, restore or reprovisioning.
3. Service opens SSH with the pinned identity, no agent forwarding, interactive password fallback, host config hooks or general tunnels. Check the expected user and OS via a harmless probe. A successful handshake alone is not shell readiness. Windows uses a separately qualified OpenSSH subsystem; macOS requires explicit Remote Login consent. No SSH service on the host is required for local use. [61–63]
4. Service rechecks principal, scope, VM ID, epoch, expiry and limits on dispatch and while streaming. A shell is arbitrary **guest** code: do not pretend an argument filter makes it safe. Limit privilege and network at the VM boundary. Treat output and files as untrusted data, not further authorization. Bound bytes and runtime, distinguish truncation, cancellation and unknown completion. Never blindly retry uncertain commands.
5. Revoke closes sessions, disables new calls and queued work, and invalidates credentials. Closing SSH does not prove child processes stopped. An exclusive agent VM can be stopped under its policy; a persistent personal VM needs separate approval. Retained files keep consuming quota. Cross-machine and stale requests must fail without revealing other inventories.

**Hard separation:** no automatic shell access to an existing personal VM, Apple session or other agent. File staging rejects traversal, symlink and reparse escapes; unrestricted guest execution already implies access to that user's guest files. Default network denies host, LAN and internet except the private control path. Offer isolated outbound access explicitly; fail closed if the driver cannot enforce the profile. No agent receives host SSH keys, secrets or raw control sockets.
