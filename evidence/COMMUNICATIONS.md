# Communications review · December 22, 2026

Q3.1 / Q3.2. Previous window, source and studies remain in 08e7b52; `window.png` and `HOST.md` describe the earlier render. New source: `src/bin/bluebox-ui.rs`, SHA-256 `99ebbdf23be160d3052a49f6c1234f0d7e1b54504e4d9d98f9a967194d27ddb5`. No dependency, guest or CLI changes.

| Check | Result and limit |
|---|---|
| Linux x86-64, Rust 1.100.1, locked | Earlier UI suite 12 passes. New visibility test failed on the earlier view: missing channel text, two other tests passed. `cargo fmt --check`, `cargo test --locked --offline` (10) and `cargo test --locked --offline --features ui` (13 including the core tests) passed after the change. |
| Rune | Ran the actual debug binary under private Xvfb inside separate mount, network, user, process, IPC and UTS namespaces. No personal display, bus or KVM device. Captured the same 372 × 242 window at launch, after expanding, changing theme and collapsing. Text and controls fit at this scale. `compact.png` combines first and last captures. A 268-high draft left excess space. No runtime or account probes. |
| Independent reads | Three design reviews covered camera gating, allocation versus consumption and permission boundaries. A fourth reviewed the frozen native diff from f0eb0f4. No blocking source findings. “Not connected” refers to this preview’s missing connection, not account status. No package approval. |
| Still open | Real GPU, mixed DPI, accessibility, Wayland, Windows UI, service, legal path, installer, resource comparisons, real clients, Apple and provider trials. Documentation checks are not runtime tests. |
