# Native motion and setup discovery · 2026-12-22

Linux x86-64, Rust 1.100.1, pinned Rune, debug build. Source base `428c8c75f4dd55442b89afce69002a0e421d5572`. SHA-256 of `git diff --binary` from that base for Cargo.toml, src/args.rs, src/bin/bluebox-ui.rs, src/main.rs, tests/cli.rs and tests/checkpoint.rs: `045befc349a52b667de65f03c709afac3bbe7df30e32f968626bd62572c4716d`. Excludes records and captures.

![Native window before disclosure in light mode and after switching to dark](motion.png)

## What changed on screen

Hover tints the button and its icon. Press and release change depth. Host details appear without moving the controls or communication rows. The two action icons rotate. The background and text switch together. Nothing pulses while idle.

- `cargo fmt --check`, `cargo test --locked` (13 passed), `cargo test --locked --features ui` (19 passed, including the core tests) and `cargo build --locked --features ui --bin bluebox-ui` passed. Repeated after cleaning the package. No dependency revision change.
- The Rune runtime tests sample intermediate opacity, reverse disclosure before it finishes, check fixed anchors at 1× and 2× and require animation to settle. Reduced motion makes details visible immediately and removes press scaling. A supplemental test on an isolated copy drove pointer down/up on both controls in both directions at 1× and 2×. With reduced motion set, Rune reported no active animation at the first frame after each release.
- The first native capture reserved blank icon slots. Enable Rune’s `icons` feature and use its glyph-specific turn channel. Rebuilt and checked all five glyph regions for ink and compared intermediate and settled frames. The sampled secondary status text against its background measured 5.33:1 in light mode and 7.53:1 in dark mode, not an accessibility audit.
- Private, network-isolated Linux X11 display, no host home or physical input. At 372 × 242, open details, change theme, close details, change back and move the pointer away. The 513 samples contained 254 distinct window images; the final 20 were identical. Normal close exited 0. Sampling is not a throughput benchmark. The isolated debug process reported 728 ms to its first frame. Virtual keyboard map warnings were nonfatal.

## What stops at discovery

`bluebox setup-status --json` returns the [fixed stop result](../docs/AGENT-ACCESS.md). Extra arguments exit 2 without echoing them. Two CLI processes with different synthetic client labels and an eligibility override got the same refusal. No eligible switch ships.

The separate in-memory test swaps the two client roles. Ineligible requests record no download. A valid request records one; an identical retry, conflict, wrong client and simulated epoch change cannot add another. Fresh session evidence activates a synthetic watch. The send counter stays at zero without send evidence and after session invalidation, while the positive control counts one. These are test counters only.

**Still open:** authenticated client isolation, a durable journal, user-only handoff and a real owner across stdio; see [the remaining experiment](../docs/TESTING.md). No Windows execution, installed accessibility or system preference propagation checks, guest, Apple account, messaging, calls or MCP service in this run.
