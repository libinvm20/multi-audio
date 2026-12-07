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
        // Show physical and virtual endpoints from the first launch.
        let error = engine.refresh_devices(true).err().map(|e| e.to_string());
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
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("MultiAudio");
                ui.separator();
                ui.label("Virtual audio mixer");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("↻ Refresh").clicked() {
                        self.error = self.engine.refresh_devices(!self.hide_virtual_devices()).err().map(|e| e.to_string());
                        let inputs = self.engine.input_devices();
                        if !inputs.contains(&self.selected_input) {
                            self.selected_input = inputs.first().cloned().unwrap_or_default();
                        }
                    }
                });
            });
        });

        self.engine.set_master_volume(self.master_volume);
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("VIRTUAL INPUT");
            ui.horizontal(|ui| {
                ui.label("Capture from:");
                let inputs = self.engine.input_devices();
                egui::ComboBox::from_id_source("audio_input_select")
                    .width(300.0)
                    .selected_text(if self.selected_input.is_empty() { "Select recording / virtual input..." } else { &self.selected_input })
                    .show_ui(ui, |ui| {
                        for name in &inputs {
                            ui.selectable_value(&mut self.selected_input, name.clone(), name);
                        }
                    });
            });
            ui.label(egui::RichText::new("Choose any Windows recording endpoint: VB-CABLE, Voicemeeter virtual inputs/outputs, microphone or another available capture device.").small().weak());
            ui.separator();

            ui.group(|ui| {
                ui.horizontal(|ui| {
                    ui.heading("MASTER VOLUME");
                    ui.label(format!("{:.0}%", self.master_volume * 100.0));
                    if ui.button("Reset").clicked() { self.master_volume = 1.0; }
                });
                if ui.add(egui::Slider::new(&mut self.master_volume, 0.0..=1.5).show_value(false).text("Master")).changed() {
                    self.engine.set_master_volume(self.master_volume);
                }
                ui.label(egui::RichText::new("Controls the overall level of every selected output.").small().weak());
            });

            ui.horizontal(|ui| {
                ui.heading("HARDWARE OUT");
                ui.label(egui::RichText::new(format!("{} devices", self.engine.devices_mut().len())).weak());
                let changed = ui.checkbox(&mut self.show_virtual_devices, "Show virtual devices").changed();
                if changed {
                    self.error = self.engine.refresh_devices(self.show_virtual_devices).err().map(|e| e.to_string());
                }
            });

            egui::ScrollArea::vertical().show(ui, |ui| {
                for (index, device) in self.engine.devices_mut().iter_mut().enumerate() {
                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut device.selected, "");
                            ui.label(egui::RichText::new(format!("A{}", index + 1)).strong().color(egui::Color32::from_rgb(110, 190, 230)));
                            ui.vertical(|ui| {
                                ui.label(egui::RichText::new(&device.name).strong());
                                ui.label(egui::RichText::new(&device.device_type).small().weak());
                            });
                            if device.is_default {
                                ui.label(egui::RichText::new("DEFAULT").small().color(egui::Color32::LIGHT_GREEN));
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label("Volume");
                            if ui.add(egui::Slider::new(&mut device.volume, 0.0..=2.0).show_value(false)).changed() {
                                device.volume_bits.store(device.volume.to_bits(), Ordering::Relaxed);
                            }
                            ui.label(format!("{:.0}%", device.volume * 100.0));
                        });
                        ui.horizontal(|ui| {
                            ui.label("Start delay");
                            ui.add(egui::Slider::new(&mut device.manual_delay_ms, 0..=1500).suffix(" ms"));
                        });
                    });
                }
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
            });
            ui.label(&self.engine.status().message);
            if let Some(error) = &self.error {
                ui.colored_label(egui::Color32::LIGHT_RED, error);
            }
            ui.add_space(4.0);
            ui.label(egui::RichText::new("All detected playback endpoints, including Voicemeeter and VB-CABLE, can be selected as outputs. Choose the recording endpoint above as the source. Audio endpoints currently need compatible 32-bit float formats and matching sample rates; adaptive clock-drift correction and automatic latency calibration are not implemented yet.").small().weak());
        });
    }
}

impl MultiAudioApp {
    fn hide_virtual_devices(&self) -> bool { !self.show_virtual_devices }
}
