//! Hauturier app

use std::fmt::Debug;

use bladvak::ErrorManager;
use bladvak::eframe::egui::{self, Color32, Frame, Image, TextBuffer};

use crate::hauturier_app::AppState::Loaded;
use crate::utils::ui_settings;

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
    ruler_rotation: f32,
    ruler_bg: Color32,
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
            ruler_size: egui::vec2(2285.0 / 4.0, 585.0 / 4.0),
            ruler_rotation: 0.0,
            ruler_bg: egui::Color32::from_rgba_unmultiplied(255, 255, 255, 50),
        }
    }

    #[allow(clippy::too_many_lines)]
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
                let center = image_rect.center();
                let rot = egui::emath::Rot2::from_angle(self.ruler_rotation);
                let half = self.ruler_size / 2.0;

                let corners: Vec<egui::Pos2> = [
                    egui::vec2(-half.x, -half.y),
                    egui::vec2(half.x, -half.y),
                    egui::vec2(half.x, half.y),
                    egui::vec2(-half.x, half.y),
                ]
                .iter()
                .map(|c| center + rot * *c)
                .collect();

                // Rotated background
                ui.painter().add(egui::Shape::convex_polygon(
                    corners,
                    self.ruler_bg,
                    egui::Stroke::NONE,
                ));
                let image = Image::new("https://yakb.n4n5.dev/cras.png");
                image
                    .rotate(self.ruler_rotation, egui::Vec2::splat(0.5))
                    .paint_at(ui, image_rect);

                let center = image_rect.center();
                let rot = egui::emath::Rot2::from_angle(self.ruler_rotation);
                let white = egui::Color32::WHITE;

                // Cross at the center (rotates with the ruler)
                let arm = 8.0;
                let cross = egui::Stroke::new(2.0, white);
                for dir in [egui::vec2(arm, 0.0), egui::vec2(0.0, arm)] {
                    ui.painter()
                        .line_segment([center - rot * dir, center + rot * dir], cross);
                }

                // Two rotate buttons on each side of the cross, along the ruler axis
                let step = 1.0_f32.to_radians();
                let btn_radius = 12.0;
                let offset = 30.0;

                for sign in [-1.0_f32, 1.0] {
                    let pos = center + rot * egui::vec2(sign * offset, 0.0);
                    let btn_rect =
                        egui::Rect::from_center_size(pos, egui::Vec2::splat(btn_radius * 2.0));
                    let btn = ui.interact(
                        btn_rect,
                        ui.scope_id().with(("ruler_rot_btn", sign as i32)),
                        egui::Sense::click(),
                    );

                    // Circle
                    let fill = if btn.hovered() {
                        egui::Color32::from_black_alpha(200)
                    } else {
                        egui::Color32::from_black_alpha(130)
                    };
                    ui.painter()
                        .circle(pos, btn_radius, fill, egui::Stroke::new(1.5, white));

                    // Arrow inside the circle (screen-space: left = decrease, right = increase)
                    let s = sign * 5.0;
                    let arrow = egui::Stroke::new(2.0, white);
                    let tip = pos + egui::vec2(s, 0.0);
                    ui.painter()
                        .line_segment([pos - egui::vec2(s, 0.0), tip], arrow);
                    ui.painter()
                        .line_segment([tip, tip + egui::vec2(-sign * 4.0, -4.0)], arrow);
                    ui.painter()
                        .line_segment([tip, tip + egui::vec2(-sign * 4.0, 4.0)], arrow);

                    if btn.clicked() {
                        self.ruler_rotation =
                            (self.ruler_rotation + sign * step).rem_euclid(std::f32::consts::TAU);
                    }
                }

                // Move image while dragging
                if response.dragged() {
                    self.ruler_position += response.drag_delta();
                }

                // Keep the new position and repaint
                if response.dragged() {
                    ui.ctx().request_repaint();
                }
            });
        ui_settings(ui, |ui| {
            ui.collapsing("Menu", |ui| {
                ui.horizontal(|ui| {
                    ui.label("Ruler");
                    ui.button("⟳").clicked().then(|| {
                        *self = LoadedState::from_url(self.texture_url.take());
                    });
                });
                ui.horizontal(|ui| {
                    ui.label("Dimensions");
                    let old_width = self.ruler_size.x;
                    let mut width = self.ruler_size.x;
                    let response = ui.add(
                        egui::DragValue::new(&mut width)
                            .speed(1.0)
                            .range(1.0..=10000.0),
                    );
                    if response.changed() {
                        // Keep the current ratio: scale height by the same factor as the width
                        let scale = if old_width > 0.0 {
                            width / old_width
                        } else {
                            1.0
                        };
                        self.ruler_size = egui::vec2(width, self.ruler_size.y * scale);
                    }

                    ui.label(format!("x {:.1}", self.ruler_size.y));
                });
                ui.horizontal(|ui| {
                    ui.label("Rotation:");

                    let mut deg = self.ruler_rotation.to_degrees();
                    if ui
                        .add(egui::Slider::new(&mut deg, 0.0..=360.0).suffix("°"))
                        .changed()
                    {
                        self.ruler_rotation = deg.to_radians();
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Back color:");

                    ui.color_edit_button_srgba(&mut self.ruler_bg);
                });
            });
        });
    }
}

impl HauturierApp {
    pub(crate) fn show(&mut self, ui: &mut egui::Ui, _error_manager: &mut ErrorManager) {
        egui::CentralPanel::default()
            .frame(Frame::NONE)
            .show(ui, |ui| match &mut self.inner {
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
