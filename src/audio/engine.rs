use super::model::{AudioDevice, AudioStatus};
use anyhow::{anyhow, Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream};
use crossbeam_channel::{bounded, Sender};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

pub struct AudioEngine {
    status: AudioStatus,
    devices: Vec<AudioDevice>,
    capture_stream: Option<Stream>,
    output_streams: Vec<Stream>,
    master_volume: Arc<AtomicU32>,
}

impl Default for AudioEngine {
    fn default() -> Self {
        Self {
            status: AudioStatus::default(),
            devices: Vec::new(),
            capture_stream: None,
            output_streams: Vec::new(),
            master_volume: Arc::new(AtomicU32::new(1.0f32.to_bits())),
        }
    }
}

impl AudioEngine {
    pub fn status(&self) -> &AudioStatus { &self.status }
    pub fn devices_mut(&mut self) -> &mut [AudioDevice] { &mut self.devices }

    pub fn set_master_volume(&self, volume: f32) {
        self.master_volume.store(volume.clamp(0.0, 1.5).to_bits(), Ordering::Relaxed);
    }

    pub fn input_devices(&self) -> Vec<String> {
        #[cfg(windows)]
        {
            return cpal::default_host().input_devices().map(|items| {
                items.filter_map(|d| d.name().ok()).collect()
            }).unwrap_or_default();
        }
        #[cfg(not(windows))]
        Vec::new()
    }

    fn is_virtual_endpoint(name: &str) -> bool {
        let name = name.to_lowercase();
        ["voicemeeter", "vb-audio", "vb audio", "cable input",
         "cable output", "virtual audio", "virtual input", "virtual output"]
            .iter().any(|marker| name.contains(marker))
    }

    pub fn refresh_devices(&mut self, show_virtual: bool) -> Result<()> {
        #[cfg(windows)]
        {
            let host = cpal::default_host();
            let default_name = host.default_output_device().and_then(|d| d.name().ok());
            let mut found = Vec::new();
            for (index, device) in host.output_devices()?.enumerate() {
                let name = device.name().unwrap_or_else(|_| "Unknown Windows output".into());
                if !show_virtual && Self::is_virtual_endpoint(&name) { continue; }
                let id = format!("{index}:{name}");
                let lower = name.to_lowercase();
                let device_type = if Self::is_virtual_endpoint(&name) {
                    "Virtual audio endpoint"
                } else if lower.contains("bluetooth") || lower.contains("jbl") {
                    "Bluetooth"
                } else if lower.contains("hdmi") || lower.contains("displayport") || lower.contains("monitor") {
                    "HDMI / DisplayPort"
                } else if lower.contains("usb") || lower.contains("dac") {
                    "USB audio"
                } else if lower.contains("realtek") || lower.contains("speaker") || lower.contains("line") || lower.contains("headphone") {
                    "Built-in / AUX / Headphones"
                } else { "Other Windows playback endpoint" }.to_string();

                found.push(AudioDevice {
                    is_default: default_name.as_deref() == Some(name.as_str()),
                    id, name, selected: false, volume: 1.0,
                    volume_bits: Arc::new(AtomicU32::new(1.0f32.to_bits())),
                    manual_delay_ms: 0, device_type,
                });
            }
            self.devices = found;
            self.status.message = format!("Showing {} playback endpoint(s).", self.devices.len());
            Ok(())
        }
        #[cfg(not(windows))]
        {
            let _ = show_virtual;
            Err(anyhow!("MultiAudio currently supports Windows 10/11."))
        }
    }

    pub fn start(&mut self, input_name: &str) -> Result<()> {
        self.stop();
        #[cfg(windows)]
        {
            let selected: Vec<AudioDevice> = self.devices.iter().filter(|d| d.selected).cloned().collect();
            if selected.is_empty() { return Err(anyhow!("Select at least one output device.")); }
            if input_name.trim().is_empty() { return Err(anyhow!("Select an audio input device.")); }

            let host = cpal::default_host();
            let capture_device = host.input_devices()
                .context("Could not enumerate Windows recording devices")?
                .find(|d| d.name().map(|n| n == input_name).unwrap_or(false))
                .ok_or_else(|| anyhow!("Input device '{}' was not found. Refresh devices and select it again.", input_name))?;

            let input_supported = capture_device.default_input_config()
                .context("Could not read input format")?;
            if input_supported.sample_format() != SampleFormat::F32 {
                return Err(anyhow!("'{}' does not expose 32-bit float input. Select another input or change its Windows Advanced format.", input_name));
            }
            let input_config = input_supported.config();
            if input_config.channels == 0 || input_config.channels > 2 {
                return Err(anyhow!("'{}' must be configured for mono or stereo.", input_name));
            }
            let input_rate = input_config.sample_rate.0;

            let mut senders: Vec<Sender<Vec<[f32; 2]>>> = Vec::new();
            let mut output_streams = Vec::new();
            let mut rate_notes = Vec::new();

            for selected_device in selected {
                let device = host.output_devices()?.find(|d| d.name().map(|n| n == selected_device.name).unwrap_or(false))
                    .ok_or_else(|| anyhow!("Output '{}' disappeared. Refresh devices and try again.", selected_device.name))?;
                let supported = device.default_output_config()
                    .with_context(|| format!("Could not read format for {}", selected_device.name))?;
                if supported.sample_format() != SampleFormat::F32 {
                    return Err(anyhow!("'{}' does not expose 32-bit float output. Change its Windows playback format or choose another device.", selected_device.name));
                }
                let config = supported.config();
                if config.channels == 0 { return Err(anyhow!("'{}' reports an invalid channel count.", selected_device.name)); }
                let output_rate = config.sample_rate.0;
                if input_rate != output_rate {
                    rate_notes.push(format!("{}: {}→{} Hz", selected_device.name, input_rate, output_rate));
                }

                let (sender, receiver) = bounded::<Vec<[f32; 2]>>(32);
                senders.push(sender);
                let gain = selected_device.volume_bits.clone();
                let master = self.master_volume.clone();
                let channels = config.channels as usize;
                let ratio = input_rate as f64 / output_rate as f64;
                let mut pending = VecDeque::<[f32; 2]>::new();
                let mut phase = 0.0f64;
                let mut delay_remaining = output_rate as usize * selected_device.manual_delay_ms.max(0) as usize / 1000;

                let stream = device.build_output_stream(&config,
                    move |output: &mut [f32], _| {
                        while let Ok(block) = receiver.try_recv() { pending.extend(block); }
                        let device_volume = f32::from_bits(gain.load(Ordering::Relaxed)).clamp(0.0, 2.0);
                        let master_volume = f32::from_bits(master.load(Ordering::Relaxed)).clamp(0.0, 1.5);
                        let volume = device_volume * master_volume;

                        for frame in output.chunks_mut(channels) {
                            let (left, right) = if delay_remaining > 0 {
                                delay_remaining -= 1;
                                (0.0, 0.0)
                            } else {
                                let source_index = phase.floor() as usize;
                                if pending.len() > source_index + 1 {
                                    let a = pending[source_index];
                                    let b = pending[source_index + 1];
                                    let frac = (phase - source_index as f64) as f32;
                                    let sample = [
                                        a[0] + (b[0] - a[0]) * frac,
                                        a[1] + (b[1] - a[1]) * frac,
                                    ];
                                    phase += ratio;
                                    let consumed = phase.floor() as usize;
                                    let removable = consumed.min(pending.len().saturating_sub(1));
                                    for _ in 0..removable { pending.pop_front(); }
                                    phase -= removable as f64;
                                    (sample[0] * volume, sample[1] * volume)
                                } else {
                                    (0.0, 0.0)
                                }
                            }
                            /* else branch handled above */
                            if false {
                                (0.0, 0.0)
                            } else { unreachable!() };

                            if !frame.is_empty() {
                                frame[0] = if channels == 1 { (left + right) * 0.5 } else { left };
                            }
                            if frame.len() > 1 { frame[1] = right; }
                            for sample in frame.iter_mut().skip(2) { *sample = 0.0; }
                        }
                    },
                    |error| eprintln!("MultiAudio output stream error: {error}"), None)
                    .with_context(|| format!("Could not open output '{}'", selected_device.name))?;
                stream.play().with_context(|| format!("Could not start output '{}'", selected_device.name))?;
                output_streams.push(stream);
            }

            let input_channels = input_config.channels as usize;
            let capture = capture_device.build_input_stream(&input_config,
                move |input: &[f32], _| {
                    let mut stereo = Vec::with_capacity(input.len() / input_channels.max(1));
                    for frame in input.chunks(input_channels.max(1)) {
                        let left = frame.first().copied().unwrap_or(0.0);
                        let right = frame.get(1).copied().unwrap_or(left);
                        stereo.push([left, right]);
                    }
                    for sender in &senders { let _ = sender.try_send(stereo.clone()); }
                },
                |error| eprintln!("MultiAudio capture stream error: {error}"), None)
                .with_context(|| format!("Could not open input '{}'", input_name))?;
            capture.play().with_context(|| format!("Could not start input '{}'", input_name))?;

            self.output_streams = output_streams;
            self.capture_stream = Some(capture);
            self.status.running = true;
            self.status.message = if rate_notes.is_empty() {
                format!("Routing '{}' to {} output(s).", input_name, self.output_streams.len())
            } else {
                format!("Routing '{}' to {} output(s). Automatic sample-rate conversion: {}.", input_name, self.output_streams.len(), rate_notes.join(", "))
            };
            Ok(())
        }
        #[cfg(not(windows))]
        {
            let _ = input_name;
            Err(anyhow!("MultiAudio currently supports Windows 10/11."))
        }
    }

    pub fn stop(&mut self) {
        self.capture_stream = None;
        self.output_streams.clear();
        self.status.running = false;
        self.status.message = "Routing stopped".into();
    }
}
