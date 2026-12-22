# Should we build this?

**Yes, much of it already exists.** Compare before implementing. These are upstream statements and source observations at the linked revisions, not Bluebox compatibility tests. No third-party tool was installed or executed for this review.

| Project | What already overlaps | What to do with it |
|---|---|---|
| [Nido](https://github.com/Josepavese/nido/tree/d8b6c323887cea6981a3331f73f787ae0517ebad) | Local QEMU, three hosts, image catalog, cloud-init, CLI, terminal UI, SSH and stdio MCP. Windows evaluation recipes. | First engine candidate. Check whether a fixed version can run privately with strict acceleration, authenticated machine identity, isolated storage roots and no parallel management authority. |
| [App Sandbox](https://github.com/jamesstringer90/appsandbox/tree/6dfff400a12cfaaa7ab4f82899db68fe8ac5a958) | The closest desktop experience: Windows and Apple silicon hosts, Windows and Ubuntu guests, macOS on Mac, MCP creation, SSH, parallel desktops and GPU work. | Compare click count and recovery. Its advertised host set omits Linux. Do not inherit shared default credentials, screen control or a broad local API. |
| [VM Harness](https://github.com/LoopyLuci/VM-Harness/tree/a52f489875e3737599e8a78cdd184e9d2020a34b) | GUI, CLI, MCP, SSH and a large range of providers and operations. | Compare guest tooling. Avoid a second HTTP management surface, general remote streaming or a large operation inventory. |
| [Multipass](https://github.com/canonical/multipass/tree/e6a92256e83ec60630c16733c6114e73dc693fe3) | A real Ubuntu machine from one command on all three desktop hosts. | Baseline the time to a usable shell. Strong choice if Ubuntu alone is sufficient. |
| [Quickemu](https://github.com/quickemu-project/quickemu/tree/9aae8aaeda1687179d3492f153a50cc5ff16daef) | QEMU presets for many guest systems, automatic resource decisions and SSH forwarding on Linux and macOS hosts. | Study device profiles; do not treat boot recipes as redistribution rights or use shell configuration as a public API. |

## Evidence that affects the decision

Nido's [Windows guide](https://github.com/Josepavese/nido/tree/d8b6c323887cea6981a3331f73f787ae0517ebad/docs/windows.md) describes basic lifecycle checks but permits software fallback. Its [WHPX probe](https://github.com/Josepavese/nido/tree/d8b6c323887cea6981a3331f73f787ae0517ebad/internal/hardware/virtualization_windows.go) checks hypervisor presence, not the specific reason firmware might need attention. Its [MCP implementation](https://github.com/Josepavese/nido/tree/d8b6c323887cea6981a3331f73f787ae0517ebad/internal/mcp/mcp.go) groups many actions under a fleet tool. The [upstream shutdown contract](https://github.com/Josepavese/nido/blob/d8b6c323887cea6981a3331f73f787ae0517ebad/README.md) is SSH-only on Windows, so test an unreachable guest without substituting force. Map a graceful stop to `nido shutdown`, never `nido stop` (forced). Filtering tool names alone cannot enforce per-VM authority. Verify action and object checks at dispatch. These are integration questions, not vulnerability findings.

## Build, integrate or stop

1. Run the [same workload](TESTING.md) with pinned Nido and a disposable direct QEMU control. Compare setup decisions, required privileges, backend size, cold and warm time to verified SSH, idle overhead and cleanup. Test App Sandbox on its declared hosts before duplicating desktop-specific features.
2. Prefer Nido behind a narrow, version-checked adapter if every isolation and recovery test passes, packaging is acceptable and it saves real maintenance. Use documented machine-readable interfaces. Never scrape terminal output or let clients call the underlying administration endpoint directly.
3. If a small upstream change closes a gap, propose it before forking. Otherwise document the failing fixture and keep only one production path for that host and recipe. Direct QMP is a fallback design, not a second implementation to maintain by default.
4. If an existing tool also meets the onboarding, access, storage and platform goals without Bluebox, record that result and recommend it. A different visual style alone does not justify a second VM engine.
