# Rune interface and interaction model

**A status window first.** One quiet title bar, a status symbol plus text, a short consequence and the next useful action. No chat previews, device dashboard or live statistics. Show connection and actual message proof separately. The tray menu opens Bluebox, starts or stops, restarts with confirmation, opens macOS, opens settings and quits the manager without stopping the runtime.

## Native implementation plan

Use a plain Rust state snapshot and keyed `view` returning Rune elements. Derive controls from capabilities, not process state. Feed asynchronous changes through a reducer; reject replies from old epochs. Use the native kit for buttons, toggles, progress, fields and dialogs, stable labels for automation, and a narrow status presenter shared with the tray. No service work in the frame loop. The reviewed Todo example demonstrates keyed state and the settings example supplies a scripted interaction pattern.[13][32]

| Concern | Design and verification |
|---|---|
| Surface | Aim for 400 logical pixels wide with 24-pixel inset and 4/8 spacing rhythm. OS text face, 14–15 body, 20–22 title, restrained blue action. Follow system theme and reduced motion. Wrap before shrinking. |
| Desktop | Rune already provides Windows notification icons and Linux StatusNotifierItem. Detect host loss. Wayland visibility setter is a no-op at this pin: recreate the window instead of assuming hide works. Offer launcher and CLI recovery.[14][15] |
| Rendering | Inspect layout, text shaping and paint output at mixed DPI. Test DX12 and Vulkan, device loss and fallback. Check keyboard order and real UI Automation and AT-SPI behavior, not just the tree. Prefer a narrow platform adapter over replacing Rune.[13] |
| Settings | Live: appearance, diagnostic level, grants and CLI integration. Next session: startup and background policy. Restart: RAM and vCPU. Offline: disk relocation and growth. Resolution only when supported. Separate updates and recovery. |

## Sign-in is a trust boundary

Start with a separate native viewer, never a simulated login. A future embedded display must prove origin, exclusive focus, no overlay injection, no shared clipboard and zero retained pixels. Isolate the viewer from messages and suspend automation. Advance on verified state changes without a completion button. Close an onboarding lease automatically only on positive evidence and safe input release; an explicit viewer stays open. Never rely on screen recognition of account state. The HTML studies are design artifacts, not application UI.
