//! GridForge core library: project model, calibration math, asset handling,
//! canvas geometry, and the physical-print export pipeline.

pub mod app;
pub mod assets;
pub mod canvas;
pub mod decode;
pub mod export;
pub mod geometry;
pub mod gizmo;
pub mod grid;
pub mod icon;
pub mod model;
pub mod project;
pub mod raster;
pub mod text;
pub mod theme;
pub mod ui;

pub const APP_NAME: &str = "GridForge";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const DEFAULT_EXPORT_DPI: f64 = 300.0;
pub const DRAFT_EXPORT_DPI: f64 = 150.0;
pub const POINTS_PER_INCH: f64 = 72.0;
pub const PIXELS_PER_METRE_AT_300_DPI: u32 = 11_811;
pub const SCREEN_PIXELS_PER_INCH: f32 = 96.0;
pub const ZOOM_MIN: f32 = 0.25;
pub const ZOOM_MAX: f32 = 4.0;
pub const PROJECT_SCHEMA_VERSION: u32 = 1;
