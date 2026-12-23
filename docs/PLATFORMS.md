# Two host targets, one macOS release at a time

Linux Mint and Ubuntu x86-64 with KVM, and Windows 11 x64 with WHPX, require independent Intel and AMD qualification. No macOS host edition. A Linux guest may be used only as an inert lab fixture. Hardware compatibility does not resolve [rights](DECISIONS.md). No target is approved for no-Mac provisioning.

## Version chooser · proposed, not installation options today

Show the exact build, host, helper and imsg versions, security support, eligibility, measured footprint and test date. Compare native Messages behavior, Bluebox read/watch/send, agent mutations, FaceTime Audio and video input separately. Do not make an unsupported release selectable or rank unknown costs.

| macOS family | Evidence for comparison | Bluebox status |
|---|---|---|
| 13 Ventura | Native edit / undo available for eligible iMessages [71]. Below the macOS 14 minimum of our imsg pin [73]. | Exclude. |
| 14 Sonoma | One uncontrolled reference sample at 2 GiB. Native edit and undo supported. | Benchmark candidate, not a proven lightweight winner. |
| 15 Sequoia | Candidate for newer formatting features; advanced imsg bridge functions are not the baseline. | Cost, stability and effective permissions unverified. |
| 26 Tahoe | Recheck helper and database compatibility, security maintenance and hardware requirements. | No inherited pass. |
| 27 | Require new architecture, media, OS and service qualification before eligibility. | Unqualified; never select merely for recency. |

All candidate builds: no supported Bluebox edit/undo or agent call path demonstrated. Compare measured idle and peak cost on matching hardware. Offer a suggested build only among maintained, permitted, tested combinations. Changing release is an offline migration with backup, space check and explicit consent. Recheck security, schema, grants, activation and monitoring after updates. Never silently downgrade user data.

## One doctor, different evidence

Run inexpensive checks before any download; an active probe needs an explicit setup action. Return a stable code, observation source and age, certainty, affected capabilities, one action and whether a reboot is needed. Recheck from the actual owner after consent, sign-in, reboot or resume. Never modify firmware.

| Evidence | Result and next action |
|---|---|
| Virtualization extensions available and accelerator works | Continue. Never suggest a firmware change based on a conflicting single flag. |
| Known physical x86 host, supported CPU, explicit firmware-disabled evidence and no working hypervisor | `firmware_off` — enable Intel Virtualization Technology (VT-x) or AMD SVM Mode (AMD-V) in UEFI. Link manufacturer guidance only for a verified model. Save setup and offer **Check again** after reboot. |
| CPU flags missing, nested VM or conflicting evidence | `unknown` or `nested_unavailable` — explain that the outer host or policy may hide virtualization. Do not diagnose a BIOS setting from a missing device. |
| Linux KVM | Distinguish missing device, driver state and access denied. Check service context, KVM API version and a disposable accelerated start. Permission denial points to approved device access, not BIOS. [51] |
| Windows WHPX | Combine processor capabilities, SLAT, firmware indication, Windows Hypervisor Platform feature state, pending reboot, WHvGetCapability and guest launch. Distinguish feature absent from hypervisor inactive. Offer a consented native feature install only for the selected provider. [52][53] |
| Low memory, absent volume or wrong image | Show the shortfall or mismatch. Choose a verified allocation, reconnect the right drive or change destination. No fallback to the system disk. |

Do not ask for VT-d, IOMMU, Secure Boot changes or security-feature removal for this runtime. Never ask an agent to approve a host change.
