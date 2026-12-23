# Security and privacy model

**Trust ends at the endpoint.** Apple transport protection does not protect plaintext once Messages, the helper or an authorized client can read it. The local OS and administrator remain trusted. Do not claim isolation from a compromised host or another process already able to inspect the same account.

| Threat | Required control | Failure test |
|---|---|---|
| Another user, LAN process or malicious local app | Owner-only socket and peer validation on Linux. Per-user pipe DACL, caller token and remote denial on Windows. Require scoped capabilities beyond same-user identity. | Wrong user, same-user unapproved app and stale session all get no content. |
| Overbroad agent | Default deny. Separate read, watch, attachment, send and administration. Bind target, method, lifetime and rate. Recheck before dispatch and during streams. | Revoking a grant terminates watches and queued work; a new session cannot inherit it. |
| Stolen or cloned state | OS vault: Secret Service or Windows credential protection; guest Keychain. No plaintext fallback. Protect disks and backups. Re-pair on identity change. | Locked store reports action required. Restore never silently resumes sending. |
| Credential capture | No custom sign-in, clipboard bridge, recording, UI scraping or screenshots. Isolated viewer lease. No open management listener. | Inspect exported diagnostics and network binds during a simulated sign-in. |
| Supply-chain substitution | Pinned source, independently trusted signed manifest, bounded archive extraction, per-file checks, immutable versions and rollback policy. | Reject corrupt, revoked, expired and downgraded artifacts before executing. |

## Minimize what survives

Store only protected cursors, keyed identifiers and short-lived operation outcomes. Minimize retained metadata; no normal message cache. Avoid shell interpolation. Offer structured stdin for sensitive sends; document that compatibility flags may appear in process lists or shell history. Limit crash collection and never submit it automatically.

Logs use a fixed vocabulary of state codes, coarse duration buckets and build versions. No raw RPC, prompts, paths, addresses, message bodies, identities, screen pixels or attachment names. Diagnostics are rebuilt from an allowlist, previewed locally and exported only by choice. Seed redaction tests with synthetic canaries. Telemetry off; no Bluebox cloud dependency.

## Agents and media

No telemetry or provider by default. Even local tools require scoped, revocable access. Keep guest control private. Treat caller identities, incoming content and tool requests as untrusted. Separate setup, read, watch, send, attachment, call and camera grants. Prohibit routing across agents, clipboard forwarding and automatic recording. Model processing is optional external disclosure: explain provider terms, cost, buffered context, other processors and retention before consent. Never include audio, transcripts, video, recipient data, tokens or model payloads in diagnostics. Stop media on revocation. See [the call protocol](CALLS.md).
