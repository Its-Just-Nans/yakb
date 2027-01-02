//! Yakb app

use bladvak::{
    BladvakApp, ErrorManager,
    app::BladvakPanel,
    eframe::{self, egui},
    egui_extras,
};

use crate::boat_wind_app::BoatWindApp;
use crate::coordinates_app::CoordConverterApp;
use crate::eye_diagram_app::EyeDiagramApp;
use crate::fft_app::FFTApp;
use crate::hauturier_app::HauturierApp;
use crate::macros::define_animations;
use crate::motion_calculator_app::MotionCalculatorApp;
use crate::swr_app::WaveApp;
use crate::unit_circle_app::UnitCircleApp;
use crate::vector_app::VectorApp;

define_animations! {
    /// SWR animation
    Swr(WaveApp) {
        title: "SWR",
        name: "swr",
    },
    /// Vector animation
    Vector(VectorApp) {
        title: "Vector",
        name: "vector",
    },
    /// Unit circle animation
    UnitCircle(UnitCircleApp) {
        title: "Unit Circle",
        name: "unit_circle",
    },
    /// Boat wind animation
    BoatWind(BoatWindApp) {
        title: "Boat wind",
        name: "boat_wind",
    },
    /// Coord converter animation
    Coords(CoordConverterApp) {
        title: "Coordinates",
        name: "coordinates",
    },
    /// Eye diagram animation
    EyeDiagram(EyeDiagramApp) {
        title: "Eye diagram",
        name: "eye_diagram",
    },
    /// Motion Calculator App
    MotionCalculator(MotionCalculatorApp) {
        title: "Motion calculator",
        name: "motion_calculator",
    },
    /// FFT App
    FFTApp(FFTApp) {
        title: "Fast Fourier Transform",
        name: "fft",
    },
    HauturierApp(HauturierApp) {
        title: "Hauturier",
        name: "hauturier",
    }
}

/// Yakb app
#[derive(serde::Serialize, serde::Deserialize, Debug, Default)]
pub struct YakbApp {
    /// current animation
    animation: Animation,
}

impl BladvakApp<'_> for YakbApp {
    fn try_new_with_args(
        #[cfg_attr(not(target_arch = "wasm32"), allow(unused_mut))] mut saved_state: Self,
        #[cfg_attr(not(target_arch = "wasm32"), allow(unused))] cc: &eframe::CreationContext<'_>,
        _args: &[String],
        _error_manager: &mut bladvak::ErrorManager,
        _file_handler: &mut bladvak::file_handler::FileHandler,
    ) -> Result<Self, bladvak::AppError> {
        // This is also where you can customize the look and feel of egui using
        // `cc.egui_ctx.set_visuals` and `cc.egui_ctx.set_fonts`.
        egui_extras::install_image_loaders(&cc.egui_ctx);

        #[cfg(target_arch = "wasm32")]
        {
            if let Some(names) = cc
                .integration_info
                .web_info
                .location
                .query_map
                .get("animation")
                && let Some(name) = names.first()
                && let Ok(anim) = Animation::try_from(name.as_str())
            {
                saved_state.animation = anim;
            }
        }
        Ok(saved_state)
    }

    fn name() -> String {
        env!("CARGO_PKG_NAME").to_string()
    }

    fn version() -> String {
        env!("CARGO_PKG_VERSION").to_string()
    }

    fn repo_url() -> String {
        "https://github.com/Its-Just-Nans/yakb".to_string()
    }

    fn central_panel(
        &mut self,
        ui: &mut egui::Ui,
        error_manager: &mut bladvak::ErrorManager,
        _panel_list: &mut [std::boxed::Box<dyn BladvakPanel<App = Self>>],
    ) {
        self.animation.show(ui, error_manager);
    }

    fn menu_file(&mut self, ui: &mut egui::Ui, _error_manager: &mut bladvak::ErrorManager) {
        ui.menu_button("Animation", |ui| {
            self.show_menu(ui);
        });
    }
}
