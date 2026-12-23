# Alternatives · Start with communications

**Closest setup reference: imessage-box. Closest interface for agents: imsg.** Evaluate the ability to contact a personal agent, not the number of guest templates. These are source and documentation findings. We did not operate third-party servers or place calls. Numbers refer to [the source register](SOURCES.md).

| Approach | What it solves | Decision for Bluebox |
|---|---|---|
| imessage-box [37–38] | A Linux/KVM setup script for a headless macOS and BlueBubbles environment. Describes checkpoints and resource failures. | Study recovery and CPU attribution. Do not inherit login automation or weakened protections. No Windows conclusion. |
| BlueBubbles [21] | A macOS messaging server with clients, notification and relay options. | Compare group and permission UX. Avoid requiring remote proxy or push infrastructure. Private features do not set our baseline. |
| AirMessage [22] | Mac server and remote client separation. | Useful for understanding reconnection. A physical Mac changes the audience and needs an explicit decision. |
| imsg [16–19, 72–73] | CLI, watch events and RPC next to Messages. | Pin in the guest, keep the host thin. No promise of protected-mode edit or unsend, FaceTime control or automatic consent. |
| CallKit / LiveCommunicationKit [49, 68] | System integration for calling apps. | Not evidence that an agent can answer FaceTime or access its tracks. Do not substitute a different app’s voice call. |
| GPT-Live-1.2 [69–70] | Conversational speech while listening and optional live visual input. | Candidate for the approved agent side only. Does not provide FaceTime access. |

## What we will not build

Nido, App Sandbox, VM Harness, Multipass and Quickemu were compared in the [earlier study](../evidence/REPLAN.md) for generic machine creation. Containers and VM managers already cover agent workspaces. None of those workflows answers the rights, activation, permissions or camera-state questions. Stop the general backend bake-off. Use direct QEMU control for one disposable lifecycle fixture only; revisit libvirt solely for a demonstrated ownership problem. Preserve the [implementation research](UPSTREAM.md).
