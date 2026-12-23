# Native four-tab integration · Q3.7 · 2026-12-23

**Scope:** offline local desktop preview, not a managed runtime or a communications trial. Linux x86-64, Rust 1.100.1, existing Cargo.lock. Design base `632f182da609087b5bfd738c736087652d8d03f1`; visual source `docs/Bluebox-Resources.html`, blob `ecdfe874ee32c225c5a81531db0d47cef8e87a55`. The HTML is never loaded at runtime. Manifest, lock, dependency pin and CI were not changed.

**Tested source fingerprint:** `cb68c28d557707767ce8ebee58770573242e128d05ab4e9738d497fe3318951e`. Compute from the repository root with `{ printf '%s\n' Cargo.lock Cargo.toml; find src tests -type f; } | LC_ALL=C sort | xargs sha256sum | sha256sum`. This identifies the code and tests without a circular work-commit reference.

## What can be exercised

| Pane | Real behavior | Boundary |
|---|---|---|
| Display | Native tab, explanatory state and disabled presentation controls | No transport, attachment, guest buffers, pixels or input path. Cannot prove teardown of a future live provider. |
| Info | One passive worker supplies bounded observations while Info is visible; cancellable clock, pause, refresh, inspect, expand and return. Recent 1/5/15-minute views and 1h/3h/24h/7d detail use observed data only. | Bluebox is this window process, not a guest. Host totals are never copied into missing process values. Sample history disappears on exit. Refresh is coalesced; a backward wall-clock step starts a separate history epoch. |
| Settings | Appearance can be applied locally. A validated memory/vCPU/port request can be saved, discarded or cleared. Read/write errors visible; unsupported or externally changed files not overwritten. Cooperating writers serialize and compare the previously read bounded bytes. Draft ports concealed on blur or tab exit. | No change to a running service, VM allocation, endpoint, listener or OS settings. Requested, not applied. |
| Agents | Separate in-memory proposals for the two example clients; select individual capabilities, review scope/expiry, clear a draft. | No grant backend, external model, session, account, network request, stored authority or effective permission. |

Linux CPU divides by total host capacity; resident set versus system memory uses different scopes, not additive lines. Disk compares process storage charges with identifiable whole-device transfers. Host network counts eligible physical interfaces; **process network is unavailable**. Masked topology, unsupported OS, stale/short baselines and resets produce gaps, not reassuring zeros. An isolated live Linux read observed both CPU and both memory series and process storage; system storage/network were unavailable with masked topology. On pane exit, pause or a native hidden-window observation, no more ticks are scheduled; a host read already in progress may finish, but the old result is rejected. A covered but not minimized X11 window need not be reported hidden. This is not a physical wakeup or power measurement. The baseline KVM open probe in this environment reported `missing`, not guest eligibility.

15 minutes of one-second slots and one week of minute buckets are upper bounds measured back from the most recent accepted observation, not prefilling. A paused pane stays anchored to that observation, not the current clock. Independent coverage is tracked; a bucket’s process peak carries its time and paired host reading when known. Charts do not join across missing buckets. A long range is useful only after that many observations. Event thresholds are UI display rules, not an operational diagnosis. Identifiers, traffic payloads and guest data are not sampled.

## Verification and limitations

| Check | Result |
|---|---|
| Baseline | Existing locked Linux default suite: 13. With native UI: 19 (inclusive). New Desktop contract fixture failed on the unmodified source, then passed. |
| Integrated source | `cargo fmt --all --check`; `cargo test --offline --locked` (45 passed); `cargo test --offline --locked --features ui` (71 passed, inclusive; 26 native UI and interaction tests); `cargo build --offline --locked --features ui --bin bluebox-ui`. |
| Windows compile check | `cargo check --offline --locked --features ui --target x86_64-pc-windows-msvc` passed. This is cross-target type checking, not a Windows build, run, hardware test or delivery. |
| CLI | `doctor --json` reported only KVM openability. `status --json` reported runtime unavailable / messaging unknown; `setup-status --json` returned blocked / operator / stop. Unsupported commands stay refused. |
| Regressions exercised | One selected panel, narrow header, keyboard focus return to the original card, theme press feedback and no press scaling under reduced motion, fixed navigation positions at 1×/2×, true sample/zero/gap semantics, bounded retention, correlated peaks, canceled/stale responses, isolated drafts, safe storage failure/reload. The compact disclosure no longer exists; chart expansion/return and fixed navigation cover its replacement. |
| Verification boundary | Rune interaction tests exercise the actual Rust pane builders and state handlers in-process. Linux binary linked; no physical window, VM/guest pixels, OS-level input, X11/Wayland, accessibility client, real Windows desktop or installed package exercised here. Linux observations and compile evidence do not establish Windows behavior. |

An independent review of the first frozen candidate produced five corrections, each covered in the corrected suite above. Known and uncertain post-rename durability now have different messages and retry behavior; stale or unsupported preference versions are preserved. Unsupported resource backends never schedule an empty sampler. Pointer exit and window blur clear hover without discarding a deliberate chart selection. Backward corrected live timestamps cannot pin current readings to the former clock; delayed results from retired worker generations remain ineligible. Rapid refreshes do not advance a baseline between adjacent apparent seconds; a completed measurement admits the next acquisition only after a full interval. Host I/O labels identify the qualified devices rather than implying complete host coverage.

No new service, socket, Apple software, account data, message or media access, installation, grant, paid service, release or OS authorization change was needed. To reproduce rendering beyond this boundary, use a separately authorized isolated graphics environment; do not connect a personal guest.

## Independent recheck and handoff

The independent reviewer ran 32 isolated checks on the exact corrected source and fixtures, including reproductions of the earlier normal-use failures. Both stale preference writes preserved the existing bytes, and all later valid samples were accepted after a backward wall-clock adjustment. Code review and the exact Rune replay verified refresh pacing, hover clearing, no unsupported-platform sampler and truthful save outcomes. No remaining source blocker within the scope.

The GitHub return ref still points to the record-only checkpoint `4b95881e5357eafa52fcb1b9a92ee1a96564aaf4`. Its existing Progress workflow passed record, Ubuntu, and Windows jobs; it did not see the corrected code. The connector could not preserve the required neutral commit author, so the reviewed implementation is bundled locally, not published. Resume by applying the reviewed Git bundle over that checkpoint with an authorized transport, without rewriting history.

### Publication update

The preceding paragraph records the earlier hold. The owner subsequently approved the repository account as commit author. The return branch can now carry the verified bundle’s exact source/test/manifest tree; only documentation changed for this handoff. Main and the design branch are not part of this update. The record-checkpoint CI above did not test the integration.
