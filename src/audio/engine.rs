use super::model::{AudioDevice, AudioStatus};
use anyhow::{anyhow, Result};

#[derive(Default)]
pub struct AudioEngine {
    status: AudioStatus,
    devices: Vec<AudioDevice>,
}

impl AudioEngine {
    pub fn status(&self) -> &AudioStatus { &self.status }
    pub fn devices(&self) -> &[AudioDevice] { &self.devices }
    pub fn devices_mut(&mut self) -> &mut [AudioDevice] { &mut self.devices }

    pub fn refresh_devices(&mut self) -> Result<()> {
        #[cfg(windows)]
        {
            use cpal::traits::{DeviceTrait, HostTrait};
            let host = cpal::default_host();
            let default_id = host.default_output_device().and_then(|d| d.id().ok()).map(|id| id.to_string());
            let mut found = Vec::new();
            for dev in host.output_devices()? {
                let name = dev.name().unwrap_or_else(|_| "Unknown output".into());
                let id = dev.id()?.to_string();
                found.push(AudioDevice { is_default: default_id.as_deref() == Some(id.as_str()), id, name, selected: false, volume: 1.0, manual_delay_ms: 0 });
            }
            self.devices = found;
            self.status.message = format!("Found {} active output device(s).", self.devices.len());
            Ok(())
        }
        #[cfg(not(windows))]
        { Err(anyhow!("MultiAudio currently supports Windows 10/11.")) }
    }

    pub fn start(&mut self) -> Result<()> {
        let count = self.devices.iter().filter(|d| d.selected).count();
        if count == 0 { return Err(anyhow!("Select at least one output device.")); }
        Err(anyhow!("Live WASAPI system-audio routing is not implemented in this build yet."))
    }

    pub fn stop(&mut self) { self.status.running = false; self.status.message = "Stopped".into(); }
}
