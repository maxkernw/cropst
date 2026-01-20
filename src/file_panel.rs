use eframe::egui;
use image::ImageFormat;
use std::fs;
use std::path::{Path, PathBuf};

pub fn get_images_in_folder(folder_path: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    if let Ok(entries) = fs::read_dir(folder_path) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                if ImageFormat::from_path(&path).is_ok() {
                    files.push(path);
                }
            }
        }
    }
    files.sort();
    files
}

pub fn show(
    ui: &mut egui::Ui,
    files: &[PathBuf],
    current_path: Option<&PathBuf>,
) -> Option<PathBuf> {
    let mut selected_file = None;

    ui.heading("Folder View");
    ui.separator();

    if files.is_empty() {
        ui.label("No images found.");
        return None;
    }

    egui::ScrollArea::vertical().show(ui, |ui| {
        for file_path in files {
            let is_selected = Some(file_path) == current_path;

            let file_name = file_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("Unknown");

            if ui.selectable_label(is_selected, file_name).clicked() {
                selected_file = Some(file_path.clone());
            }
        }
    });

    selected_file
}
