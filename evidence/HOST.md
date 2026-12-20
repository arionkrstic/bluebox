# Host preview · 2026-12-19

Linux x86-64, Rust 1.100.1. Preview based on `1790116`. Fingerprint of tested source and lock: `9da60dc48c51368e2131d77fbf53581753b17420e955dcbb9d012ef89e6370cb` (`LC_ALL=C; export LC_ALL; sha256sum Cargo.toml Cargo.lock src/*.rs src/bin/*.rs tests/*.rs | sha256sum`). This identifies the candidate without a circular commit reference.

| Gate | Observation |
|---|---|
| Test-first CLI | Three subprocess assertions failed on a no-op binary; the integrated binary passed. Later tightened doctor to exact versioned output, blank stderr, help and mutation refusal. |
| Host facts | A test using a relative target directory failed in a clean external target. An exclusive temporary fixture corrected it. Denial is tested by error classification, not by changing device permissions. |
| Evidence freshness | A future observation appeared confirmed. Rejecting reads before observation, at/after expiry or across epochs passed. Explicit invalidation affects only the selected fact. No live message source. |
| Clean isolated target | `cargo fmt --check`, `cargo test --locked --offline` (10 tests) and `cargo test --locked --offline --features ui` (12 total, not additive) passed with prepared dependencies. The UI suite includes keyed Rune interaction, disclosure and theme checks. |
| Local CLI | Release executable 454,752 bytes on this build. `doctor --json` reported KVM accessible; `status --json` reported unavailable runtime and unknown messaging. Neither starts a guest. |
| Native window | Linux X11 under private Xvfb, 400 × 284 mapped window captured, then normal window close. Private device namespace; no personal desktop, bus or KVM exposed. This does not test hardware GPU, Wayland, Windows, tray or packaging. |

## Render check

The native `ui` feature does not enable Rune command-line snapshots. An initial attempt tried to open a window instead. Use the separate `qa` feature for tooling. The first-party Rune revision is locked across the graph. No framework substitution.

```sh
cargo build --locked --features qa --bin bluebox-ui
target/debug/bluebox-ui --theme light --snap light.png --at 0.2
# For the second view provide a local open.json containing:
# [{"t":0.2,"type":"click","key":"details"}]
target/debug/bluebox-ui --theme dark --script open.json --snap dark.png --at 1
```

[Actual renders](window.png), 800 × 568 each. The two views were inspected for fit, labels and the unavailable state. KVM is intentionally absent here. Live service ownership, permission revocation, keyboard/accessibility qualification and real message delivery are not established.

## Published source

GitHub Actions run `50581199186` at `9e50149` passed the per-commit guard, Ubuntu default (10) and UI-enabled (12 total) tests and Windows default tests (9; the Linux device test is not compiled). Hosted Windows tests do **not** exercise Rune or WHPX. The checkout action produced a non-blocking Node runtime deprecation warning. No release assets were published.
