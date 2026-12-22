# Packaging, updates and removal

Ship per [qualified host and guest profile](PLATFORMS.md), not as an all-platform promise. Publish an explicit list of available desktop, SSH, agent and optional service capabilities. Keep the base install small. Fetch a verified engine pack only when needed; handle dependencies through a signed installer, not user shell commands. Review provider license, drivers, firmware, OS media, recipes, attribution and source obligations separately. Never bundle personal images, Windows licenses or Apple restore assets.

## Choose by privilege and recovery

| Route | Recommendation | Proof before promotion |
|---|---|---|
| Native Linux | Start with a signed Debian package for Mint and Ubuntu, user service and optional tray. Prefer distro QEMU if compatible. Evaluate RPM with separate support. | Clean install through graphical software tools, dependencies resolved, permissions denied and granted, no pre-login assumptions, no hidden group changes. |
| Flatpak / AppImage | Consider a sandboxed UI only if a broker exposes narrow authorized operations. A portable archive alone does not solve device access or service registration. | Demonstrate least privilege, upgrade coordination and no extra user setup. Do not ship broad host access for convenience. |
| macOS | Signed, notarized app with approved virtualization entitlement, opt-in login helper and native menu item. | Clean Apple silicon Mac, Gatekeeper, helper identity, locked keychain, wake and removal. Prove Linux VM startup separately from an Apple restore. |
| Windows | Signed bootstrapper plus versioned MSI or equivalent. Test Rune packaging output and code signing. Compare MSIX against optional features, external executable control and per-user startup. | Standard-user install, consented elevation only where necessary, reboot resume, cancellation, rollback and complete removal. No developer toolchain. |

## Reversible release process

Freeze the source, exact target and dependency inventory. Verify the build in a clean environment. Publish provenance, checksums, notices and any required corresponding source with the authorized release. Test downloads without developer permissions. Do not package an Apple image, identity, user disk, account data or an installer designed to bypass the feasibility gate.

Verify signed metadata, expiry and anti-rollback policy before downloading. Stage a compatible host/helper pair in a separate slot, check free space, drain operations and any pending sends, migrate a copy of configuration, switch atomically and require a post-update handshake. Fall back once to a permitted compatible pair. Never roll a signed-in VM disk back as ordinary error handling. Block incompatible guest OS updates pending review.

## Uninstall and reporting

Show the data footprint before removal. Revoke access, stop the owner cleanly, unregister autostart and remove owned executable files. Offer retention or explicit removal per machine, pool and shared cache. Never delete a shared parent or detach live storage. Explain what retained keys are required for recovery; never silently orphan an encrypted disk. Do not uninstall shared QEMU or delete unrelated media. Test both branches on a clean machine and check for residual listeners, units, scheduled tasks and grants.
