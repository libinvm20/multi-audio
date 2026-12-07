# MultiAudio

A Rust desktop audio mixer for Windows 10/11, designed around a Voicemeeter-style virtual input and multiple playback outputs.

## Select your own devices

MultiAudio does not require VB-CABLE specifically.

- **Capture from** lists all Windows recording endpoints, including VB-CABLE, Voicemeeter virtual recording endpoints, microphones and other available inputs.
- **Hardware Out** lists Windows playback endpoints, including physical devices and virtual playback endpoints such as Voicemeeter In 5 and Voicemeeter Input.
- **Show virtual devices** controls whether recognized virtual endpoints are included in the output list. It is enabled by default.
- Select one or more outputs, adjust gain/delay, then start routing.

The app tries to preselect CABLE Output, then a Voicemeeter input/capture endpoint, then the first available recording device. You can change this selection at any time.

## Current implementation

- Rust/egui desktop mixer UI.
- Enumerates Windows playback and recording endpoints through CPAL.
- Selectable recording source; no fixed dependency on VB-CABLE.
- Multi-output audio fanout with bounded per-output queues.
- Independent live gain controls and per-output start delay.
- Start/stop routing controls and device/format error messages.

## Current audio-engine limitations

This is an initial routing engine, not yet a full Voicemeeter replacement.

- Selected capture and playback endpoints currently need 32-bit float audio and matching sample rates. Configure Windows Sound > Properties > Advanced to use a common format (often 48000 Hz).
- Some driver endpoints may not expose a compatible format through CPAL. Choose another endpoint if that happens.
- Queue underruns can occur if a device is heavily loaded or has high latency.
- Delay is a start offset only. Adaptive clock drift correction, per-device acoustic latency measurement, resampling, and automatic Bluetooth latency calibration are not implemented.
- Advanced bus routing, EQ, compressor, mono/stereo controls and live level meters are future work.

## Build on Windows

Install Rust stable from https://rustup.rs/ and Visual Studio Build Tools with the C++ workload.

```powershell
cargo check
cargo test
cargo run
cargo build --release
```

Every push to main runs a Windows x64 build and uploads `MultiAudio.exe` as a GitHub Actions artifact. Version tags beginning with `v` trigger a GitHub Release.
