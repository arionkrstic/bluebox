# Developer interface | Two contracts

**Management** is Bluebox-owned. Proposed verbs: `status`, `start`, `stop`, `restart`, `open`, `doctor`, `config`, `update`. A passive status query never starts a guest, opens a database or changes settings. `open` requests the display. Doctor lists checks and asks before active ones. Separate reads from mutations in config and update. Report a versioned JSON envelope with phase, evidence time, capability reasons, operation ID and pending changes. Exit 0 for a completed query, even if the runtime is stopped. Document denial, unavailability and ambiguous operation exits separately.

**Messaging** is upstream-shaped. Route `bluebox imsg chats`, `history`, `send`, `watch` and `rpc` to the approved guest executable. Offer an opt-in shim named `imsg` in an explicit directory, never replace an existing command. Compare help, flags, omission vs null, numeric precision, ordering, stderr, cancellation and exit codes against the exact pin. Preserve NDJSON, not a JSON array. Document refusals rather than faking compatibility.[18][19]

| Consumer | Compatibility fixture |
|---|---|
| CLI user / Hermes skill | Test chat selection, bounded history, streamed events and file staging. Preserve one record per line. An example in a skill is not an ABI; verify its parser.[24] |
| OpenClaw client | Exercise RPC help, startup, probe, notifications, send and child exit. Preserve caller IDs across multiplexing; never give the client an unrestricted remote shell.[23] |
| Other local agent | Explicitly enroll its executable or authenticated broker. Begin with no scopes. Require a separate grant for each operation and target. No AI service required. |

## Safe subset

Negotiate `initialize` and `status` per session. Use documented database methods and explicit AppleScript send transport. For direct recipients force iMessage and disallow SMS fallback. For an existing group, verify the stable chat identity, service and membership before dispatch. Reject ambiguous identifiers, alternate database paths, unsupported methods and arbitrary remote files. No implicit creation of a new group.[18][19]

Allow reading supported reactions, not blind UI tapbacks: the ordinary shortcut can affect the selected or last message. Tracked GUID sends require the advanced helper at this pin. Exclude injected, SIP-dependent operations; return an explicit unsupported result rather than degrade to the wrong target.[18][19][33]

# Delivery, interruptions and files

## A disconnected send is not a failed send

```text
Client          Host journal           Guest / imsg
  | intent ID ->| reserve, authorize         |
  |             | persist dispatching ------>|
  |             |                 lost reply X
  |<-- unknown -| retain tombstone           |
  | query ----->| reconcile only ----------->|
  |<-- status --| no second send             |
```

Bind each request key to the client, endpoint epoch, target and keyed digest. Persist the reservation before dispatch. The guest rejects duplicate keys. If either side crashes after dispatch may have begun, return unknown until independent evidence resolves it. Preserve upstream `not_started`, `may_have_completed` and `still_in_flight` distinctions. Treat an accepted request, local row, delivery indication and recipient confirmation as different facts. Never retry based on elapsed time or message text. A fresh shim invocation without a shared key cannot guarantee deduplication.[18]

## Recover incoming changes

1. Maintain a cursor per database epoch, grant, filter and durable consumer. Establish a bounded watch and buffer live notifications before paging catch-up. For a new stream, explicitly choose history or live-only; a zero watch cursor means tail, not full replay.[18]
2. Use `messages.after` in exclusive row order, up to 500 per page. Commit `next_rowid` with durable acceptance of the page, even when empty. Merge buffered arrivals by epoch, row and GUID. Never use timestamps for resume. Detect non-advancing pages.
3. On overflow resume from the earlier safe committed position and upstream resume hint. Re-read an overlapping history window for edits and unsends; insertion replay alone misses them. Reset on replacement or regression. Signal a gap if old mutations cannot be recovered. A plain stdout stream cannot prove consumer receipt; use explicit acknowledgments for durable subscriptions.[18]

## Transfer in either direction

Resolve opaque attachment handles only within an authorized conversation. Stage into private quota-limited directories using generated names and no-follow opens. Reject traversal, links, device paths and reparse points. Stream bounded chunks with backpressure, verify size and digest, then publish atomically. Keep bulk traffic separate from heartbeats. Expire staged copies after acknowledgment or timeout. A resumed upload must not trigger a second send.

## What an upgrade cannot fix

Apple documents editing an eligible iMessage up to five times in fifteen minutes and undoing a send within two minutes, starting with macOS 13. Older recipients can retain the original. Sonoma is not below that native threshold [71]. Observing a change via watch is not authority to cause it. The pinned imsg edit and unsend commands use its advanced injected bridge [72]. Do not enable it. No automated action in Bluebox until a supported path works with protections intact; show native-only separately.
