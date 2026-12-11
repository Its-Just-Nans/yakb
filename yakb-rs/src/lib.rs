//! Yakb

#![warn(clippy::all, rust_2018_idioms)]
#![deny(
    missing_docs,
    clippy::all,
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    clippy::cargo,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::pedantic,
    clippy::correctness,
    clippy::suspicious,
    clippy::style,
    clippy::complexity,
    clippy::perf
)]
#![allow(
    clippy::multiple_crate_versions,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation
)]

mod app;
mod boat_wind_app;
mod coordinates_app;
mod eye_diagram_app;
mod fft_app;
mod hauturier_app;
mod macros;
mod motion_calculator_app;
mod swr_app;
mod unit_circle_app;
mod utils;
mod vector_app;

pub use app::YakbApp;
