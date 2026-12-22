# Setup | Choose a machine, not a hypervisor

No installer is available today. The following is the intended product flow. Only offer tested combinations. A blocked recipe should never prevent creation of another eligible one.

| Step | Normal path | If something is missing |
|---|---|---|
| New machine | Choose **Linux Small**, **Mint Desktop**, **Windows 11** or **macOS**. Explain disabled choices. | Offer a compatible architecture or profile. Never substitute silently. |
| Check | Resolve an approved platform, driver, license and volume before fetching media. | [Doctor](PLATFORMS.md) names one specific fix, whether a restart is needed and how to recheck. |
| Review | Suggest name, resources, pool and retention. Personal use by default. Agent access is a separate switch. | Show free versus required space, active grants, optional costs and rights. No unapproved host changes. |
| Prepare | Install verified components, cache verified media, create private storage, boot and report measured steps. | Pause, resume or cancel. Revalidate manifest, checksums, volume and machine identity after interruption. |
| Finish | Open desktop or connect to the named workspace when its own checks pass. | Show **Running · SSH not paired** or **Setup needs your input**, with one action. A closed viewer proves nothing. |

## How each guest becomes usable

- **Small Linux:** verify the publisher's signed checksum metadata, image architecture and version. Attach a per-instance NoCloud seed with unique instance ID, standard account and public key; no reusable password or host private key. Confirm actual boot, cloud-init completion and pinned SSH command. Disconnect and remove provisioning media. A failed package step resumes only if safe. [60][65]
- **Mint:** verify the official ISO. Use the real graphical installer until a documented unattended path passes. Do not assume a desktop ISO understands a cloud seed. Explain which steps remain. A desktop may be ready while SSH is off. A supported guest action must enable and pair SSH before agent use.
- **Windows:** obtain permitted Microsoft media, check architecture, edition, drivers, license, UEFI and durable virtual TPM. Use supported answer-file settings only where permitted; never embed reusable secrets or bypass required account flows. Eject installer and prove boot from the installed disk. Install and restrict guest OpenSSH Server with consent. Test a non-admin command after reboot. [57][62][66]
- **macOS:** check the separate terms and restore-model gates first. On eligible Apple silicon use the supported restore API, preserve machine-specific state and hand Setup Assistant to the human. Remote Login is opt-in; decline leaves a desktop-only machine. Messages is an additional choice, not required for a Mac VM. [55][63]

**Resume contract:** persist operation, stage, verified byte range, source validator, expected digest and owned paths. Resume only against the same strong validator. Restart a changed asset, not the installed machine. Unknown totals get a named stage, elapsed time and cancel, never invented progress. Verify the installed postcondition before replaying a stage. No coordinates, keystroke sequences, OCR, visual inference or fixed delays for any installer.

## Optional Messages enrollment only

| Stage | Bluebox does | Person does |
|---|---|---|
| Pair | Install a reviewed signed helper where permitted, bind a one-use enrollment and verify the logged-in session. | Confirm pairing or a privileged change if required. No SSH editing, shell, Homebrew or raw ports. |
| Sign in | Open a dedicated, visibly separate macOS display. Suspend capture and automation; wait for a coarse return signal. | Use genuine Apple UI, verification factors and Messages activation. Can defer. No imitation sign-in. |
| Permit | Explain the exact parent process needing database access. Test a schema-only check. Request Automation only for sending. | Approve Full Disk Access and relevant Automation prompts, or retain reduced capability. Contacts optional.[17] |
| Finish | Recheck each capability. Auto-detach the setup viewer on verified completion and safe focus release. If uncertain, allow ordinary window close without treating that as evidence. Return to the tray. | Show what works, what is untested and what to do next. Never send a test automatically. |
