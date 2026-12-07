use crate::audio::AudioEngine;
use eframe::egui;
use std::sync::atomic::Ordering;

pub struct MultiAudioApp {
    engine: AudioEngine,
    error: Option<String>,
    show_virtual_devices: bool,
    selected_input: String,
    master_volume: f32,
}

impl Default for MultiAudioApp {
    fn default() -> Self {
        let mut engine = AudioEngine::default();
        let error = engine.refresh_devices(true).err().map(|e| e.to_string());
        // First-run defaults: select physical playback devices, but never route
        // back into VB-CABLE/Voicemeeter or the low-quality Bluetooth hands-free profile.
        for device in engine.devices_mut() {
            let name = device.name.to_lowercase();
            let virtual_endpoint = ["voicemeeter", "vb-audio", "vb audio", "cable input", "cable output", "virtual audio"]
                .iter().any(|marker| name.contains(marker));
            let hands_free = name.contains("hands-free") || name.contains("hands free") || name.contains("headset microphone");
            device.selected = !virtual_endpoint && !hands_free;
        }
        let inputs = engine.input_devices();
        let selected_input = inputs.iter()
            .find(|name| name.to_lowercase().contains("cable output"))
            .or_else(|| inputs.iter().find(|name| name.to_lowercase().contains("voicemeeter")))
            .or_else(|| inputs.first())
            .cloned().unwrap_or_default();
        Self { engine, error, show_virtual_devices: true, selected_input, master_volume: 1.0 }
    }
}

impl eframe::App for MultiAudioApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.engine.set_master_volume(self.master_volume);

        ui.horizontal(|ui| {
            ui.heading("MultiAudio");
            ui.separator();
            ui.label("Virtual audio mixer");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("↻ Refresh").clicked() {
                    self.error = self.engine.refresh_devices(self.show_virtual_devices).err().map(|e| e.to_string());
                    let inputs = self.engine.input_devices();
                    if !inputs.contains(&self.selected_input) {
                        self.selected_input = inputs.first().cloned().unwrap_or_default();
                    }
                }
            });
        });
        ui.separator();

        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.heading("VIRTUAL INPUT");
                ui.label("Capture source");
                let inputs = self.engine.input_devices();
                egui::ComboBox::from_id_salt("audio_input_select")
                    .width(220.0)
                    .selected_text(if self.selected_input.is_empty() { "Select input..." } else { &self.selected_input })
                    .show_ui(ui, |ui| {
                        for name in &inputs {
                            ui.selectable_value(&mut self.selected_input, name.clone(), name);
                        }
                    });
                ui.label(egui::RichText::new("For system audio: Windows output = CABLE Input; capture here = CABLE Output.").small().weak());
            });
            ui.separator();
            ui.vertical(|ui| {
                ui.heading("MASTER");
                ui.label(format!("{:.0}%", self.master_volume * 100.0));
                let response = ui.add_sized([36.0, 178.0],
                    egui::Slider::new(&mut self.master_volume, 0.0..=1.5).vertical().show_value(false));
                if response.changed() { self.engine.set_master_volume(self.master_volume); }
                if ui.button("Reset").clicked() { self.master_volume = 1.0; }
                ui.label("All outputs");
            });
        });

        ui.separator();
        ui.horizontal(|ui| {
            ui.heading("HARDWARE OUT");
            ui.label(egui::RichText::new(format!("{} endpoints", self.engine.devices_mut().len())).weak());
            ui.checkbox(&mut self.show_virtual_devices, "Show virtual");
            if ui.button("Refresh list").clicked() {
                self.error = self.engine.refresh_devices(self.show_virtual_devices).err().map(|e| e.to_string());
            }
        });

        egui::ScrollArea::horizontal().auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal_top(|ui| {
                for (index, device) in self.engine.devices_mut().iter_mut().enumerate() {
                    ui.group(|ui| {
                        ui.set_min_width(118.0);
                        ui.set_max_width(150.0);
                        ui.vertical_centered(|ui| {
                            ui.checkbox(&mut device.selected, format!("A{}", index + 1));
                            ui.add(egui::Label::new(egui::RichText::new(&device.name).strong()).wrap());
                            ui.label(egui::RichText::new(&device.device_type).small().weak());
                            if device.is_default {
                                ui.label(egui::RichText::new("DEFAULT").small().color(egui::Color32::LIGHT_GREEN));
                            }
                            ui.add_space(5.0);
                            ui.label("VOLUME");
                            let response = ui.add_sized([34.0, 170.0],
                                egui::Slider::new(&mut device.volume, 0.0..=2.0).vertical().show_value(false));
                            if response.changed() {
                                device.volume_bits.store(device.volume.to_bits(), Ordering::Relaxed);
                            }
                            ui.label(format!("{:.0}%", device.volume * 100.0));
                            ui.add_space(6.0);
                            ui.label("Delay");
                            ui.add(egui::Slider::new(&mut device.manual_delay_ms, 0..=1500).suffix("ms"));
                        });
                    });
                }
            });
        });

        ui.separator();
        ui.horizontal(|ui| {
            if ui.add_enabled(!self.selected_input.is_empty() && !self.engine.status().running, egui::Button::new("▶ Start routing")).clicked() {
                self.error = self.engine.start(&self.selected_input).err().map(|e| e.to_string());
            }
            if ui.add_enabled(self.engine.status().running, egui::Button::new("■ Stop")).clicked() {
                self.engine.stop();
                self.error = None;
            }
            ui.label(if self.engine.status().running { "● LIVE" } else { "○ STOPPED" });
            ui.label(&self.engine.status().message);
        });
        if let Some(error) = &self.error {
            ui.colored_label(egui::Color32::LIGHT_RED, error);
        }
        ui.label(egui::RichText::new("Master controls all outputs; each A-channel has independent volume. Windows media-key / system-volume-popup integration is not connected yet.").small().weak());
    }
}
