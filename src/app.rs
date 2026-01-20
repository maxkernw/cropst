use eframe::egui;
use image::{DynamicImage, GenericImageView};
use std::path::PathBuf;

use crate::file_panel;
pub struct Cropst {
    image: Option<DynamicImage>,
    texture: Option<egui::TextureHandle>,
    image_path: Option<PathBuf>,
    crop_start: Option<egui::Pos2>,
    crop_end: Option<egui::Pos2>,
    folder_files: Vec<PathBuf>,
}

impl Cropst {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            image: None,
            texture: None,
            image_path: None,
            crop_start: None,
            crop_end: None,
            folder_files: Vec::new(),
        }
    }

    fn load_image(&mut self, ctx: &egui::Context, path: PathBuf) {
        if let Ok(img) = image::open(&path) {
            let xa = path.clone();
            self.image = Some(img.clone());
            self.image_path = Some(path);
            self.crop_start = None;
            self.crop_end = None;

            let size = [img.width() as _, img.height() as _];
            let image_buffer = img.to_rgba8();
            let pixels = image_buffer.as_flat_samples();
            let color_image = egui::ColorImage::from_rgba_unmultiplied(size, pixels.as_slice());

            self.texture =
                Some(ctx.load_texture("my-image", color_image, egui::TextureOptions::LINEAR));

            if let Some(parent) = xa.parent() {
                self.folder_files = file_panel::get_images_in_folder(parent);
            }
        }
    }
}

impl eframe::App for Cropst {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::SidePanel::left("files")
            .resizable(true)
            .show(ctx, |ui| {
                if let Some(new_file) =
                    file_panel::show(ui, &self.folder_files, self.image_path.as_ref())
                {
                    self.load_image(ctx, new_file);
                }
            });
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut trigger_crop = false;

            ui.horizontal(|ui| {
                if ui.button("Open Image...").clicked() {
                    if let Some(path) = rfd::FileDialog::new().pick_file() {
                        self.load_image(ctx, path);
                    }
                }

                let has_selection = self.crop_start.is_some() && self.crop_end.is_some();
                if ui
                    .add_enabled(has_selection, egui::Button::new("Save Selection..."))
                    .clicked()
                {
                    trigger_crop = true;
                }
            });
            ui.separator();

            if let Some(texture) = &self.texture {
                let available_rect = ui.available_rect_before_wrap();
                let original_size = texture.size_vec2();

                let width_scale = available_rect.width() / original_size.x;
                let height_scale = available_rect.height() / original_size.y;
                let scale = width_scale.min(height_scale);

                let display_size = original_size * scale;
                let display_pos = available_rect.center() - (display_size / 2.0);
                let image_rect = egui::Rect::from_min_size(display_pos, display_size);

                let response = ui.allocate_rect(image_rect, egui::Sense::drag());

                ui.painter().image(
                    texture.id(),
                    image_rect,
                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    egui::Color32::WHITE,
                );

                if response.drag_started() {
                    if let Some(pointer_pos) = response.interact_pointer_pos() {
                        let x = pointer_pos.x.clamp(image_rect.min.x, image_rect.max.x);
                        let y = pointer_pos.y.clamp(image_rect.min.y, image_rect.max.y);
                        self.crop_start = Some(egui::pos2(x, y));
                        self.crop_end = Some(egui::pos2(x, y));
                    }
                }

                if response.dragged() {
                    if let Some(pointer_pos) = response.interact_pointer_pos() {
                        let x = pointer_pos.x.clamp(image_rect.min.x, image_rect.max.x);
                        let y = pointer_pos.y.clamp(image_rect.min.y, image_rect.max.y);
                        self.crop_end = Some(egui::pos2(x, y));
                    }
                }
                let full_uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
                if let (Some(start), Some(end)) = (self.crop_start, self.crop_end) {
                    let selection_rect = egui::Rect::from_two_pos(start, end);
                    if selection_rect.width() > 10.0 && selection_rect.height() > 10.0 {
                        ui.painter().image(
                            texture.id(),
                            image_rect,
                            full_uv,
                            egui::Color32::from_gray(70),
                        );

                        let uv_min_x =
                            (selection_rect.min.x - image_rect.min.x) / image_rect.width();
                        let uv_min_y =
                            (selection_rect.min.y - image_rect.min.y) / image_rect.height();
                        let uv_max_x =
                            (selection_rect.max.x - image_rect.min.x) / image_rect.width();
                        let uv_max_y =
                            (selection_rect.max.y - image_rect.min.y) / image_rect.height();
                        let selection_uv = egui::Rect::from_min_max(
                            egui::pos2(uv_min_x, uv_min_y),
                            egui::pos2(uv_max_x, uv_max_y),
                        );

                        ui.painter().image(
                            texture.id(),
                            selection_rect,
                            selection_uv,
                            egui::Color32::WHITE,
                        );

                        ui.painter().rect_stroke(
                            selection_rect,
                            0.0,
                            egui::Stroke::new(1.0, egui::Color32::WHITE),
                            egui::StrokeKind::Middle,
                        );

                        if let Some(original_img) = &self.image {
                            let uv_w = selection_rect.width() / image_rect.width();
                            let uv_h = selection_rect.height() / image_rect.height();
                            let px_w = (uv_w * original_img.width() as f32) as u32;
                            let px_h = (uv_h * original_img.height() as f32) as u32;

                            ui.painter().text(
                                selection_rect.max,
                                egui::Align2::LEFT_TOP,
                                format!("{} x {} px", px_w, px_h),
                                egui::FontId::proportional(14.0),
                                egui::Color32::YELLOW,
                            );
                        }

                        if trigger_crop {
                            let uv_min_x =
                                (selection_rect.min.x - image_rect.min.x) / image_rect.width();
                            let uv_min_y =
                                (selection_rect.min.y - image_rect.min.y) / image_rect.height();
                            let uv_max_x =
                                (selection_rect.max.x - image_rect.min.x) / image_rect.width();
                            let uv_max_y =
                                (selection_rect.max.y - image_rect.min.y) / image_rect.height();

                            if let Some(original_img) = &self.image {
                                let (w, h) = original_img.dimensions();
                                let crop_x = (uv_min_x * w as f32).max(0.0) as u32;
                                let crop_y = (uv_min_y * h as f32).max(0.0) as u32;
                                let crop_w = ((uv_max_x - uv_min_x) * w as f32).max(1.0) as u32;
                                let crop_h = ((uv_max_y - uv_min_y) * h as f32).max(1.0) as u32;

                                if crop_w > 0 && crop_h > 0 {
                                    if let Some(path) = rfd::FileDialog::new()
                                        .add_filter("PNG", &["png"])
                                        .save_file()
                                    {
                                        let cropped =
                                            original_img.crop_imm(crop_x, crop_y, crop_w, crop_h);
                                        let _ = cropped.save(&path);
                                    }
                                }
                            }
                        }
                    } else {
                        ui.painter()
                            .image(texture.id(), image_rect, full_uv, egui::Color32::WHITE);
                    }
                }
            } else {
                ui.centered_and_justified(|ui| ui.label("Load an image to start"));
            }
        });
    }
}
