use crate::audio::AudioEngine;
use eframe::egui;

pub struct MultiAudioApp { engine: AudioEngine, error: Option<String> }

impl Default for MultiAudioApp {
    fn default() -> Self {
        let mut engine = AudioEngine::default();
        let error = engine.refresh_devices().err().map(|e| e.to_string());
        Self { engine, error }
    }
}

impl eframe::App for MultiAudioApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("MultiAudio");
                ui.label("Windows system-audio multi-output");
                if ui.button("Refresh devices").clicked() { self.error = self.engine.refresh_devices().err().map(|e| e.to_string()); }
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.label("Choose the output devices that should receive the Windows audio mix.");
            ui.separator();
            egui::ScrollArea::vertical().show(ui, |ui| {
                for device in self.engine.devices_mut() {
                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut device.selected, "");
                            ui.vertical(|ui| {
                                ui.label(egui::RichText::new(&device.name).strong());
                                if device.is_default { ui.label(egui::RichText::new("DEFAULT OUTPUT").small().weak()); }
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.add(egui::Slider::new(&mut device.volume, 0.0..=1.0).text("Volume"));
                            });
                        });
                        ui.add(egui::Slider::new(&mut device.manual_delay_ms, -500..=1500).text("Manual delay (ms)"));
                    });
                }
            });
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("Start routing").clicked() { self.error = self.engine.start().err().map(|e| e.to_string()); }
                if ui.button("Stop").clicked() { self.engine.stop(); self.error = None; }
            });
            ui.label(&self.engine.status().message);
            if let Some(err) = &self.error { ui.colored_label(egui::Color32::LIGHT_RED, err); }
            ui.label(egui::RichText::new("This initial scaffold lists output devices and provides routing controls. Live WASAPI loopback capture, rendering, clock calibration and drift correction are not implemented yet.").small().weak());
        });
    }
}
