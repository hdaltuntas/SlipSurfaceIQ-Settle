//! SlipSurfaceIQ Settle — Standalone Rust / egui geotechnical settlement application.

pub const APP_NAME: &str = "SlipSurfaceIQ Settle";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

pub mod cli;
pub mod core;
pub mod i18n;
pub mod report;
pub mod ui;
