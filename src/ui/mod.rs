//! Native desktop UI modules powered by `egui` and `egui_plot`.

pub mod about;
pub mod app;
pub mod input_panel;
pub mod plots;
pub mod results_panel;
pub mod theme;

pub use app::{ScreenshotRequest, SettleApp};
