# Third-party notices and candidate dependencies

MIT covers original Bluebox work only. [Compared projects](docs/COMPARISON.md) are references, not dependencies. No firmware, operating system, guest, bootloader, runtime binary or upstream source is bundled. Cargo.lock selects the optional Rune dependency. The imsg manifest remains a research lock, not a verified install.

- Rune — Anomaly, MIT. [Upstream license](docs/licenses/rune.txt). Review its third-party notices, assets and locked transitive tree before packaging.
- imsg — Peter Steinberger, MIT. [Upstream license](docs/licenses/imsg.txt). Preserve this notice with any distributed portion. Audit the Swift dependencies, resources, library and artifact provenance separately.
- QEMU — GPL v2 as a whole, individual files and firmware can differ. Prefer separate OS packages. Supply exact corresponding source, build scripts, notices and applicable license texts if bundling. Do not assume a process boundary settles derivative-work questions.
- Apple, macOS, Messages and iMessage are third-party names used for identification. No affiliation, redistribution grant or service authorization is implied.

These license copies are reproduced from the exact upstream source snapshots in [the research lock](docs/upstreams.json). Nothing here relicenses those projects.
