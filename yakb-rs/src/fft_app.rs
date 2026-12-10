//! FFT App

use bladvak::{
    ErrorManager,
    eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2},
};
use num_complex::Complex64;
use std::f64::consts::PI;

const N: usize = 512;

#[derive(PartialEq, Debug, serde::Serialize, serde::Deserialize)]
enum SignalType {
    Sinusoidal,
    Rectangular,
}

/// FFT App
#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub(crate) struct FFTApp {
    signal_type: SignalType,
    signal: Vec<f64>,
    fft: Vec<Complex64>,
}

impl Default for FFTApp {
    fn default() -> Self {
        Self::new()
    }
}

impl FFTApp {
    fn new() -> Self {
        let mut app = Self {
            signal_type: SignalType::Sinusoidal,
            signal: Vec::new(),
            fft: Vec::new(),
        };

        app.recalculate();
        app
    }

    fn recalculate(&mut self) {
        self.signal = match self.signal_type {
            SignalType::Sinusoidal => (0..N)
                .map(|i| {
                    let t = i as f64 / N as f64;
                    (2.0 * PI * 40.0 * t).sin()
                })
                .collect(),

            SignalType::Rectangular => (0..N)
                .map(|i| {
                    let t = i as f64 / N as f64;

                    if (0.25..0.75).contains(&t) { 1.0 } else { 0.0 }
                })
                .collect(),
        };

        self.fft = fft(&self
            .signal
            .iter()
            .map(|&v| Complex64::new(v, 0.0))
            .collect::<Vec<_>>());
    }

    fn draw_graph(ui: &mut egui::Ui, values: &[f64], title: &str, y_min: f64, y_max: f64) {
        ui.label(egui::RichText::new(title).size(18.0).strong());

        let available_width = ui.available_width();

        let (response, painter) =
            ui.allocate_painter(Vec2::new(available_width, 220.0), egui::Sense::hover());

        let rect = response.rect;

        let left = rect.left() + 45.0;
        let right = rect.right() - 10.0;
        let top = rect.top() + 10.0;
        let bottom = rect.bottom() - 25.0;

        let graph_rect = Rect::from_min_max(Pos2::new(left, top), Pos2::new(right, bottom));

        let to_screen = |index: usize, value: f64| -> Pos2 {
            let x = left + index as f32 / (values.len() - 1) as f32 * (right - left);

            let y = bottom - ((value - y_min) / (y_max - y_min)) as f32 * (bottom - top);

            Pos2::new(x, y)
        };

        // Background
        painter.rect_filled(graph_rect, 0.0, Color32::from_gray(25));

        // Horizontal grid
        for i in 0..=4 {
            let y = top + (bottom - top) * i as f32 / 4.0;

            painter.line_segment(
                [Pos2::new(left, y), Pos2::new(right, y)],
                Stroke::new(1.0, Color32::DARK_GRAY),
            );
        }

        // Vertical axis
        painter.line_segment(
            [Pos2::new(left, top), Pos2::new(left, bottom)],
            Stroke::new(1.0, Color32::WHITE),
        );

        // Signal
        for i in 0..values.len() - 1 {
            painter.line_segment(
                [to_screen(i, values[i]), to_screen(i + 1, values[i + 1])],
                Stroke::new(2.0, Color32::LIGHT_BLUE),
            );
        }

        // Axis labels
        painter.text(
            Pos2::new(left, bottom + 8.0),
            egui::Align2::CENTER_TOP,
            "0",
            egui::FontId::default(),
            Color32::WHITE,
        );

        painter.text(
            Pos2::new(right, bottom + 8.0),
            egui::Align2::CENTER_TOP,
            "N",
            egui::FontId::default(),
            Color32::WHITE,
        );

        let max_amplitude = values
            .iter()
            .map(|v| v.abs())
            .fold(0.0_f64, f64::max)
            .max(0.01);

        painter.text(
            Pos2::new(left, top),
            egui::Align2::LEFT_TOP,
            format!("{max_amplitude:.3}"),
            egui::FontId::default(),
            Color32::WHITE,
        );
    }

    fn draw_fft(ui: &mut egui::Ui, fft: &[Complex64], signal_type: &SignalType) {
        ui.label(
            egui::RichText::new("FFT - Frequency Spectrum")
                .size(18.0)
                .strong(),
        );

        let available_width = ui.available_width();

        let (response, painter) =
            ui.allocate_painter(Vec2::new(available_width, 260.0), egui::Sense::hover());

        let rect = response.rect;

        let left = rect.left() + 45.0;
        let right = rect.right() - 10.0;
        let top = rect.top() + 10.0;
        let bottom = rect.bottom() - 30.0;

        let graph_rect = Rect::from_min_max(Pos2::new(left, top), Pos2::new(right, bottom));

        painter.rect_filled(graph_rect, 0.0, Color32::from_gray(25));

        // Center frequency zero
        let center_x = left.midpoint(right);

        // Zero axis
        painter.line_segment(
            [Pos2::new(center_x, top), Pos2::new(center_x, bottom)],
            Stroke::new(1.5, Color32::WHITE),
        );

        // Frequency bins shifted to [-N/2, N/2)
        let shifted: Vec<f64> = (0..N)
            .map(|i| {
                let index = (i + N / 2) % N;
                match signal_type {
                    SignalType::Sinusoidal => fft[index].norm() / N as f64,
                    SignalType::Rectangular => fft[index].re / N as f64,
                }
            })
            .collect();

        let max_amplitude = shifted
            .iter()
            .map(|v| v.abs())
            .fold(0.0_f64, f64::max)
            .max(0.01);

        // Horizontal zero line
        let y_min = -0.35;
        let y_max = 0.55;
        let zero_y = bottom - ((0.0 - y_min) / (y_max - y_min)) as f32 * (bottom - top);

        painter.line_segment(
            [Pos2::new(left, zero_y), Pos2::new(right, zero_y)],
            Stroke::new(1.0, Color32::DARK_GRAY),
        );

        // Draw spectrum as stems
        for (i, value) in shifted.iter().enumerate() {
            let x = left + i as f32 / N as f32 * (right - left);

            let y = bottom - (value / max_amplitude) as f32 * (bottom - top) * 0.9;

            painter.line_segment(
                [Pos2::new(x, bottom), Pos2::new(x, y)],
                Stroke::new(1.5, Color32::LIGHT_GREEN),
            );
        }

        // Frequency labels
        for frequency in [-256, -128, 0, 128, 255] {
            let x = left + (frequency + 256) as f32 / N as f32 * (right - left);

            painter.text(
                Pos2::new(x, bottom + 8.0),
                egui::Align2::CENTER_TOP,
                frequency.to_string(),
                egui::FontId::default(),
                Color32::WHITE,
            );
        }

        // Maximum amplitude label
        painter.text(
            Pos2::new(left, top),
            egui::Align2::LEFT_TOP,
            format!("{max_amplitude:.3}"),
            egui::FontId::default(),
            Color32::WHITE,
        );
    }
}

impl FFTApp {
    pub(crate) fn show(&mut self, ui: &mut egui::Ui, _error_manager: &mut ErrorManager) {
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.heading("FFT Signal Visualizer");

                ui.add_space(10.0);

                // Signal selection
                ui.horizontal(|ui| {
                    ui.label("Signal:");

                    let previous = match self.signal_type {
                        SignalType::Sinusoidal => 0,
                        SignalType::Rectangular => 1,
                    };

                    let mut selected = previous;

                    egui::ComboBox::from_id_salt("signal_selector")
                        .selected_text(match self.signal_type {
                            SignalType::Sinusoidal => "Sinusoidal",
                            SignalType::Rectangular => "Rectangular",
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut selected, 0, "Sinusoidal");

                            ui.selectable_value(&mut selected, 1, "Rectangular");
                        });

                    if selected != previous {
                        self.signal_type = match selected {
                            0 => SignalType::Sinusoidal,
                            _ => SignalType::Rectangular,
                        };

                        self.recalculate();
                    }
                });

                ui.add_space(20.0);

                // First graph: Input signal
                Self::draw_graph(ui, &self.signal, "Input Signal", -1.2, 1.2);

                ui.add_space(30.0);

                ui.separator();

                ui.add_space(20.0);

                // Second graph: FFT
                Self::draw_fft(ui, &self.fft, &self.signal_type);

                ui.add_space(20.0);
            });
        });
    }
}

// Cooley-Tukey radix-2 FFT
fn fft(signal: &[Complex64]) -> Vec<Complex64> {
    let n = signal.len();

    if n <= 1 {
        return signal.to_vec();
    }

    let even: Vec<Complex64> = signal.iter().step_by(2).copied().collect();

    let odd: Vec<Complex64> = signal.iter().skip(1).step_by(2).copied().collect();

    let even_fft = fft(&even);
    let odd_fft = fft(&odd);

    let mut result = vec![Complex64::new(0.0, 0.0); n];

    for k in 0..n / 2 {
        let angle = -2.0 * PI * k as f64 / n as f64;

        let twiddle = Complex64::from_polar(1.0, angle);

        let t = twiddle * odd_fft[k];

        result[k] = even_fft[k] + t;
        result[k + n / 2] = even_fft[k] - t;
    }

    result
}
