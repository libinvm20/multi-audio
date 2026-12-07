use super::model::{AudioDevice, AudioStatus};
use anyhow::{anyhow, Result};

#[derive(Default)]
pub struct AudioEngine {
    status: AudioStatus,
    devices: Vec<AudioDevice>,
}

impl AudioEngine {
    pub fn status(&self) -> &AudioStatus { &self.status }
    pub fn devices_mut(&mut self) -> &mut [AudioDevice] { &mut self.devices }

    /// Enumerate every active playback endpoint on the Windows audio host.
    /// This includes built-in speakers, AUX/line-out, USB, HDMI/DisplayPort,
    /// Bluetooth, docks, and virtual endpoints exposed as render devices.
    pub fn refresh_devices(&mut self) -> Result<()> {
        #[cfg(windows)]
        {
            use cpal::traits::{DeviceTrait, HostTrait};
            let host = cpal::default_host();
            let default_name = host.default_output_device().and_then(|d| d.name().ok());
            let mut found = Vec::new();

            for (index, device) in host.output_devices()?.enumerate() {
                let name = device.name().unwrap_or_else(|_| "Unknown Windows output".into());
                // CPAL 0.15 does not expose a stable Device::id() API. Keep a
                // display-session key here; refresh re-enumerates current endpoints.
                let id = format!("{index}:{name}");
                let lower = name.to_lowercase();
                let device_type = if lower.contains("bluetooth") || lower.contains("jbl") {
                    "Bluetooth"
                } else if lower.contains("hdmi") || lower.contains("displayport") || lower.contains("monitor") {
                    "HDMI / DisplayPort"
                } else if lower.contains("usb") || lower.contains("dac") {
                    "USB audio"
                } else if lower.contains("realtek") || lower.contains("speaker") || lower.contains("line") || lower.contains("headphone") {
                    "Built-in / AUX / Headphones"
                } else {
                    "Other Windows playback endpoint"
                }.to_string();

                found.push(AudioDevice {
                    is_default: default_name.as_deref() == Some(name.as_str()),
                    id,
                    name,
                    selected: false,
                    volume: 1.0,
                    manual_delay_ms: 0,
                    device_type,
                });
            }

            self.devices = found;
            self.status.message = format!(
                "Found {} active Windows playback endpoint(s).",
                self.devices.len()
            );
            Ok(())
        }
        #[cfg(not(windows))]
        {
            Err(anyhow!("MultiAudio currently supports Windows 10/11."))
        }
    }

    pub fn start(&mut self) -> Result<()> {
        let count = self.devices.iter().filter(|device| device.selected).count();
        if count == 0 {
            return Err(anyhow!("Select at least one Windows output device."));
        }
        Err(anyhow!("Live WASAPI system-audio routing is not implemented in this build yet."))
    }

    pub fn stop(&mut self) {
        self.status.running = false;
        self.status.message = "Stopped".into();
    }
}
