# What the existing system teaches

**Evidence class: read-only inspection, not a reproduction.** The inspected Linux runtime uses QEMU 8.2.2, KVM, a Q35 machine, two virtual CPUs and a qcow2 disk. No console was opened, guest command issued, private route read or message used. Prior notes and live observations have different weight.

| Layer | Reference behavior | Carry forward, not across |
|---|---|---|
| Owner | A user service and supervisor can outlive the GUI. Status combines process identity with QMP. A unit can be active with no main PID. | Verify the owner, disk lease, control generation and guest heartbeat independently. No second start in the gap during cold reboot. |
| Display | GTK controller calls a separate CLI off the UI thread. The RFB viewer disconnects separately. Resolution modes are probed, not guessed. | Use Rune and a short-lived viewer. Keep requested RAM distinct from live allocation and guest confirmation. Reject late results from the last generation. |
| Messaging | A separate Go bridge manages guest SSH, imsg RPC and file transfer. A client adapter stages files and tracks subscriptions. The tray reports bridge state. | Preserve the boundary and scoped route checks. A one-to-one peer filter cannot establish group safety. An in-memory GUID cache cannot protect across crashes. |
| Startup | Historical pre-login KVM access failed before a graphical session granted access. A working desktop probe was misleading. | Probe from the intended service context. Do not change groups, enable lingering or assume an unlocked keychain. |
| Time | Earlier AMD/KVM clock drift coincided with timeouts. A reference-specific clock setting is present; current guest offset was not measured. | Compare elapsed clocks after wake. Do not transplant CPU flags. A typing signal is never a send receipt. |

## Windows is a separate problem

The prior Windows 10 design used WHPX, a native tray, a dispatcher, a mutex, separate monitor connections and a headless display endpoint. Its notes describe firmware mapping, interrupt and CPU feature faults, experimental guest changes, and unresolved persistence. They distinguish a 4 GiB installation configuration from a then-unverified 2 GiB runtime goal. These are warnings, not fixes to copy or evidence for Windows 11. A Windows guest running on Linux is also not a Windows host test.
