# MultiAudio

A small Windows 10 desktop app that sends one audio file to several selected playback devices at once (for example, wired AUX speakers and a Bluetooth speaker).

## Run

1. Install the .NET 8 SDK on Windows.
2. Open `MultiAudio.csproj` in Visual Studio, or run `dotnet run` from this directory.
3. Check the output devices to use, choose an audio file, and press **Play**.

The app uses NAudio and Windows shared-mode audio output. Audio is copied to each selected device from one decoded stream, so playback starts together as closely as Windows allows. Bluetooth and other devices have different hardware/driver latency and clock rates, so this is not guaranteed to be sample-accurate synchronization; a small audible offset may remain, and may vary by device. This is a basic local-file playback prototype, not a system-wide audio router.
