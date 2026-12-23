# Bluebox · One status window for iMessage

Build for someone who wants to text an assistant from their phone, not administer a computer. On Windows 11 or Linux, open Bluebox, see what works, and close it without interrupting messages. The desktop is a control surface, not a chat archive. A personal agent should be able to guide setup without gaining a shell.

**The call we want.** A person calls their usual agent, speaks over it to correct a detail, turns on the camera to show a confusing appliance, then switches the camera off and continues by voice. No new video should reach the model while the camera is off. Neither changing modality nor a helper failure may route the caller to another agent.

## What ships together

| Decision | Consequence |
|---|---|
| iMessage first | A confirmed receive path does not promise send. Show the narrowest true status. FaceTime failure must not break messaging. |
| One macOS runtime | No OS marketplace, workspace creation, remote shell or machine list. Linux and Windows need independent host tests. |
| 3 GiB standard; 2 GiB for messaging | Verify the actual allocation after restart. Offer a warned lower custom value. Measure total host cost separately. |
| Local by default | No AI service required. Explicitly approve each client, role and external media destination. |
| Native Rune | Quiet status rows, keyboard controls, one next action. Keep the viewer and owner independent. |

## What can advance now

The source preview checks the host and displays its limits. The [reference](REFERENCE.md) and [Linux lab](../evidence/LAB.md) justify testing a headless owner, not a claim of Apple support. Next, exercise [the offline setup contract](TESTING.md) through refusal, human handoff, resumed authorization and revocation. No guest or paid endpoint needed.

**Two independent blockers.** Standard Apple terms reviewed here do not provide a general no-Mac PC provisioning path. Stop before acquiring media. Separately, establish a permitted FaceTime endpoint with real control, duplex sound and a trustworthy camera signal. Do not substitute a physical Mac or a different calling service without an explicit decision. See [rights](DECISIONS.md), [calls](CALLS.md) and [alternatives](COMPARISON.md).
