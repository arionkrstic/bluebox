# Bluebox | A local computer for a task

**Decision: make a machine the product, not a side effect of enabling Messages.** Install one native utility on Linux, macOS or Windows. Choose a system, give it a name and press **Create**. Open its desktop yourself or let a specific agent work inside it. No Bluebox account, hosted relay, AI subscription or terminal required. This is a plan, not a release announcement.

## What an ordinary user should be able to do

| Need | Default experience | Proof of success |
|---|---|---|
| A small machine for an agent | Choose **Linux Small**, a storage location and an access duration. Start headless. | A bounded command succeeds as a standard guest user. The same request cannot touch a second VM. |
| An actual desktop | Choose **Mint Xfce** or **Windows 11** and open the viewer when requested. | Reopen after quitting Bluebox; the same saved document survives a guest restart. No agent access by default. |
| A Mac for development | On an eligible Mac choose a compatible restore image. | Install and reboot with stable platform state. No claim about Apple services. |
| Repeated agent work | Approve a template and budget once. The agent can create, reuse and stop its own workspaces within that limit. | An interrupted request creates at most one machine. Revoke cuts access without silently erasing work. |

## Why build it?

Much already exists. [Nido and App Sandbox](COMPARISON.md) are serious alternatives. Do not compete by adding more switches. Test whether Bluebox can remove manual setup, explain the exact blocker, protect a personal desktop from an agent and let the user see what is consuming space. Reuse a lifecycle engine if it passes. If an existing product meets the whole need, prefer it or contribute upstream rather than maintaining a duplicate.

## First useful release

One packaged host, one reliable Linux recipe, a personal and an agent path through the same service, clear storage limits and clean removal. Start on Mint/Ubuntu x86-64. Bring up Windows and Apple silicon hosts independently against the same Linux contract. Desktop recipes and guest-specific extensions ship per tested combination. See [matrix](PLATFORMS.md), [acceptance](TESTING.md) and [order](../ROADMAP.md).

Do not build a hypervisor, cloud scheduler, remote fleet dashboard, general plugin marketplace or in-app chat client. Keep the Rust package and native Rune UI. A new distribution should normally add data and tests, not a new service. Ship no additional engine until a measured incompatibility requires it.

## Preserved scope

A managed iMessage environment remains an optional, independently gated use case. It is not how Bluebox decides whether an ordinary VM is ready. Keep the original no-Mac research objective visible without selling it as available. FaceTime Audio stays deferred. Personal communications machines are never the default agent sandbox. No previous guest, device or identity is imported.

**Today:** only read-only diagnostic commands and a Rune preview exist. The earlier disposable Linux test separated viewer and guest lifetimes; it did not qualify provisioning, SSH or agent control. [Evidence](../evidence/LAB.md) · [Live status](../README.md#live-roadmap)
