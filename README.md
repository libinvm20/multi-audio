# MultiAudio

Rust-based Windows 10/11 desktop application scaffold for routing the Windows system mix to multiple audio output devices.

## Current status

The Rust GUI and output-device enumeration are implemented. System-wide audio routing and true synchronization are not yet implemented. The Start action intentionally reports this limitation rather than pretending that simultaneous playback calls provide synchronization.

Required next audio-engine stages:

- WASAPI loopback capture of the Windows shared audio mix.
- One WASAPI render client and bounded PCM queue per selected endpoint.
- A common timestamped playback timeline.
- IAudioClock position tracking and adaptive drift correction.
- Per-device latency calibration. Driver-reported latency is not an acoustic measurement.
- Device removal/reconnect recovery and independent volume.

## Build on Windows

Install Rust stable from https://rustup.rs/ and Visual Studio Build Tools with the C++ workload.

```powershell
cargo check
cargo test
cargo run
cargo build --release
```

Every push to main runs a Windows x64 build and uploads MultiAudio.exe as an Actions artifact. Pushing a version tag such as v0.1.0 publishes a GitHub Release.
