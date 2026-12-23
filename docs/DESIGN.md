# Rune interface and interaction model

## Brand

Use **Facet** for Bluebox. The three-face blue cube replaces the **o** between the lowercase b and x. Keep the original outlines, colors, spacing and proportions. Do not add a second cube before the name. Use the [light-background wordmark](../assets/brand/bluebox-light.svg) or [dark-background wordmark](../assets/brand/bluebox-dark.svg). Use the [cube alone](../assets/brand/bluebox-icon.svg) for icon-only surfaces. The plain-text and accessible name is **Bluebox**.

## Main window · current design direction

Open [the resource study](Bluebox-Resources.html) locally. The [previous layout](Bluebox-Workspace.html) remains available for comparison. It is a standalone drawing and interaction reference, not a webview to ship. Keep the native Rust app small. No bottom strip, guest thumbnails, message previews or perpetual UI animations. Use a short tab bar, visible names for the four destinations and labeled icons with hover and keyboard hints for secondary actions.

- **Display:** only the guest surface, fit and focus actions in the header. Require a local native surface, not VNC. No transport has qualified yet. On tab exit, minimize, sleep or lost authority, release input, stop frame delivery, cancel repaint work, discard buffers and tear down the display lease. Never stop the communications service as a side effect. On return require a fresh authorized frame. Prove zero hidden frame delivery and idle wakeups from the viewer on each platform; hiding a widget is insufficient.
- **Info:** draw CPU, resident memory, disk I/O and network history only here. Show the application and its VM together against a muted system total, not a stacked sum. Keep machine details compact. A chart expands inside Info; Escape returns. Label the scope and observation window, keep unknown values distinct from zero and never extrapolate missing samples. Separate health from communication readiness. Reveal identifiers and port numbers on hover or keyboard focus; copy only on explicit action. The arrow opens the matching group in Settings.
- **Settings:** separate immediate preferences from pending restart changes. Validate ports and confirm restart. Model and serial selectors here are illustrative fixtures only, not permission to alter an enrolled identity.
- **Agents:** deny by default. Keep runtime control, diagnostics, monitoring, replies, call audio and camera separate. Scope and expire each grant. The study can only review and clear drafts. It grants nothing.

The older studies predate the Facet selection. Their logo picker is for comparison only, not part of the product.

### Measurement and retention target

Use host-wide units and the same interval for both lines. Include the runtime once, not guest counters added to its host process. CPU is a share of total capacity. Avoid double-counting shared memory; disk reads + writes and received + sent bytes are rates. Avoid counting the same traffic at a tunnel and physical interface. If attribution cannot be established, report unavailable rather than substitute system totals. No payloads, addresses, titles or message history in samples.

Keep second samples for 15 minutes, then use a fixed week of minute means with a per-minute application peak, its second offset and the host reading at that instant. Preserve gaps and coverage explicitly in a native implementation. Hover shows local time and both series. An event is a contiguous run of threshold-exceeding buckets, not an inferred cause. The weekly chart labels one peak per two-hour bin but retains all event navigation. See [simulation checks and limits](../evidence/RESOURCES.md).

## Compact status surface · existing native preview

**Quick status only.** One quiet title bar, a status symbol plus text, a short consequence and the next useful action. No chat previews, device dashboard or live statistics. Show connection and actual message proof separately. The tray menu opens Bluebox, starts or stops, restarts with confirmation, opens macOS, opens settings and quits the manager without stopping the runtime.

## Native implementation plan

Use a plain Rust state snapshot and keyed `view` returning Rune elements. Derive controls from capabilities, not process state. Feed asynchronous changes through a reducer; reject replies from old epochs. Use the native kit for buttons, toggles, progress, fields and dialogs, stable labels for automation, and a narrow status presenter shared with the tray. No service work in the frame loop. The reviewed Todo example demonstrates keyed state and the settings example supplies a scripted interaction pattern.[13][32]

| Concern | Design and verification |
|---|---|
| Surface | Use a 372 × 242 logical pixel minimum with 20-pixel side insets and 4/8 spacing rhythm. OS text face, 13–14 body, 15 title, restrained blue action. Follow system theme and reduced motion. Wrap before shrinking. |
| Desktop | Rune already provides Windows notification icons and Linux StatusNotifierItem. Detect host loss. Wayland visibility setter is a no-op at this pin: recreate the window instead of assuming hide works. Offer launcher and CLI recovery.[14][15] |
| Rendering | Inspect layout, text shaping and paint output at mixed DPI. Test DX12 and Vulkan, device loss and fallback. Check keyboard order and real UI Automation and AT-SPI behavior, not just the tree. Prefer a narrow platform adapter over replacing Rune.[13] |
| Settings | Live: appearance, diagnostic level, grants and CLI integration. Next session: startup and background policy. Restart: RAM and vCPU. Offline: disk relocation and growth. Resolution only when supported. Separate updates and recovery. |

## Sign-in is a trust boundary

Start with a separate native viewer, never a simulated login. A future embedded display must prove origin, exclusive focus, no overlay injection, no shared clipboard and zero retained pixels. Isolate the viewer from messages and suspend automation. Advance on verified state changes without a completion button. Close an onboarding lease automatically only on positive evidence and safe input release; an explicit viewer stays open. Never rely on screen recognition of account state. The HTML studies are design artifacts, not application UI.

## Earlier three-tab study · superseded, not implemented in Rune

Open [the interactive layout](Bluebox-Window.html) offline. The main window gives the display most of the space, with connection state and configuration alongside. On narrow windows those details move below. Desktop can hide or expand the illustration. Agents explains distinct permissions. Settings previews appearance and resource choices without applying them. Keep the compact surface for quick status from the tray, without guest pixels.

A live implementation would attach only on request, release input and stop drawing on detach, and keep sign-in in the separate trusted viewer. The static landscape demonstrates layout only. See [study checks](../evidence/WINDOW.md).

## Compact status preview

The [current window](../evidence/motion.png) keeps the two status rows and compact frame from the [first compact preview](../evidence/compact.png). The [older window](../evidence/window.png) is preserved. OpenCode’s desktop workspace uses Rune [74]; borrow its small type hierarchy, short rows and quiet surfaces, not its identity or editor layout. Keep our reviewed pin. No chat text, graph or machine switcher.

Keep the status rows still. Tint controls on hover and compress them to 96% on press. Turn only the glyphs, not their labels. Reveal the incoming note or details from 5 pixels below with a fade; discard the outgoing text immediately so a reversal never stacks two readings. Switch theme colors together for contrast. Reduced motion removes the offset, fade and press depth and commits toggles immediately. No idle loop. See [native checks](../evidence/MOTION.md).

| Future situation | Primary information and action |
|---|---|
| Cannot proceed | Specific blocker first. Offer details, not an install button. |
| Human needed | Explain the one missing approval. Open the genuine system interface. |
| Listening only | “Monitoring on · sending unverified.” No test traffic. |
| Call | Named agent locally, audio status, camera sharing indication, immediate stop and hang up. Never imply camera access from a video invitation. |
| Interrupted | Keep the working channel visible. Resume only the failed step. |

Tray target: Open, Start/Stop, Restart, Show macOS, Settings, Quit interface. Offer a command fallback without a tray host. An explicit stop is separate from close. Advanced settings cover [memory](STORAGE.md), CPU, disk, display, startup, CLI, updates and diagnostics.