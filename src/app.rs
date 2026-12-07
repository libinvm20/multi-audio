use crate::audio::AudioEngine;
use eframe::egui;
use std::sync::atomic::Ordering;

pub struct MultiAudioApp {
    engine: AudioEngine,
    error: Option<String>,
    show_virtual_devices: bool,
}

impl Default for MultiAudioApp {
    fn default() -> Self {
        let mut engine = AudioEngine::default();
        let error = engine.refresh_devices(false).err().map(|e| e.to_string());
        Self { engine, error, show_virtual_devices: false }
    }
}

impl eframe::App for MultiAudioApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let cable_ready = self.engine.cable_available();
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("MultiAudio");
                ui.separator();
                ui.label("Virtual audio mixer");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("↻ Refresh").clicked() {
                        self.error = self.engine.refresh_devices(self.show_virtual_devices).err().map(|e| e.to_string());
                    }
                });
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("VIRTUAL INPUT");
                ui.separator();
                if cable_ready {
                    ui.colored_label(egui::Color32::LIGHT_GREEN, "● VB-CABLE detected");
                } else {
                    ui.colored_label(egui::Color32::LIGHT_RED, "● VB-CABLE not detected");
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.hyperlink_to("Get VB-CABLE driver", "https://vb-audio.com/Cable/");
                });
            });
            ui.label(egui::RichText::new("Set Windows default playback to 'CABLE Input'. MultiAudio captures 'CABLE Output' and distributes it to selected hardware outputs.").small().weak());
            if !cable_ready {
                ui.add_space(6.0);
                ui.colored_label(egui::Color32::YELLOW, "Install VB-CABLE, restart Windows, then click Refresh. No custom/test-signed driver is required.");
            }
            ui.separator();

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
                            ui.label("Gain");
                            if ui.add(egui::Slider::new(&mut device.volume, 0.0..=2.0).text("x").show_value(true)).changed() {
                                device.volume_bits.store(device.volume.to_bits(), Ordering::Relaxed);
                            }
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
                if ui.add_enabled(cable_ready && !self.engine.status().running, egui::Button::new("▶ Start routing")).clicked() {
                    self.error = self.engine.start().err().map(|e| e.to_string());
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
            ui.label(egui::RichText::new("Virtual endpoints are hidden by default so this list focuses on physical playback devices. Enable 'Show virtual devices' to include Voicemeeter, VB-CABLE and other software endpoints. Initial routing requires matching sample rates and 32-bit float formats; adaptive clock-drift correction and automatic latency calibration are not implemented yet.").small().weak());
        });
    }
}
