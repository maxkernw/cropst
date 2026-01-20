use eframe::egui;

mod app;
mod file_panel;
use app::Cropst;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([800.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Cropst Rustr",
        options,
        Box::new(|cc| Ok(Box::new(Cropst::new(cc)))),
    )
}
