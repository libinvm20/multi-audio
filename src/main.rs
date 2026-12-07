#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod audio;

fn main() -> eframe::Result<()> {
    env_logger::init();
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([900.0, 650.0])
            .with_min_inner_size([720.0, 520.0])
            .with_title("MultiAudio"),
        ..Default::default()
    };
    eframe::run_native("MultiAudio", options, Box::new(|_cc| Ok(Box::new(app::MultiAudioApp::default()))))
}
