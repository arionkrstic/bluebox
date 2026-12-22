# Rune | The machine list is home

**Personal first.** Empty state: “Create a computer for a task.” One **New machine** action. Returning users see one compact row per machine with its name, purpose, state and next action. Keep inactive machines quiet. No graphs, command transcript or security settings on the home screen. A machine with a lease shows who has access and until when.

```text
Bluebox                                      + New

Build box        Linux · Agent until 14:30   Manage
Mint desk        Desktop ready                Open
Windows test     Stopped                     Start
```

Illustrative layout, not a screenshot. **New** opens a short system picker, then a review sheet with the suggested size and drive. Show memory, on-disk cost and cap in different rows. Hide CPU, media details, firmware, network and display settings until requested. No hypervisor selector by default. A final confirmation for an agent names the exact authority and expiration; **Revoke now** remains visible.

| State | Primary copy | Action |
|---|---|---|
| Confirmed firmware block | “Enable SVM Mode in UEFI, then restart. Your setup is saved.” | View steps |
| Unknown cause | “Hardware acceleration isn't available. We couldn't confirm why.” | Review checks |
| Volume missing | “Reconnect the drive holding Mint desk. Your machine hasn't moved.” | Check again |
| Pairing pending | “Windows is running. Agent access is off.” | Pair SSH |
| Uncertain stop | “Still waiting for the machine to shut down. No replacement started.” | Inspect |

Tray or Mac menu bar: open, choose machine, start, stop, restart, open display, manage access, settings, quit manager. Show target name before disruptive actions. Closing windows releases only their own viewer. A stopped machine can keep its files. Offer cancel and keyboard access on every setup screen. Test VoiceOver and menu-bar recovery on macOS in addition to the Windows and Linux checks.

## Native implementation plan

Use a plain Rust state snapshot and keyed `view` returning Rune elements. Derive controls from capabilities, not process state. Feed asynchronous changes through a reducer; reject replies from old epochs. Use the native kit for buttons, toggles, progress, fields and dialogs, stable labels for automation, and a narrow status presenter shared with the tray. No service work in the frame loop. The reviewed Todo example demonstrates keyed state and the settings example supplies a scripted interaction pattern.[13][32]

| Concern | Design and verification |
|---|---|
| Surface | Aim for 400 logical pixels wide with 24-pixel inset and 4/8 spacing rhythm. OS text face, 14–15 body, 20–22 title, restrained blue action. Follow system theme and reduced motion. Wrap before shrinking. |
| Desktop | Rune already provides Windows notification icons and Linux StatusNotifierItem. Detect host loss. Wayland visibility setter is a no-op at this pin: recreate the window instead of assuming hide works. Offer launcher and CLI recovery.[14][15] |
| Rendering | Inspect layout, text shaping and paint output at mixed DPI. Test DX12 and Vulkan, device loss and fallback. Check keyboard order and real UI Automation and AT-SPI behavior, not just the tree. Prefer a narrow platform adapter over replacing Rune.[13] |
| Settings | Live: appearance, diagnostic level, grants and CLI integration. Next session: startup and background policy. Restart: RAM and vCPU. Offline: disk relocation and growth. Resolution only when supported. Separate updates and recovery. |

## Sign-in is a trust boundary

Start with a separate native viewer, never a simulated login. A future embedded display must prove origin, exclusive focus, no overlay injection, no shared clipboard and zero retained pixels. Isolate the viewer from messages and suspend automation. Advance on verified state changes without a completion button. Close an onboarding lease automatically only on positive evidence and safe input release; an explicit viewer stays open. Never rely on screen recognition of account state. The [earlier Messages HTML studies](Bluebox-studies.html) are design artifacts, not application UI.
