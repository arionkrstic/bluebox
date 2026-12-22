# Where a machine can run

**Targets, not current support.** Host = computer running Bluebox. Guest = system inside a machine. Qualify a precise host release, CPU family, instruction set, driver, guest image and access mode. A successful Linux build says nothing about a Windows guest. KVM on Linux, WHPX on Windows and HVF or Virtualization.framework on macOS are driver candidates, not support claims. [7][54][67] Do not silently substitute emulation.

| Initial host | Linux guest | Windows guest | macOS guest |
|---|---|---|---|
| Mint / Ubuntu, x86-64 | First: Debian cloud, then Mint Xfce | Windows 11 x64 candidate | Blocked on ordinary PCs |
| Windows 11, x64 | Debian x64 first; Mint separate | Windows 11 x64 candidate | Blocked on ordinary PCs |
| macOS, Apple silicon | Debian arm64 first; no assumption about x64 Mint | Windows 11 Arm research only | Compatible Apple restore image, conditional |

Linux arm64, Windows on Arm hosts, Intel Mac hosts and cross-architecture emulation need independent review. Do not present an x64 ISO as native on Apple silicon. A disabled choice names the reason and offers an eligible alternative, not a silent OS change.

## One doctor, different evidence

Run inexpensive checks before any download; an active probe needs an explicit setup action. Return a stable code, observation source and age, certainty, affected profiles, one action and whether a reboot is needed. Recheck from the actual owner after consent, sign-in, reboot or resume. Never modify firmware.

| Evidence | Result and next action |
|---|---|
| Virtualization extensions available and accelerator works | Continue. Never suggest a firmware change based on a conflicting single flag. |
| Known physical x86 host, supported CPU, explicit firmware-disabled evidence and no working hypervisor | `firmware_off` — enable Intel Virtualization Technology (VT-x) or AMD SVM Mode (AMD-V) in UEFI. Link manufacturer guidance only for a verified model. Save setup and offer **Check again** after reboot. |
| CPU flags missing, nested VM or conflicting evidence | `unknown` or `nested_unavailable` — explain that the outer host or policy may hide virtualization. Do not diagnose a BIOS setting from a missing device. |
| Linux KVM | Distinguish missing device, driver state and access denied. Check service context, KVM API version and a disposable accelerated start. Permission denial points to approved device access, not BIOS. [51] |
| Windows WHPX | Combine processor capabilities, SLAT, firmware indication, Windows Hypervisor Platform feature state, pending reboot, WHvGetCapability and guest launch. Distinguish feature absent from hypervisor inactive. Offer a consented native feature install only for the selected provider. [52][53] |
| macOS | Check architecture, OS, signed app entitlement, framework support and configuration validation. For macOS guests validate the restore model and requirements. No PC BIOS instructions. [54][55] |
| Low memory, absent volume or wrong image | Show the shortfall or mismatch. Choose a smaller approved recipe, reconnect the right drive or change destination. No fallback to the system disk. |

Do not ask for VT-d, IOMMU, Secure Boot changes or security-feature removal for basic guests. Guest Secure Boot and virtual TPM requirements are separate. Never ask an agent to approve a host change.

## Profiles worth qualifying

- **Linux Small:** test a signed Debian cloud image, 1 vCPU, 1 GiB RAM and 16 GiB grow-on-write disk. Headless SSH, no desktop. Compare 2 GiB for updates and real work. Treat the smaller tier as a target until measured.
- **Mint Desktop:** start with Xfce x64, 4 GiB and 32 GiB disk; test 2 GiB separately. Mint 22.3 lists 2 GB minimum; 4 GiB is our proposed starting point. Do not advertise 1 GiB Mint. [56]
- **Windows 11:** check exact host CPU and edition, compatible UEFI, Secure Boot capability, persistent vTPM 2.0, at least two virtual processors, 4 GB RAM and 64 GB storage, drivers and valid license. Respect setup and account requirements. No bypass. [57]
- **macOS:** eligible Apple hardware and use only. Use the compatible restore image’s actual minima. Do not reuse the earlier 2 GiB messaging experiment as a platform default. Neither iCloud access nor a boot proves Messages. [1–3][55][58]
