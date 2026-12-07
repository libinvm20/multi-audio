# MultiAudio

Rust-based Windows 10/11 desktop application for choosing multiple Windows playback devices.

## Device selection

The picker enumerates all active Windows output/render endpoints, not only Bluetooth. Depending on the hardware and drivers, it includes built-in speakers, AUX/line-out, headphones, USB DACs, HDMI/DisplayPort monitors, Bluetooth speakers/headsets, docks and virtual playback endpoints. Only active devices that Windows exposes as render endpoints can be listed.

## Current status

The Rust GUI and output-device enumeration are implemented. Live system-wide routing and synchronized playback are not yet implemented. The Start action intentionally reports this limitation instead of pretending that simultaneous playback calls are synchronized.

Remaining audio-engine work:
- WASAPI loopback capture of the Windows shared audio mix.
- A WASAPI render client and bounded PCM queue per selected endpoint.
- One timestamped timeline shared by all output streams.
- IAudioClock playback-position tracking and adaptive drift correction.
- Per-device latency calibration. Driver-reported latency is not an acoustic measurement.
- Device removal/reconnect handling and independent gain controls.

## Build on Windows

Install Rust stable from https://rustup.rs/ and Visual Studio Build Tools with the C++ workload.

```powershell
cargo check
cargo test
cargo run
cargo build --release
```

Every push to main runs a Windows x64 build and uploads `MultiAudio.exe` as a GitHub Actions artifact. Version tags beginning with `v` trigger a GitHub Release.
