# Reuse decisions

Review the [existing machine managers](COMPARISON.md) first. Build a narrow user experience and permission boundary, not a new hypervisor or account protocol. Prefer existing maintained interfaces. Source availability is not blanket permission to copy, modify or distribute every asset.

| Project | Use or study | What Bluebox must own |
|---|---|---|
| QEMU + KVM / WHPX | Reuse the emulator, QMP, sparse image tools and detachable display facilities. Negotiate commands at runtime.[7][8][9] | State transitions, safe defaults, display authorization, compatibility and recovery. Do not import a private launcher. |
| libvirt | Strong Linux alternative: session domains and lifecycle management. Benchmark against direct control.[12] | Compare direct QMP against Nido first. Switch Linux to libvirt if lifecycle safety clearly improves without extra setup. Never run two owners. |
| VirtualBuddy / UTM | Study restore progress, removable viewers and VM bundles. They are Apple-platform applications, not drop-in PC backends.[27][28] | A small native state model, not a full virtual hardware editor. |
| Tart / OSX-KVM | Study disposable image management and compatibility failures. Tart's reviewed release uses a future-conversion license. Do not treat it as permissively licensed today. No imported boot assets or recipes.[34][29] | Separate rights, provenance and compatibility decisions for every host and image. |
| BlueBubbles / AirMessage | Learn from Mac server separation, permissions and feature tiers. Private API features are not an acceptable baseline. Neither removes the need for an eligible endpoint.[21][22] | Use imsg, not a second server, internet tunnel, account or push relay. |
| imsg for Linux | Offline read-only database inspection, not a native live messaging engine.[20] | Keep the database on the endpoint. Do not solve compatibility by copying it onto the host. |

**Maintenance rule.** Pin by immutable revision, review releases, platform CI and security response at each bump, retain a known-good rollback and retire unsupported candidates. The alternatives above are comparisons, not claims of current production support.

# Dependency lock and release rights

**Research pins, not a qualified build.** See `docs/upstreams.json` and `docs/licenses/`. The preview uses the Rune pin. No new VM engine or messaging payload is bundled. Never track a floating branch or allow a dependency update to change message authority.

## Rune

`2d290c880c392249b4452c8865fdda2c8ea63514`

The inspected workspace is prerelease. Use one Git revision for the native Rust crate and every direct kit, headless and tooling dependency. Record the toolchain and Cargo.lock, inspect duplicate sources and run the upstream pin check. Gate promotion on locked clean builds, license inventory, scripted fixtures and actual packaged platform runs. Audit fonts, bundled native libraries and generated assets separately.[32][13]

## imsg v0.22.0

`03659362796f995b4b13c6299306b1a5b537846d`

The earlier steipete namespace resolves to openclaw/imsg. Use the peeled tag above, not a mutable default branch. The macOS release ZIP matched the published SHA-256; its executable header contains x86-64 and arm64 slices. The archive also includes resource bundles and a helper library. Neither a digest nor a universal header verifies signing, runtime compatibility or safety.[16][33]

Before use: review tag provenance, build inputs and Swift lockfile. Independently verify the release manifest, expected signing identity, Gatekeeper outcome and notarization on a disposable eligible Mac. Test without the optional advanced library; reject the payload if default execution activates it or breaks integrity. Prefer a reproducible minimal build from that pin if necessary. Preserve license, resources, checksums, notices and patches. No Homebrew or developer tools for end users.

## Distribution bill of materials

Use MIT for the original host and original documents. The reviewed Rune and imsg roots are MIT, not clearance for their dependency closures. QEMU as a whole is GPL v2; prefer independent invocation of an OS-managed package. If shipping QEMU, distribute the applicable licenses and exact corresponding source including modifications and build scripts alongside binaries. Audit firmware, option ROMs, libraries and codecs separately. Review combined-work boundaries rather than relying on process separation alone.[11][35]
# Case study | imessage-box

**Study pin** `51ccd0f461b4509925a60faeade9de91fb6a1df3`. Read the installer, controller, startup and reset paths, README and dated test report. It is a Linux/KVM appliance around BlueBubbles, not imsg or a Windows qualification. No installer or sign-in procedure was executed.[37][38][47]

| Evidence in the project | Bluebox decision |
|---|---|
| Stage markers, bounded waits for guest events and reboot-aware continuation | Keep the idea. Bind each event to an authenticated run, epoch and step. Recheck postconditions on restart; a saved marker alone never authorizes erasure.[38] |
| Temporary install resources, disk-bus comparisons and compressed base image | Benchmark installation separately. Preserve safe caching and durability. Do not distribute or snapshot a signed-in identity. No automatic reset to a clean disk. |
| Headless QEMU, independently enabled display and service control | Keep ordinary operation viewer-free. A private short lease replaces an open console. Do not retain a screenshot facility for authentication.[47] |
| Screen statistics, injected input, layout assumptions and programmatic sign-in | Reject wholesale, including as a fallback. No Apple credentials, 2FA, private API injection, automatic login, weakening system protection or broad process disabling.[39] |
| Shutdown escalation, restart, reset and uninstall paths | Require proof of exit, user approval for force, explicit retention choice and rollback before destructive operations. Expired auth never triggers reset. |

## What the published numbers mean

The December 10 report compares installation runs of 46:24 and 42:42 across different environments. It reports about 2,070 MB resident plus roughly 1 GiB in swap or zram at a **3,072 MiB configuration**. The authors found high headless CPU from background media work and boot hangs with some supposedly efficient device settings. Compare CPU by subsystem before changing a guest. These are external observations, not a controlled speedup, a 2 GiB allocation or a Bluebox benchmark.[37]

That report lists the manual permissions route with protections intact among the untested paths. This is precisely the route that must work here. Keep its testing discipline, including negative regressions, without adopting a setup that depends on its security tradeoffs.
