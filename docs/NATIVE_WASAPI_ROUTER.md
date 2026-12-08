# Native WASAPI router architecture

MultiAudio's selected capture mode is native Windows shared-mode WASAPI loopback. VB-CABLE is optional and is not required.

## Signal path

1. Open a Windows render endpoint using WASAPI loopback capture semantics.
2. Capture the Windows audio-engine mix on a dedicated COM-initialized worker. Keep COM interfaces on that worker thread.
3. Fan captured PCM into bounded per-output queues. Each render endpoint owns its own ring buffer, resampler, gain, delay and telemetry.
4. Keep render callbacks real-time safe: no locks, allocations, logging or blocking waits.
5. Use buffer-fill feedback to adapt each output resampling ratio and correct independent hardware clock drift.

## Important routing constraint

Loopback captures the mix being rendered by one Windows endpoint. That endpoint is the source/monitor endpoint and already plays the original signal. The router must not send the captured mix back to the same endpoint, or it creates feedback/duplication. Other selected endpoints receive the mirrored stream. A fully virtual default playback endpoint would require a signed virtual audio driver; this project does not claim to provide one.

## Verification stages

- Stage A: native WASAPI loopback opens and reports capture errors clearly.
- Stage B: a deterministic test tone is captured and fanned out to a second endpoint.
- Stage C: multiple endpoints run with independent buffers and resampling.
- Stage D: adaptive drift and delay alignment are measured over sustained playback.
- Stage E: disconnect/reconnect and format changes recover without restarting the GUI.

Hardware playback tests must run on a Windows machine with real output devices. CI compilation alone is not evidence of audible playback or Bluetooth synchronization.
