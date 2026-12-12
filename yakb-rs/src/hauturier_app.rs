//! Hauturier app

use std::fmt::Debug;

use bladvak::ErrorManager;
use bladvak::eframe::egui::{self, Image, TextBuffer};

use crate::hauturier_app::AppState::Loaded;

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub(crate) struct HauturierApp {
    inner: AppState,
}

impl Default for HauturierApp {
    fn default() -> Self {
        Self {
            inner: AppState::Start("https://i.ibb.co/cXkPFxkp/map-max-resolution.jpg".to_string()),
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
enum AppState {
    Start(String),
    Loaded(LoadedState),
}
#[derive(serde::Serialize, serde::Deserialize)]
struct LoadedState {
    // #[serde(skip)]
    // pub(crate) texture: Option<egui::TextureHandle>,
    pub(crate) texture_url: String,
    dragging: bool,
    scene_rect: egui::Rect,
    ruler_position: egui::Pos2,
    ruler_size: egui::Vec2,
}

impl Debug for LoadedState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LoadedState").finish_non_exhaustive()
    }
}

impl LoadedState {
    fn from_url(url: String) -> Self {
        Self {
            texture_url: url,
            // texture: None,
            dragging: false,
            scene_rect: egui::Rect::ZERO,
            ruler_position: egui::pos2(100.0, 100.0),
            ruler_size: egui::vec2(2285.0 / 2.0, 585.0 / 2.0),
        }
    }
    pub(crate) fn show(&mut self, ui: &mut egui::Ui) {
        // let image_texture = self.texture.get_or_insert_with(|| {
        //     let image_buffer = document.img.to_rgba8();
        //     let pixels = image_buffer.as_flat_samples();
        //     let image = ColorImage::from_rgba_unmultiplied(size, pixels.as_slice());
        //     ui.ctx().load_texture(
        //         "img",
        //         ImageData::Color(Arc::new(image)),
        //         TextureOptions::NEAREST,
        //     )
        // });
        // let image = Image::new((image_texture.id(), image_texture.size_vec2()));
        if self.scene_rect.any_nan() {
            return;
        }

        egui::Scene::new()
            .zoom_range(0.0..=f32::INFINITY)
            .show(ui, &mut self.scene_rect, |ui| {
                ui.add(Image::new(self.texture_url.clone()));

                let image_rect = egui::Rect::from_min_size(self.ruler_position, self.ruler_size);

                let response = ui.allocate_rect(image_rect, egui::Sense::click_and_drag());
                // Draw the image
                ui.painter().image(
                    egui::TextureId::default(),
                    image_rect,
                    egui::Rect::EVERYTHING,
                    egui::Color32::from_rgba_unmultiplied(255, 255, 255, 50),
                );
                let image = Image::new("https://yakb.n4n5.dev/cras.png");
                image.paint_at(ui, image_rect);

                // Move image while dragging
                if response.dragged() {
                    self.ruler_position += response.drag_delta();
                }

                // Keep the new position and repaint
                if response.dragged() {
                    ui.ctx().request_repaint();
                }
            });
    }
}

impl HauturierApp {
    pub(crate) fn show(&mut self, ui: &mut egui::Ui, _error_manager: &mut ErrorManager) {
        egui::CentralPanel::default().show(ui, |ui| match &mut self.inner {
            AppState::Start(url) => {
                ui.label("You should load the map image from an URL. This may crash the app (only works on windows)");
                ui.text_edit_singleline(url);
                if ui.button("Load").clicked() {
                    self.inner = Loaded(LoadedState::from_url(url.take()));
                }
            }
            AppState::Loaded(s) => {
                s.show(ui);
            }
        });
    }
}
