# FaceTime · Talk first, show only when asked

**Research target, not a working integration.** One incoming caller reaches one chosen personal agent. They can interrupt naturally, show the agent an object, then continue by voice. Video here means the caller’s camera as input, not an avatar or generated video. An agent can help configure this route; it cannot silently answer a call.

## Three independent proofs

| Boundary | Required evidence |
|---|---|
| FaceTime Audio | Written permission and supported APIs for incoming identity, acceptance, end, mute and two-way media on the exact endpoint. CallKit and LiveCommunicationKit document apps’ own services, not access to FaceTime streams [49, 68]. An invitation, notification or URL is insufficient. |
| FaceTime Video | A documented per-call remote camera state and access to that caller’s track, distinct from screen sharing. No window scraping, virtual button presses, camera inference from black pixels, private hooks or system-audio recording. Without a reliable signal, never enable video. |
| Agent | Opt-in adapter for `gpt-live-1.2` with full-duplex speech and live video input [69–70]. Keep the selected personal agent responsible for tools and policy. Validate the actual integration, not just a WebRTC demo. No provider fallback, mandatory AI account or Bluebox cloud. |

## From ring to hang-up

1. Match a verified caller to exactly one approved route. Decline an ambiguous match. Disclose the AI, provider, data flow, retention and cost before forwarding. Require participant agreement and owner policy. No recording. Recheck on participant changes.
2. Mint a short-lived, call-bound session. Keep long-term keys in the broker. Start voice only. For a video-capable session negotiate an inactive source up front (send-only H.264 transceiver, no track); an audio-only offer cannot simply add video later [70]. Keep tool calls off the audio path.
3. Only an affirmative camera signal **and** fresh video consent attach the authorized input. Show a persistent indicator. Unknown state, loss of signal, denial, camera-off or reconnection closes the gate. Advance the epoch, drop queued frames, detach the sender with `replaceTrack(null)` and release the local track. Audio continues if still authorized. Never silently reattach. Close the connection if detachment cannot be established.
4. Verify no new frames or video payload leave the sender while off. Distinguish transport control packets and bytes already in flight. Check provider usage separately, not from the mute icon. Previous frames can remain in context and buffered images can reach a delegated backend [70]. Explain this; offer a fresh audio-only session for a hard context break. Do not promise retroactive deletion.
5. On hang-up, revocation, route mismatch or loss of authority, stop affected streams before queue drain, cancel pending tools, invalidate credentials and discard buffers. Do not reconnect a caller automatically. Preserve iMessage independently.

## Acceptance before any release

Use timestamped synthetic speech and numbered frames with a local receiver, including a positive video interval. Run simultaneous talk, packet jitter, interruption, mute, camera toggle, stale callback, device swap, disconnect, sleep and denied re-entry. Count sender and receiver frames by epoch, including post-stop retries. Require zero unauthorized payload, zero wrong-route output and no retained media. Unobservable egress fails qualification.

Provisional budgets: p95 added one-way bridge delay at most 150 ms and interruption to local playback stop at most 250 ms. Measure network, model response and end-to-end delay separately. Use an approved, capped provider trial to reconcile audio-only versus sharing usage; do not infer charges. Require separate consented real FaceTime Audio and Video trials per platform. No approved endpoint means no FaceTime release, even if the model tests pass.
