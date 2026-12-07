# MultiAudio

A Rust desktop audio mixer for Windows 10/11, designed around a Voicemeeter-style virtual input and multiple hardware outputs.

## How it works

MultiAudio uses the existing **VB-Audio VB-CABLE** virtual audio driver rather than installing a custom kernel driver.

1. Install VB-CABLE from https://vb-audio.com/Cable/ and restart Windows.
2. Set **CABLE Input** as the Windows default playback device (or route individual applications to it).
3. MultiAudio captures **CABLE Output** as its virtual input.
4. Select playback endpoints and start routing to send audio to all selected outputs.

VB-CABLE is a third-party donationware driver. It is not bundled with this repository. See https://vb-audio.com/Services/licensing.htm for its terms.

## Device list

- By default, common software endpoints are hidden from the Hardware Out list. This keeps the list focused on physical devices such as JBL Stereo, JBL Hands-Free, Realtek, USB and HDMI outputs.
- Enable **Show virtual devices** to also display Voicemeeter, VB-CABLE and other software endpoints.
- Filtering is name-based for known virtual-driver names; it is not a definitive hardware authenticity test.

## Current implementation

- Rust/egui desktop mixer UI.
- Enumerates Windows playback endpoints through CPAL.
- Detects the VB-CABLE recording endpoint.
- Captures stereo 32-bit float audio from CABLE Output.
- Fans audio out to multiple selected playback devices using bounded per-output queues.
- Independent live gain controls.
- Per-output positive start delay (applied when routing starts).
- Start/stop routing controls and useful format/device error messages.

## Current audio-engine limitations

This is an initial routing engine, not yet a full Voicemeeter replacement.

- CABLE Output and selected outputs currently need 32-bit float audio and the same sample rate. Configure their Windows Sound > Properties > Advanced formats to a common rate (usually 48000 Hz).
- Queue underruns can occur if a device is heavily loaded or has high latency.
- Delay is a start offset only. Adaptive clock drift correction, per-device acoustic latency measurement, resampling, and automatic Bluetooth latency calibration are not implemented.
- Advanced bus routing, EQ, compressor, mono/stereo controls and live level meters are future work.
- The VB-CABLE driver must be installed separately by the user.

## Build on Windows

Install Rust stable from https://rustup.rs/ and Visual Studio Build Tools with the C++ workload.

```powershell
cargo check
cargo test
cargo run
cargo build --release
```

Every push to main runs a Windows x64 build and uploads `MultiAudio.exe` as a GitHub Actions artifact. Version tags beginning with `v` trigger a GitHub Release.
