//! Hauturier app

use std::fmt::{Debug, Display};

use bladvak::ErrorManager;
use bladvak::eframe::egui::collapsing_header::CollapsingState;
use bladvak::eframe::egui::{
    self, Align2, Color32, DragValue, FontId, Frame, Id, Image, Pos2, Stroke, Vec2,
};

use crate::hauturier_app::AppState::Loaded;
use crate::utils::ui_settings;

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub(crate) struct HauturierApp {
    inner: AppState,
}

const IMAGE_URL: (&str, Pos2, Vec2, Vec2) = (
    "https://pngup.com/LetD/map-max-resolution.png",
    Pos2::new(24.0, 31.0),
    Vec2::new(1.0, 1.0),
    Vec2::new(948.0, 648.0),
);
const IMAGE_URL_2: (&str, Pos2, Vec2, Vec2) = (
    "https://pngup.com/aSyp/hauturier.jpg",
    Pos2::new(32.0, 40.0),
    Vec2::new(0.987, 0.987),
    Vec2::new(936.0, 638.0),
);
const PLACE_POINTS_STEPS: usize = 8 + 1;
const MERIDIAN_FOURTH: f32 = 434.0;
const PARALLEL_THIRD: f32 = 343.0;
const YELLOW_RULER: Color32 = Color32::from_rgba_unmultiplied_const(255, 204, 125, 125);

fn third_line(ui: &mut egui::Ui, coords: Vec2) {
    ui.painter().line_segment(
        [
            egui::pos2(65.0, 530.0) + coords,
            egui::pos2(173.0, 327.0) + coords,
        ],
        Stroke::new(2.0, Color32::BLACK),
    );
    ui.painter().arrow(
        egui::pos2(166.5, 339.0) + coords,
        Vec2::new(-15.0, 28.0),
        Stroke::new(2.0, Color32::BLACK),
    );
    ui.painter().arrow(
        egui::pos2(112.0, 441.0) + coords,
        Vec2::new(-15.0, 28.0),
        Stroke::new(2.0, Color32::BLACK),
    );

    ui.painter().text(
        egui::pos2(45.0, 518.0) + coords,
        Align2::CENTER_TOP,
        "Zv 208°",
        FontId::monospace(10.0),
        Color32::BLACK,
    );
}

fn second_line(ui: &mut egui::Ui, coords: Vec2) {
    ui.painter().line_segment(
        [
            egui::pos2(45.0, 377.0) + coords,
            egui::pos2(220.0, 441.0) + coords,
        ],
        Stroke::new(2.0, Color32::BLACK),
    );
    ui.painter().arrow(
        egui::pos2(67.0, 385.0) + coords,
        Vec2::new(30.0, 11.0),
        Stroke::new(2.0, Color32::BLACK),
    );
    ui.painter().arrow(
        egui::pos2(148.0, 414.5) + coords,
        Vec2::new(30.0, 11.0),
        Stroke::new(2.0, Color32::BLACK),
    );

    ui.painter().text(
        egui::pos2(192.0, 443.0) + coords,
        Align2::CENTER_TOP,
        "Zv 110°",
        FontId::monospace(10.0),
        Color32::BLACK,
    );
}

fn first_line(ui: &mut egui::Ui, coords: Vec2) {
    ui.painter().line_segment(
        [Pos2::new(276.0, 405.0), Pos2::new(78.0, 479.0)],
        Stroke::new(2.0, Color32::BLACK),
    );
    ui.painter().arrow(
        egui::pos2(68.0, 483.0),
        Vec2::new(30.0, -11.0),
        Stroke::new(2.0, Color32::BLACK),
    );
    ui.painter().arrow(
        egui::pos2(155.0, 398.0) + coords,
        Vec2::new(30.0, -11.0),
        Stroke::new(2.0, Color32::BLACK),
    );

    ui.painter().text(
        egui::pos2(145.0, 325.0) + coords,
        Align2::CENTER_TOP,
        "Zv 070°",
        FontId::monospace(10.0),
        Color32::BLACK,
    );
}

impl Default for HauturierApp {
    fn default() -> Self {
        Self {
            inner: AppState::Start(String::new()),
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
    coords: (Pos2, Vec2, Vec2),
    dragging: bool,
    scene_rect: egui::Rect,
    show_enum: Option<ShowEnum>,
    ruler: Ruler,
    lines: Vec<(Pos2, Pos2, f32)>,
    rect: (bool, egui::Rect),
}

impl Debug for LoadedState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LoadedState").finish_non_exhaustive()
    }
}

#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Copy, Clone)]
#[non_exhaustive]
enum UseCrasSteps {
    Basic,
    Meridians,
    Parallels,
}

impl Display for UseCrasSteps {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Basic => write!(f, "Basic"),
            Self::Meridians => write!(f, "Meridians"),
            Self::Parallels => write!(f, "Parallels"),
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
#[non_exhaustive]
enum ShowEnum {
    Meridians,
    Parallels,
    Mile,
    Compass,
    AmerPhareGrogueguez,
    AmerPhareLaCalebasse,
    AmerLocmariaquer,
    AmerTeignouse,
    AmerPhareLaTeignouse,
    AmerErPalaire,
    AmerErRouzes,
    AmerPhareLaTurballe,
    AmerPharePortHaliguen,
    AmerFeuIleDumet,
    AmerAlignmentClocher,
    AmerTourelleKervoyal,
    AmerKerdonis,
    UseCras(UseCrasSteps),
    PlacePoint(u32),
    PointToCoords(u32),
}

impl Display for ShowEnum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Meridians => write!(f, "Meridians"),
            Self::Parallels => write!(f, "Parallels"),
            Self::Mile => write!(f, "Mile"),
            Self::Compass => write!(f, "Compass"),
            Self::AmerPhareGrogueguez => write!(f, "Amer Phare Grogueguez"),
            Self::AmerPhareLaCalebasse => write!(f, "Amer Phare La Calebasse"),
            Self::AmerLocmariaquer => write!(f, "Amer Locmariaquer"),
            Self::AmerTeignouse => write!(f, "Amer North East Teignouse"),
            Self::AmerPhareLaTeignouse => write!(f, "Amer Phare La Teignouse"),
            Self::AmerErPalaire => write!(f, "Bouée Er Palaire"),
            Self::AmerErRouzes => write!(f, "Bouée Er Rouzes"),
            Self::AmerPhareLaTurballe => write!(f, "Amer Phare La Turballe"),
            Self::AmerPharePortHaliguen => write!(f, "Amer Phare Port Haliguen"),
            Self::AmerFeuIleDumet => write!(f, "Amer Feu Ile Dumet"),
            Self::AmerAlignmentClocher => write!(f, "Amer Alignment Clocher"),
            Self::AmerTourelleKervoyal => write!(f, "Amer Tourelle Kervoyal"),
            Self::AmerKerdonis => write!(f, "Amer Pointe de Kerdonis"),
            Self::PlacePoint(_s) => write!(f, "Place Point"),
            Self::PointToCoords(_s) => write!(f, "Point to coordinates"),
            Self::UseCras(_s) => write!(f, "Use Cras ruler"),
        }
    }
}

impl ShowEnum {
    fn show_select(show_enum: &mut Option<ShowEnum>, ui: &mut egui::Ui) {
        ui.selectable_value(
            show_enum,
            Some(ShowEnum::UseCras(UseCrasSteps::Basic)),
            ShowEnum::UseCras(UseCrasSteps::Basic).to_string(),
        );
        ui.selectable_value(
            show_enum,
            Some(ShowEnum::PlacePoint(0)),
            ShowEnum::PlacePoint(0).to_string(),
        );
        ui.selectable_value(
            show_enum,
            Some(ShowEnum::PointToCoords(0)),
            ShowEnum::PointToCoords(0).to_string(),
        );
        ui.selectable_value(
            show_enum,
            Some(ShowEnum::Compass),
            ShowEnum::Compass.to_string(),
        );
        ui.selectable_value(
            show_enum,
            Some(ShowEnum::Meridians),
            ShowEnum::Meridians.to_string(),
        );
        ui.selectable_value(
            show_enum,
            Some(ShowEnum::Parallels),
            ShowEnum::Parallels.to_string(),
        );
        ui.selectable_value(show_enum, Some(ShowEnum::Mile), ShowEnum::Mile.to_string());
        ui.selectable_value(
            show_enum,
            Some(ShowEnum::AmerPhareGrogueguez),
            ShowEnum::AmerPhareGrogueguez.to_string(),
        );
        ui.selectable_value(
            show_enum,
            Some(ShowEnum::AmerPhareLaCalebasse),
            ShowEnum::AmerPhareLaCalebasse.to_string(),
        );
        ui.selectable_value(
            show_enum,
            Some(ShowEnum::AmerLocmariaquer),
            ShowEnum::AmerLocmariaquer.to_string(),
        );
        ui.selectable_value(
            show_enum,
            Some(ShowEnum::AmerTeignouse),
            ShowEnum::AmerTeignouse.to_string(),
        );
        ui.selectable_value(
            show_enum,
            Some(ShowEnum::AmerPhareLaTeignouse),
            ShowEnum::AmerPhareLaTeignouse.to_string(),
        );
        ui.selectable_value(
            show_enum,
            Some(ShowEnum::AmerErPalaire),
            ShowEnum::AmerErPalaire.to_string(),
        );
        ui.selectable_value(
            show_enum,
            Some(ShowEnum::AmerErRouzes),
            ShowEnum::AmerErRouzes.to_string(),
        );
        ui.selectable_value(
            show_enum,
            Some(ShowEnum::AmerPhareLaTurballe),
            ShowEnum::AmerPhareLaTurballe.to_string(),
        );
        ui.selectable_value(
            show_enum,
            Some(ShowEnum::AmerPharePortHaliguen),
            ShowEnum::AmerPharePortHaliguen.to_string(),
        );
        ui.selectable_value(
            show_enum,
            Some(ShowEnum::AmerFeuIleDumet),
            ShowEnum::AmerFeuIleDumet.to_string(),
        );
        ui.selectable_value(
            show_enum,
            Some(ShowEnum::AmerAlignmentClocher),
            ShowEnum::AmerAlignmentClocher.to_string(),
        );
        ui.selectable_value(
            show_enum,
            Some(ShowEnum::AmerTourelleKervoyal),
            ShowEnum::AmerTourelleKervoyal.to_string(),
        );
        ui.selectable_value(
            show_enum,
            Some(ShowEnum::AmerKerdonis),
            ShowEnum::AmerKerdonis.to_string(),
        );
    }

    #[allow(clippy::too_many_lines)]
    fn show_help(&mut self, ui: &mut egui::Ui) {
        match self {
            ShowEnum::Parallels | ShowEnum::Meridians | ShowEnum::Mile | ShowEnum::Compass => {
                let size = egui::vec2(200.0, 200.0);
                let (response, painter) = ui.allocate_painter(size, egui::Sense::hover());
                let center = response.rect.center();
                let radius = response.rect.width().min(response.rect.height()) / 3.0;
                match &self {
                    ShowEnum::Parallels => {
                        ui.label("Parallels are NOT the same length");
                        draw_parallels(&painter, center, radius);
                    }
                    ShowEnum::Meridians => {
                        ui.label("Meridians are same the length");
                        draw_meridians(&painter, center, radius);
                    }
                    ShowEnum::Mile => {
                        ui.label("Nautical mile are the unit of the map");
                        ui.label("1 nautical mile = 1.852 km");
                        draw_earth_diagram(ui.painter(), response.rect);
                    }
                    ShowEnum::Compass => {
                        draw_compass(&painter, response.rect);
                    }
                    _ => {}
                }
            }
            ShowEnum::AmerPhareGrogueguez => {
                ui.label("Named Phare Groguéguez but also Phare des Grands Cardinaux");
            }
            ShowEnum::AmerPhareLaCalebasse => {
                ui.label("Named Phare La Calebasse but also Phare du Plateau du four");
            }
            ShowEnum::AmerLocmariaquer => {
                ui.label("Do not confuse with the Locmariaquer village");
            }
            ShowEnum::AmerTeignouse => {
                ui.label("Next to la Basse de la Teignouse not at the Phare de la Teignouse");
            }
            ShowEnum::AmerPhareLaTeignouse => {
                ui.label(
                    "Remember to use the start as the center, not the symbol on top of the star (a mooring buoy)",
                );
            }
            ShowEnum::AmerErPalaire => {
                ui.label("Turet is destroyed, you should use the buoy (left one)");
            }
            ShowEnum::AmerErRouzes => {
                ui.label("Turet is ruined, you should use the buoy (right one)");
            }
            ShowEnum::AmerPhareLaTurballe => {
                ui.label("The correct lighthouse is the southest");
            }
            ShowEnum::AmerPharePortHaliguen => {
                ui.label("The correct lighthouse is the one in north-east");
            }
            ShowEnum::AmerFeuIleDumet => {
                ui.label("The letter G is the color of the light");
            }
            ShowEnum::AmerAlignmentClocher => {
                ui.label(
                    "The alignment is with the pyramid but the clocher is not visible on the map",
                );
            }
            ShowEnum::AmerTourelleKervoyal => {
                ui.label("No light, but YB is yellow back. So it's a south cardinal");
            }
            ShowEnum::AmerKerdonis => {
                ui.label("Three possibilities:");
                ui.label("The tip of Kerdonis");
                ui.label("The lighthouse of kerdonis (the star)");
                ui.label("The toran transmitter (the circle)");
            }
            ShowEnum::UseCras(step) => {
                step_bar(
                    ui,
                    step,
                    &[
                        UseCrasSteps::Basic,
                        UseCrasSteps::Meridians,
                        UseCrasSteps::Parallels,
                    ],
                    |e| e.to_string(),
                    false,
                );
                match step {
                    UseCrasSteps::Basic => {
                        ui.label("Basic usage of the cras ruler");
                        ui.label("1. Use the ruler in the right way: with the right side up");
                        ui.label("2. Put the arrow in the correct direction");
                        ui.label("3. Put the side of the arrow next to the point");
                        ui.label("4. Use the southest 'O' center");
                        ui.label("5. Place the ruler on a meridian or a parallel");
                        ui.label("6. Always do a mental check with a mental compass rose");
                    }
                    UseCrasSteps::Meridians => {
                        ui.label("To measure an angle (060° at 'Recherche'), you can use a meridian, like this");
                    }
                    UseCrasSteps::Parallels => {
                        ui.label("To measure an angle (060° at 'Recherche'), you can use a parallel, like this");
                    }
                }
            }
            ShowEnum::PlacePoint(step) => {
                step_bar(
                    ui,
                    step,
                    &std::array::from_fn::<_, PLACE_POINTS_STEPS, _>(|i| i as u32),
                    |n| format!("Step {n}"),
                    false,
                );

                if *step == 0 {
                    ui.label("Check that you have the correct angle. The angle should be the corrected angle (true angle)");
                    ui.label("Le Rouleau Zv = 070°");
                    ui.label("Pot de fer Zv = 110°");
                    ui.label("La Truie Zv = 208°");
                } else if *step == 1 {
                    ui.label("Find the point on the map");
                } else if *step == 2 {
                    ui.label("Place the ruler on the point with the arrow pointing on the point");
                } else if *step == 3 {
                    ui.label("Align the point and the center of the ruler and the angle");
                } else if *step == 4 {
                    ui.label("Trace the line on the ruler");
                } else if *step == 5 {
                    ui.label("Trace the angle and some chevrons");
                } else if *step == 6 {
                    ui.label("Do the same for the other measure");
                } else if *step == 7 {
                    ui.label("Do the same for the last measure");
                } else if *step == 8 {
                    ui.label(
                        "You finished ! Now check the tutorial to convert a point to a coordinates",
                    );
                }
            }
            ShowEnum::PointToCoords(_step) => {
                ui.label("Todo");
            }
        }
    }

    #[allow(clippy::too_many_lines)]
    fn show(&mut self, ui: &mut egui::Ui, coords: (Pos2, Vec2, Vec2)) {
        match self {
            ShowEnum::Meridians => {
                for x in [
                    109.0,
                    218.0,
                    326.0,
                    MERIDIAN_FOURTH,
                    543.0,
                    651.0,
                    759.0,
                    868.0,
                ] {
                    let a = coords.0 + Vec2::new(coords.1.x * x, 0.0);
                    let b = coords.0 + Vec2::new(coords.1.x * x, coords.2.y);

                    ui.painter()
                        .line_segment([a, b], egui::Stroke::new(2.0, egui::Color32::LIGHT_RED));
                }
            }
            ShowEnum::Parallels => {
                for y in [23.0, 183.0, PARALLEL_THIRD, 502.0] {
                    let a = coords.0 + Vec2::new(0.0, coords.1.y * y);
                    let b = coords.0 + Vec2::new(coords.2.x, coords.1.y * y);

                    ui.painter()
                        .line_segment([a, b], egui::Stroke::new(2.0, egui::Color32::DARK_GREEN));
                }
            }
            ShowEnum::Mile => {
                let a = coords.0 + Vec2::new(-2.0, coords.1.y * 183.5);
                let b = coords.0 + Vec2::new(-2.0, coords.1.y * 215.5);
                ui.painter()
                    .line_segment([a, b], egui::Stroke::new(2.0, egui::Color32::RED));
            }
            ShowEnum::AmerPhareGrogueguez => {
                let rect =
                    egui::Rect::from_min_max(egui::pos2(408.6, 501.6), egui::pos2(434.0, 525.0));
                ui.painter().rect_stroke(
                    rect.translate(coords.0.to_vec2()),
                    0.0,
                    egui::Stroke::new(2.0, egui::Color32::RED),
                    egui::StrokeKind::Inside,
                );
            }
            ShowEnum::AmerPhareLaCalebasse => {
                let rect =
                    egui::Rect::from_min_max(egui::pos2(678.0, 551.0), egui::pos2(708.0, 576.0));
                ui.painter().rect_stroke(
                    rect.translate(coords.0.to_vec2()),
                    0.0,
                    egui::Stroke::new(2.0, egui::Color32::RED),
                    egui::StrokeKind::Inside,
                );
            }
            ShowEnum::AmerLocmariaquer => {
                let rect =
                    egui::Rect::from_min_max(egui::pos2(478.0, 298.0), egui::pos2(503.0, 321.0));
                ui.painter().rect_stroke(
                    rect.translate(coords.0.to_vec2()),
                    0.0,
                    egui::Stroke::new(2.0, egui::Color32::RED),
                    egui::StrokeKind::Inside,
                );
            }
            ShowEnum::AmerTeignouse => {
                let rect =
                    egui::Rect::from_min_max(egui::pos2(161.0, 277.0), egui::pos2(194.0, 300.0));
                ui.painter().rect_stroke(
                    rect.translate(coords.0.to_vec2()),
                    0.0,
                    egui::Stroke::new(2.0, egui::Color32::RED),
                    egui::StrokeKind::Inside,
                );
            }
            ShowEnum::AmerPhareLaTeignouse => {
                let rect =
                    egui::Rect::from_min_max(egui::pos2(149.0, 252.0), egui::pos2(170.0, 265.0));
                ui.painter().rect_stroke(
                    rect.translate(coords.0.to_vec2()),
                    0.0,
                    egui::Stroke::new(2.0, egui::Color32::RED),
                    egui::StrokeKind::Inside,
                );
            }
            ShowEnum::AmerErPalaire => {
                let rect =
                    egui::Rect::from_min_max(egui::pos2(311.0, 480.0), egui::pos2(335.0, 494.0));
                ui.painter().rect_stroke(
                    rect.translate(coords.0.to_vec2()),
                    0.0,
                    egui::Stroke::new(2.0, egui::Color32::RED),
                    egui::StrokeKind::Inside,
                );
            }
            ShowEnum::AmerErRouzes => {
                let rect =
                    egui::Rect::from_min_max(egui::pos2(328.0, 422.0), egui::pos2(347.0, 439.0));
                ui.painter().rect_stroke(
                    rect.translate(coords.0.to_vec2()),
                    0.0,
                    egui::Stroke::new(2.0, egui::Color32::RED),
                    egui::StrokeKind::Inside,
                );
            }
            ShowEnum::AmerPhareLaTurballe => {
                let rect =
                    egui::Rect::from_min_max(egui::pos2(824.0, 459.0), egui::pos2(851.0, 481.0));
                ui.painter().rect_stroke(
                    rect.translate(coords.0.to_vec2()),
                    0.0,
                    egui::Stroke::new(2.0, egui::Color32::RED),
                    egui::StrokeKind::Inside,
                );
            }
            ShowEnum::AmerPharePortHaliguen => {
                let rect =
                    egui::Rect::from_min_max(egui::pos2(75.0, 189.0), egui::pos2(102.0, 211.0));
                ui.painter().rect_stroke(
                    rect.translate(coords.0.to_vec2()),
                    0.0,
                    egui::Stroke::new(2.0, egui::Color32::RED),
                    egui::StrokeKind::Inside,
                );
            }
            ShowEnum::AmerFeuIleDumet => {
                let rect =
                    egui::Rect::from_min_max(egui::pos2(689.0, 305.0), egui::pos2(716.0, 327.0));
                ui.painter().rect_stroke(
                    rect.translate(coords.0.to_vec2()),
                    0.0,
                    egui::Stroke::new(2.0, egui::Color32::RED),
                    egui::StrokeKind::Inside,
                );
            }
            ShowEnum::AmerAlignmentClocher => {
                let rect =
                    egui::Rect::from_min_max(egui::pos2(306.0, 149.0), egui::pos2(325.0, 197.0));
                ui.painter().rect_stroke(
                    rect.translate(coords.0.to_vec2()),
                    0.0,
                    egui::Stroke::new(2.0, egui::Color32::RED),
                    egui::StrokeKind::Inside,
                );
            }
            ShowEnum::AmerTourelleKervoyal => {
                let rect =
                    egui::Rect::from_min_max(egui::pos2(786.0, 157.0), egui::pos2(810.0, 174.0));
                ui.painter().rect_stroke(
                    rect.translate(coords.0.to_vec2()),
                    0.0,
                    egui::Stroke::new(2.0, egui::Color32::RED),
                    egui::StrokeKind::Inside,
                );
            }
            ShowEnum::AmerKerdonis => {
                let rect =
                    egui::Rect::from_min_max(egui::pos2(123.0, 524.0), egui::pos2(177.0, 549.0));
                ui.painter().rect_stroke(
                    rect.translate(coords.0.to_vec2()),
                    0.0,
                    egui::Stroke::new(2.0, egui::Color32::RED),
                    egui::StrokeKind::Inside,
                );
            }
            _ => {}
        }
    }
}

pub fn draw_compass(p: &egui::Painter, rect: egui::Rect) {
    use egui::{Color32, Pos2, Stroke};

    let center = rect.center();
    let r = rect.width().min(rect.height()) * 0.32;

    let white = Color32::WHITE;
    let gray = Color32::GRAY;

    // 8 directions
    for i in 0..8 {
        let angle = std::f32::consts::TAU * i as f32 / 8.0 - std::f32::consts::FRAC_PI_2;

        let tip = Pos2::new(center.x + r * angle.cos(), center.y + r * angle.sin());

        let base_r = r * 0.12;
        let side = egui::vec2(-angle.sin(), angle.cos()) * base_r;

        let base = center + egui::vec2(angle.cos(), angle.sin()) * base_r;

        // Alternate black/white compass points
        let color = if i % 2 == 0 { white } else { gray };

        p.add(egui::Shape::convex_polygon(
            vec![tip, base + side, center, base - side],
            color,
            Stroke::new(1.0, white),
        ));
    }

    // Outer circle
    p.circle_stroke(center, r, Stroke::new(1.5, white));

    // Center circle
    p.circle_filled(center, r * 0.06, white);
    // 8 directions
    for i in 0..8 {
        let angle = std::f32::consts::TAU * i as f32 / 8.0 - std::f32::consts::FRAC_PI_2;

        let tip = Pos2::new(center.x + r * angle.cos(), center.y + r * angle.sin());

        let base_r = r * 0.12;
        let side = egui::vec2(-angle.sin(), angle.cos()) * base_r;

        let base = center + egui::vec2(angle.cos(), angle.sin()) * base_r;

        // Alternate black/white compass points
        let color = if i % 2 == 0 { white } else { gray };

        p.add(egui::Shape::convex_polygon(
            vec![tip, base + side, center, base - side],
            color,
            Stroke::new(1.0, white),
        ));
    }

    for i in 0..8 {
        let degrees = i * 45;

        let angle = std::f32::consts::TAU * i as f32 / 8.0 - std::f32::consts::FRAC_PI_2;

        let pos = center + egui::vec2(angle.cos(), angle.sin()) * (r * 1.18);

        p.text(
            pos,
            egui::Align2::CENTER_CENTER,
            format!("{degrees}°"),
            egui::FontId::proportional(14.0),
            white,
        );
    }
}

pub fn draw_earth_diagram(p: &egui::Painter, rect: egui::Rect) {
    use egui::{Color32, Pos2, Stroke, Vec2};

    let center = rect.center();
    let r = rect.width().min(rect.height()) * 0.43;
    let color = Color32::WHITE;
    let stroke = Stroke::new(1.8, color);

    // Coordinates: angle in radians, 0 = right, PI/2 = up
    let point = |angle: f32, radius: f32| {
        Pos2::new(
            center.x + radius * angle.cos(),
            center.y - radius * angle.sin(),
        )
    };

    // Earth circle
    p.circle_stroke(center, r, stroke);

    // Equator
    p.line_segment(
        [center - Vec2::X * r * 1.15, center + Vec2::X * r * 1.15],
        stroke,
    );

    // North-South axis
    p.line_segment(
        [center - Vec2::Y * r * 1.15, center + Vec2::Y * r * 1.15],
        stroke,
    );
    let font = egui::FontId::proportional(10.0);

    // North pole
    p.text(
        Pos2::new(center.x + r * 0.5, center.y - r - 10.0),
        egui::Align2::CENTER_CENTER,
        "North pole",
        font.clone(),
        color,
    );

    // Equator label
    p.text(
        center - Vec2::X * r * 0.65 + Vec2::Y * 10.0,
        egui::Align2::CENTER_CENTER,
        "Equator",
        font.clone(),
        color,
    );

    // Two close meridians (illustrative angular separation)
    let a1 = 2.08;
    let a2 = 2.17;

    p.line_segment([center, point(a1, r * 1.12)], stroke);
    p.line_segment([center, point(a2, r * 1.12)], stroke);

    // 1852 m label
    p.text(
        point(a2, r * 1.28),
        egui::Align2::CENTER_CENTER,
        "1852 m",
        font.clone(),
        color,
    );

    // 1°/60 label
    p.text(
        point(a1, r * 0.78) + Vec2::new(15.0, -15.0),
        egui::Align2::CENTER_CENTER,
        "1°/60",
        font.clone(),
        color,
    );

    // 10,000 km label
    p.text(
        point(2.65, r * 1.08),
        egui::Align2::CENTER_CENTER,
        "10,000 km",
        font.clone(),
        color,
    );

    // 90 degree arc
    let arc: Vec<Pos2> = (0..=30)
        .map(|i| {
            let angle = std::f32::consts::FRAC_PI_2 + std::f32::consts::FRAC_PI_2 * i as f32 / 30.0;
            point(angle, r * 0.25)
        })
        .collect();

    p.add(egui::Shape::line(arc, stroke));

    p.text(
        center + Vec2::new(-r * 0.30, -r * 0.15),
        egui::Align2::CENTER_CENTER,
        "90°",
        font.clone(),
        color,
    );
}

pub fn draw_meridians(p: &egui::Painter, c: egui::Pos2, r: f32) {
    for i in 0..12 {
        let lon = std::f32::consts::PI * i as f32 / 12.0;
        let points: Vec<_> = (0..=50)
            .map(|j| {
                let lat = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * j as f32 / 50.0;

                egui::pos2(c.x + r * lon.cos() * lat.cos(), c.y - r * lat.sin())
            })
            .collect();

        p.add(egui::Shape::line(
            points,
            egui::Stroke::new(1.0, egui::Color32::LIGHT_RED),
        ));
    }

    p.circle_stroke(c, r, egui::Stroke::new(2.0, egui::Color32::WHITE));
}

pub fn draw_parallels(p: &egui::Painter, c: egui::Pos2, r: f32) {
    for i in 1..12 {
        let lat = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * i as f32 / 12.0;

        let points: Vec<_> = (0..=100)
            .map(|j| {
                let lon = 2.0 * std::f32::consts::PI * j as f32 / 100.0;

                egui::pos2(c.x + r * lat.cos() * lon.cos(), c.y - r * lat.sin())
            })
            .collect();

        p.add(egui::Shape::line(
            points,
            egui::Stroke::new(1.0, egui::Color32::DARK_GREEN),
        ));
    }

    p.circle_stroke(c, r, egui::Stroke::new(2.0, egui::Color32::WHITE));
}

impl LoadedState {
    fn from_data((url, pos, scale, vec): (&str, Pos2, Vec2, Vec2)) -> Self {
        Self {
            show_enum: None,
            texture_url: url.to_string(),
            coords: (pos, scale, vec),
            // texture: None,
            dragging: false,
            scene_rect: egui::Rect::ZERO,
            ruler: Ruler::default(),
            lines: Vec::new(),
            rect: (
                false,
                egui::Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(50.0, 50.0)),
            ),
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
                self.ruler.ui(ui);
                let painter = ui.painter();

                for (i, rect) in self.lines.iter_mut().enumerate() {
                    let id = ui.scope_id().with(i);

                    let mut a = rect.0;
                    let mut b = rect.1;

                    // Start handle
                    let ra = egui::Rect::from_center_size(a, egui::vec2(12.0, 12.0));
                    let rb = egui::Rect::from_center_size(b, egui::vec2(12.0, 12.0));

                    let resp_a = ui.interact(ra, id.with("a"), egui::Sense::drag());
                    let resp_b = ui.interact(rb, id.with("b"), egui::Sense::drag());

                    if resp_a.dragged() {
                        a += resp_a.drag_delta();
                    }

                    if resp_b.dragged() {
                        b += resp_b.drag_delta();
                    }

                    // Draw line
                    painter.line_segment([a, b], egui::Stroke::new(rect.2, egui::Color32::BLACK));

                    // Draw handles
                    painter.circle_filled(a, rect.2 * 3.0, egui::Color32::GREEN);
                    painter.circle_filled(b, rect.2 * 3.0, egui::Color32::RED);

                    *rect = (a, b, rect.2);
                }

                if self.rect.0 {
                    let handle_size = 12.0;
                    // Rectangle
                    let rect = &mut self.rect.1;
                    ui.painter().rect_stroke(
                        *rect,
                        0.0,
                        egui::Stroke::new(2.0, egui::Color32::ORANGE),
                        egui::StrokeKind::Inside,
                    );

                    // Invisible interaction zones
                    let min_handle = egui::Rect::from_center_size(
                        rect.min,
                        egui::vec2(handle_size, handle_size),
                    );

                    let max_handle = egui::Rect::from_center_size(
                        rect.max,
                        egui::vec2(handle_size, handle_size),
                    );

                    // Interactions
                    let min_response = ui.interact(
                        min_handle,
                        egui::Id::unique("min_handle"),
                        egui::Sense::drag(),
                    );

                    let max_response = ui.interact(
                        max_handle,
                        egui::Id::unique("max_handle"),
                        egui::Sense::drag(),
                    );

                    let body_response =
                        ui.interact(*rect, egui::Id::unique("rect_body"), egui::Sense::drag());

                    // Resize min
                    if min_response.dragged() {
                        rect.min += min_response.drag_delta();
                    }

                    // Resize max
                    if max_response.dragged() {
                        rect.max += max_response.drag_delta();
                    }

                    // Move entire rectangle
                    if body_response.dragged() {
                        let delta = body_response.drag_delta();
                        rect.min += delta;
                        rect.max += delta;
                    }
                }
                if let Some(show_enum) = &mut self.show_enum {
                    match show_enum {
                        ShowEnum::UseCras(step) => match step {
                            UseCrasSteps::Basic => {}
                            UseCrasSteps::Meridians => {
                                let rect = egui::Rect::from_min_max(
                                    egui::pos2(401.0, 300.0),
                                    egui::pos2(437.0, 331.0),
                                );
                                ui.painter().rect_stroke(
                                    rect.translate(self.coords.0.to_vec2()),
                                    0.0,
                                    egui::Stroke::new(2.0, egui::Color32::RED),
                                    egui::StrokeKind::Inside,
                                );
                                // ui.ctx().request_repaint();
                                if (ui.ctx().input(|i| i.time) % 2.0) > 1.0 {
                                    let x = MERIDIAN_FOURTH;
                                    let a = self.coords.0 + Vec2::new(self.coords.1.x * x, 0.0);
                                    let b = self.coords.0
                                        + Vec2::new(self.coords.1.x * x, self.coords.2.y);
                                    ui.painter().line_segment(
                                        [a, b],
                                        egui::Stroke::new(2.0, egui::Color32::LIGHT_RED),
                                    );
                                }
                                self.ruler.show = true;
                                self.ruler.bg = YELLOW_RULER;
                                self.ruler.rotation = 330_f32.to_radians();
                                self.ruler.position = egui::pos2(143.3, 384.8);
                            }
                            UseCrasSteps::Parallels => {
                                let rect = egui::Rect::from_min_max(
                                    egui::pos2(401.0, 300.0),
                                    egui::pos2(437.0, 331.0),
                                );
                                ui.painter().rect_stroke(
                                    rect.translate(self.coords.0.to_vec2()),
                                    0.0,
                                    egui::Stroke::new(2.0, egui::Color32::RED),
                                    egui::StrokeKind::Inside,
                                );
                                // ui.ctx().request_repaint();
                                if (ui.ctx().input(|i| i.time) % 2.0) > 1.0 {
                                    let y = PARALLEL_THIRD;
                                    let coords = self.coords;
                                    let a = coords.0 + Vec2::new(0.0, coords.1.y * y);
                                    let b = coords.0 + Vec2::new(coords.2.x, coords.1.y * y);

                                    ui.painter().line_segment(
                                        [a, b],
                                        egui::Stroke::new(2.0, egui::Color32::DARK_GREEN),
                                    );
                                }
                                self.ruler.show = true;
                                self.ruler.bg = YELLOW_RULER;
                                self.ruler.rotation = 330_f32.to_radians();
                                self.ruler.position = egui::pos2(80.4, 251.9);
                            }
                        },
                        ShowEnum::PlacePoint(step) => {
                            let result = if *step == 1 {
                                let rect = egui::Rect::from_min_max(
                                    egui::pos2(195.0, 364.0),
                                    egui::pos2(223.0, 389.0),
                                );
                                ui.painter().rect_stroke(
                                    rect.translate(self.coords.0.to_vec2()),
                                    0.0,
                                    egui::Stroke::new(2.0, egui::Color32::RED),
                                    egui::StrokeKind::Inside,
                                );
                                None
                            } else if *step == 2 {
                                let rect = egui::Rect::from_min_max(
                                    egui::pos2(195.0, 364.0),
                                    egui::pos2(223.0, 389.0),
                                );
                                ui.painter().rect_stroke(
                                    rect.translate(self.coords.0.to_vec2()),
                                    0.0,
                                    egui::Stroke::new(2.0, egui::Color32::RED),
                                    egui::StrokeKind::Inside,
                                );
                                Some((Pos2::new(-124.0, 376.0), 340.0_f32))
                            } else if *step == 3 {
                                let rect = egui::Rect::from_min_max(
                                    egui::pos2(204.0, 400.0),
                                    egui::pos2(225.0, 419.0),
                                );
                                ui.painter().rect_stroke(
                                    rect.translate(self.coords.0.to_vec2()),
                                    0.0,
                                    egui::Stroke::new(2.0, egui::Color32::RED),
                                    egui::StrokeKind::Inside,
                                );

                                ui.painter().arrow(
                                    Pos2::new(247.0, 605.0), // + self.coords.0.to_vec2(),
                                    Vec2::new(0.0, -221.0),
                                    Stroke::new(2.0, Color32::RED),
                                );
                                Some((Pos2::new(-60.5, 429.5), 339.72_f32))
                            } else if *step == 4 {
                                ui.painter().line_segment(
                                    [Pos2::new(276.0, 405.0), Pos2::new(78.0, 479.0)],
                                    Stroke::new(2.0, Color32::BLACK),
                                );
                                Some((Pos2::new(-60.5, 429.5), 339.72_f32))
                            } else if *step == 5 {
                                first_line(ui, self.coords.0.to_vec2());
                                Some((Pos2::new(-60.5, 469.5), 339.72_f32))
                            } else if *step == 6 {
                                first_line(ui, self.coords.0.to_vec2());
                                second_line(ui, self.coords.0.to_vec2());
                                Some((Pos2::new(-18.2, 491.1), 20_f32))
                            } else if *step == 7 {
                                first_line(ui, self.coords.0.to_vec2());
                                second_line(ui, self.coords.0.to_vec2());
                                third_line(ui, self.coords.0.to_vec2());
                                Some((Pos2::new(-93.1, 473.1), 118_f32))
                            } else if *step == 8 {
                                first_line(ui, self.coords.0.to_vec2());
                                second_line(ui, self.coords.0.to_vec2());
                                third_line(ui, self.coords.0.to_vec2());

                                Some((Pos2::new(-18.2, 191.1), 0_f32))
                            } else {
                                None
                            };
                            if let Some((target, rotation)) = result {
                                self.ruler.show = true;
                                self.ruler.bg = Color32::from_rgba_unmultiplied(255, 0, 0, 125);
                                let x = ui.ctx().animate_value_with_time(
                                    egui::Id::unique("rect_x"),
                                    target.x,
                                    0.5,
                                );

                                let y = ui.ctx().animate_value_with_time(
                                    egui::Id::unique("rect_y"),
                                    target.y,
                                    0.5,
                                );
                                let angle = ui.ctx().animate_value_with_time(
                                    egui::Id::unique("rect_rotation"),
                                    rotation.to_radians(),
                                    0.5,
                                );
                                self.ruler.position = Pos2::new(x, y);
                                self.ruler.rotation = angle;
                            }
                        }
                        ShowEnum::PointToCoords(_step) => {
                            // TODO
                        }
                        _ => {
                            show_enum.show(ui, self.coords);
                        }
                    }
                }
            });
        ui_settings(ui, |ui| {
            ui.collapsing("Menu", |ui| {
                self.ruler.ui_settings(ui);
                ui.collapsing("Map settings", |ui| {
                    ui.horizontal(|ui| {
                        ui.horizontal(|ui| {
                            ui.label("Pos min");
                            ui.add(DragValue::new(&mut self.coords.0.x));
                            ui.add(DragValue::new(&mut self.coords.0.y));
                        });
                        ui.horizontal(|ui| {
                            ui.label("Scale");
                            ui.add(DragValue::new(&mut self.coords.1.x));
                            ui.add(DragValue::new(&mut self.coords.1.x));
                        });
                        ui.horizontal(|ui| {
                            ui.label("Pos max");
                            ui.add(DragValue::new(&mut self.coords.2.x));
                            ui.add(DragValue::new(&mut self.coords.2.y));
                        });
                    });
                });
                ui.collapsing("Lines", |ui| {
                    let mut index_to_remove = None;
                    for (idx, one_line) in self.lines.iter_mut().enumerate() {
                        ui.horizontal(|ui| {
                            ui.add(DragValue::new(&mut one_line.0.x));
                            ui.add(DragValue::new(&mut one_line.0.y));
                            ui.add(DragValue::new(&mut one_line.1.x));
                            ui.add(DragValue::new(&mut one_line.1.y));
                            ui.add(DragValue::new(&mut one_line.2));
                            if ui.button("x").clicked() {
                                index_to_remove = Some(idx);
                            }
                        });
                    }
                    if let Some(i) = index_to_remove {
                        self.lines.remove(i);
                    }
                    if ui.button("Add one").clicked() {
                        self.lines
                            .push((Pos2::new(0.0, 0.0), Pos2::new(100.0, 100.0), 2.0));
                    }
                });
                ui.collapsing("Rect", |ui| {
                    ui.checkbox(&mut self.rect.0, "Show rect");
                    if self.rect.0 {
                        ui.label(format!(
                            "egui::Rect::from_min_max(egui::pos2({}.0, {}.0), egui::pos2({}.0, {}.0));",
                            self.rect.1.translate(-self.coords.0.to_vec2()).min.x.round(),
                            self.rect.1.translate(-self.coords.0.to_vec2()).min.y.round(),
                            self.rect.1.translate(-self.coords.0.to_vec2()).max.x.round(),
                            self.rect.1.translate(-self.coords.0.to_vec2()).max.y.round(),
                        ));
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Show");
                    egui::ComboBox::new(Id::unique("combox_box"), "")
                        .selected_text(if let Some(e) = &self.show_enum {
                            e.to_string()
                        } else {
                            "Nothing".to_string()
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.show_enum, None, "Nothing");
                            ShowEnum::show_select(&mut self.show_enum, ui);
                        });
                });
            });
            if let Some(s) = &mut self.show_enum {
                s.show_help(ui);
            }
        });
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Ruler {
    show: bool,
    position: egui::Pos2,
    size: egui::Vec2,
    rotation: f32,
    bg: Color32,
}

impl Default for Ruler {
    fn default() -> Self {
        Self {
            show: false,
            position: egui::pos2(100.0, 100.0),
            size: egui::vec2(2285.0 / 4.0, 585.0 / 4.0),
            rotation: 0.0,
            bg: egui::Color32::from_rgba_unmultiplied(255, 255, 255, 50),
        }
    }
}

impl Ruler {
    fn ui_settings(&mut self, ui: &mut egui::Ui) {
        CollapsingState::load_with_default_open(ui.ctx(), Id::unique("ruler_options"), false)
            .show_header(ui, |ui| {
                ui.checkbox(&mut self.show, "");
                ui.label("Ruler");
                ui.button("⟳").clicked().then(|| {
                    *self = Self::default();
                });
            })
            .body(|ui| {
                ui.label(format!(
                    "Position: {:.1} {:.1}",
                    self.position.x, self.position.y
                ));
                ui.horizontal(|ui| {
                    ui.label("Dimensions");
                    let old_width = self.size.x;
                    let mut width = self.size.x;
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
                        self.size = egui::vec2(width, self.size.y * scale);
                    }
                    ui.label(format!("x {:.1}", self.size.y));
                });
                ui.horizontal(|ui| {
                    ui.label("Rotation:");

                    let mut deg = self.rotation.to_degrees();
                    if ui
                        .add(egui::Slider::new(&mut deg, 0.0..=360.0).suffix("°"))
                        .changed()
                    {
                        self.rotation = deg.to_radians();
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Back color:");

                    ui.color_edit_button_srgba(&mut self.bg);
                });
            });
    }

    fn ui(&mut self, ui: &mut egui::Ui) {
        if self.show {
            let image_rect = egui::Rect::from_min_size(self.position, self.size);

            let response = ui.allocate_rect(image_rect, egui::Sense::click_and_drag());
            let center = image_rect.center();
            let rot = egui::emath::Rot2::from_angle(self.rotation);
            let half = self.size / 2.0;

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
                self.bg,
                egui::Stroke::NONE,
            ));
            let image = Image::new("https://yakb.n4n5.dev/cras.png");
            image
                .rotate(self.rotation, egui::Vec2::splat(0.5))
                .paint_at(ui, image_rect);

            let center = image_rect.center();
            let rot = egui::emath::Rot2::from_angle(self.rotation);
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

                let s = sign * 10.0;
                let arrow = egui::Stroke::new(2.0, white);

                let p1 = pos + egui::vec2(-7.0 * sign, 7.0);
                let p2 = p1 + egui::vec2(0.0, -10.0);
                let p3 = p2 + egui::vec2(s, 0.0);
                let p4 = p3 + egui::vec2(0.0, 10.0);

                let painter = ui.painter();

                // Three bars
                painter.line_segment([p1, p2], arrow);
                painter.line_segment([p2, p3], arrow);
                painter.line_segment([p3, p4], arrow);

                // Larger arrow tip
                painter.line_segment([p4, p4 + egui::vec2(-6.0, -7.0)], arrow);
                painter.line_segment([p4, p4 + egui::vec2(6.0, -7.0)], arrow);

                if btn.clicked() {
                    self.rotation = (self.rotation + sign * step).rem_euclid(std::f32::consts::TAU);
                }
            }

            // Move image while dragging
            if response.dragged() {
                self.position += response.drag_delta();
            }

            // Keep the new position and repaint
            if response.dragged() {
                ui.ctx().request_repaint();
            }
        }
    }
}

impl HauturierApp {
    pub(crate) fn show(&mut self, ui: &mut egui::Ui, _error_manager: &mut ErrorManager) {
        egui::CentralPanel::default()
            .frame(Frame::NONE)
            .show(ui, |ui| match &mut self.inner {
                AppState::Start(custom_url) => {
                    let mut data = None;
                    ui.label("You should load the map image from an URL");
                    ui.separator();
                    ui.label("Full resolution map, takes a lot a memory, may crash on phone");
                    ui.horizontal(|ui| {
                        ui.label(IMAGE_URL.0);
                        if ui.button("Load").clicked() {
                            data = Some(IMAGE_URL);
                        }
                    });
                    ui.separator();
                    ui.label("Low resolution map");
                    ui.horizontal(|ui| {
                        ui.label(IMAGE_URL_2.0);
                        if ui.button("Load").clicked() {
                            data = Some(IMAGE_URL_2);
                        }
                    });
                    ui.separator();
                    ui.label("Custom URL (you will need to scale it)");
                    ui.horizontal(|ui| {
                        ui.text_edit_singleline(custom_url);
                        if ui.button("Load").clicked() {
                            data = Some((
                                custom_url,
                                Pos2::new(0.0, 0.0),
                                Vec2::new(0.0, 0.0),
                                Vec2::new(0.0, 0.0),
                            ));
                        }
                    });
                    if let Some(u) = data {
                        self.inner = Loaded(LoadedState::from_data(u));
                    }
                }
                AppState::Loaded(s) => {
                    s.show(ui);
                }
            });
    }
}

fn step_bar<T: Copy + PartialEq + Display>(
    ui: &mut egui::Ui,
    current: &mut T,
    steps: &[T],
    label: impl Fn(T) -> String,
    wrap: bool,
) {
    let Some(i) = steps.iter().position(|s| s == current) else {
        return;
    };

    let (prev, next) = if wrap {
        (
            Some(steps[(i + steps.len() - 1) % steps.len()]),
            Some(steps[(i + 1) % steps.len()]),
        )
    } else {
        (
            i.checked_sub(1).map(|p| steps[p]),
            steps.get(i + 1).copied(),
        )
    };

    ui.horizontal(|ui| {
        if ui
            .add_enabled(prev.is_some(), egui::Button::new("⬅"))
            .clicked()
            && let Some(p) = prev
        {
            *current = p;
        }

        ui.label(label(*current));

        if ui
            .add_enabled(next.is_some(), egui::Button::new("➡"))
            .clicked()
            && let Some(n) = next
        {
            *current = n;
        }
    });
}
