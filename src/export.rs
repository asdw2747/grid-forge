//! High-resolution physical PNG export. Renders the map off-screen at the
//! selected DPI, then writes a `pHYs` chunk so TableScale detects exact 1:1
//! physical inches on import.

use std::collections::HashMap;
use std::fs::File;
use std::io::BufWriter;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::Arc;
use std::thread;

use egui::Color32;
use image::{DynamicImage, RgbImage, RgbaImage};
use png::{BitDepth, ColorType, PixelDimensions, Unit};

use crate::model::{AssetSource, Document, ItemKind, LayerId, LegendPlacement};
use crate::raster::{
    apply_tone_in_place, blend_rgba_pixel, composite_transformed, draw_line, fill_circle,
    fill_rect, grid_line_horizontal, grid_line_vertical, matte, resize_lanczos, stroke_circle,
};
use crate::text::{self, FontFace};
use crate::PIXELS_PER_METRE_AT_300_DPI;

pub const MAX_EXPORT_PIXELS: u64 = 220_000_000;
pub const MAX_EXPORT_DIMENSION: u32 = 32_000;
const MATTE: [u8; 3] = [0x0B, 0x0E, 0x14];
const MATTE_PANEL: [u8; 4] = [0x0A, 0x0F, 0x17, 235];
const WHITE: [u8; 4] = [0xF5, 0xF8, 0xFC, 255];
const MUTED: [u8; 4] = [0x9A, 0xAA, 0xC0, 255];
const AMBER: [u8; 4] = [0xF5, 0x9E, 0x0B, 255];
const AMBER_BRIGHT: [u8; 4] = [0xFF, 0xD0, 0x8A, 255];
const CYAN: [u8; 4] = [0x38, 0xBD, 0xF8, 255];
const DARK_INK: [u8; 4] = [0x0B, 0x0E, 0x14, 255];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportKind {
    Player,
    Gm,
}

impl ExportKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Player => "Player",
            Self::Gm => "GM Annotated",
        }
    }
}

pub struct ExportScene {
    pub document: Document,
    pub base_image: Option<Arc<DynamicImage>>,
    pub item_images: HashMap<String, Arc<DynamicImage>>,
    pub project_dir: PathBuf,
}

#[derive(Clone, Debug)]
pub struct ExportSummary {
    pub kind: ExportKind,
    pub output: PathBuf,
    pub legend_output: Option<PathBuf>,
    pub width: u32,
    pub height: u32,
    pub dpi: f64,
    pub pins: usize,
}

impl ExportSummary {
    pub fn headline(&self) -> String {
        let mut text = format!(
            "{} PNG saved - {} x {} px at {} DPI",
            self.kind.label(),
            self.width,
            self.height,
            self.dpi.round()
        );
        if let Some(legend) = &self.legend_output {
            text.push_str(&format!(" + legend {}", legend.display()));
        }
        text
    }
}

pub struct ExportJob {
    receiver: Receiver<Result<ExportSummary, String>>,
    progress: Arc<AtomicU32>,
    pub description: String,
}

impl ExportJob {
    pub fn progress(&self) -> f32 {
        self.progress.load(Ordering::Relaxed) as f32 / 1000.0
    }

    pub fn poll(&self) -> Option<Result<ExportSummary, String>> {
        match self.receiver.try_recv() {
            Ok(result) => Some(result),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                Some(Err("The export worker stopped unexpectedly.".to_owned()))
            }
        }
    }
}

pub fn start_export(path: PathBuf, scene: ExportScene, kind: ExportKind) -> ExportJob {
    let progress = Arc::new(AtomicU32::new(0));
    let worker_progress = Arc::clone(&progress);
    let dpi = scene.document.export.dpi.round();
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let result = export_png(&path, &scene, kind, &worker_progress);
        let _ = sender.send(result);
    });
    ExportJob {
        receiver,
        progress,
        description: format!("Rendering {} PNG at {} DPI...", kind.label(), dpi),
    }
}

pub fn export_png(
    path: &Path,
    scene: &ExportScene,
    kind: ExportKind,
    progress: &AtomicU32,
) -> Result<ExportSummary, String> {
    let document = &scene.document;
    let dpi = document.export.dpi.clamp(72.0, 600.0);
    let (width, height) = document.board.pixel_dimensions(dpi);
    if width > MAX_EXPORT_DIMENSION || height > MAX_EXPORT_DIMENSION {
        return Err(format!(
            "Export is too large: {width} x {height} px (limit {MAX_EXPORT_DIMENSION} px per side)."
        ));
    }
    if u64::from(width) * u64::from(height) > MAX_EXPORT_PIXELS {
        return Err(format!(
            "Export is too large: {width} x {height} px. Reduce the board or export DPI."
        ));
    }

    progress.store(20, Ordering::Relaxed);
    let mut canvas = matte(width, height, MATTE);

    // Base map.
    if document.layer(LayerId::BaseMap).visible {
        if let (Some(base), Some(image)) = (&document.base_map, &scene.base_image) {
            let target_w = (image.width() as f64 / document.grid.pixels_per_inch * dpi)
                .round()
                .max(1.0) as u32;
            let target_h = (image.height() as f64 / document.grid.pixels_per_inch * dpi)
                .round()
                .max(1.0) as u32;
            let mut toned = resize_lanczos(&image.to_rgba8(), target_w, target_h);
            apply_tone_in_place(&mut toned, base.brightness, base.contrast);
            let opacity = base.opacity * document.layer(LayerId::BaseMap).opacity;
            blit_rgba_top_left(&mut canvas, &toned, opacity);
        }
    }
    progress.store(150, Ordering::Relaxed);

    // Props, tokens, and procedural footprints in layer order.
    let mut item_index = 0usize;
    let item_count = document.items.len().max(1);
    for layer in &document.layers {
        if !layer.visible || layer.id == LayerId::GmPins {
            continue;
        }
        for item in document.items.iter().filter(|item| item.layer == layer.id) {
            item_index += 1;
            progress.store(
                150 + (item_index as u32 * 450 / item_count as u32).min(450),
                Ordering::Relaxed,
            );
            if item.opacity <= 0.0 {
                continue;
            }
            let width_px = item.width_in * dpi;
            let height_px = item.height_in * dpi;
            let center_x = (item.x + item.width_in / 2.0) * dpi;
            let center_y = (item.y + item.height_in / 2.0) * dpi;
            let opacity = item.opacity * layer.opacity;
            match &item.kind {
                ItemKind::Asset { source } => {
                    if let Some(image) = scene.item_images.get(&asset_key(source)) {
                        composite_transformed(
                            &mut canvas,
                            &image.to_rgba8(),
                            center_x,
                            center_y,
                            width_px,
                            height_px,
                            item.rotation,
                            item.flip_h,
                            item.flip_v,
                            opacity,
                        );
                    }
                }
                ItemKind::Footprint { footprint } => {
                    render_footprint(
                        &mut canvas,
                        center_x,
                        center_y,
                        width_px,
                        height_px,
                        *footprint,
                        opacity,
                    );
                }
            }
        }
    }
    progress.store(620, Ordering::Relaxed);

    // Calibrated physical grid.
    if document.grid.include_in_export && document.grid.opacity > 0.0 {
        render_grid(&mut canvas, document, dpi);
    }

    let mut pin_count = 0usize;
    let pins_visible = document.layer(LayerId::GmPins).visible;
    if kind == ExportKind::Gm {
        if pins_visible {
            pin_count = document.visible_pins().count();
            render_pins(&mut canvas, document, dpi);
            if document.export.legend == LegendPlacement::InsideBoard {
                render_legend_inside(&mut canvas, document, dpi);
            }
        }
        if document.export.scale_ruler {
            render_scale_ruler(&mut canvas, document, dpi);
        }
    }
    progress.store(820, Ordering::Relaxed);

    write_png_file(path, &canvas, dpi, kind)?;
    progress.store(930, Ordering::Relaxed);

    let mut legend_output = None;
    if kind == ExportKind::Gm
        && pins_visible
        && document.export.legend == LegendPlacement::SeparateSheet
        && pin_count > 0
    {
        let legend_path = legend_path_for(path);
        let legend = render_legend_sheet(document, dpi);
        write_png_file(&legend_path, &legend, dpi, kind)?;
        legend_output = Some(legend_path);
    }

    progress.store(1000, Ordering::Relaxed);
    Ok(ExportSummary {
        kind,
        output: path.to_path_buf(),
        legend_output,
        width,
        height,
        dpi,
        pins: pin_count,
    })
}

pub fn asset_key(source: &AssetSource) -> String {
    match source {
        AssetSource::Path { path } => format!("path:{path}"),
        AssetSource::Embedded { name, data, .. } => {
            let mut key = format!("embedded:{name}:");
            key.push_str(&data[..data.len().min(24)]);
            key
        }
    }
}

fn blit_rgba_top_left(destination: &mut RgbImage, source: &RgbaImage, opacity: f32) {
    let opacity = opacity.clamp(0.0, 1.0);
    let width = source.width().min(destination.width());
    let height = source.height().min(destination.height());
    for y in 0..height {
        for x in 0..width {
            let pixel = source.get_pixel(x, y).0;
            if pixel[3] == 0 {
                continue;
            }
            blend_rgba_pixel(
                destination,
                x as i64,
                y as i64,
                pixel,
                opacity * pixel[3] as f32 / 255.0,
            );
        }
    }
}

fn render_grid(image: &mut RgbImage, document: &Document, dpi: f64) {
    let grid = &document.grid;
    let opacity = grid.opacity;
    if opacity <= 0.0 {
        return;
    }
    let color = [grid.color[0], grid.color[1], grid.color[2], grid.color[3]];
    let thickness = (grid.thickness_px as f64 * dpi / 96.0).max(1.0);
    let board_w_px = document.board.width_in * dpi;
    let board_h_px = document.board.height_in * dpi;
    let mut x = 0.0;
    while x <= document.board.width_in + 0.001 {
        grid_line_vertical(image, x * dpi, 0.0, board_h_px, thickness, color, opacity);
        x += 1.0;
    }
    let mut y = 0.0;
    while y <= document.board.height_in + 0.001 {
        grid_line_horizontal(image, y * dpi, 0.0, board_w_px, thickness, color, opacity);
        y += 1.0;
    }
}

fn render_footprint(
    image: &mut RgbImage,
    center_x: f64,
    center_y: f64,
    width: f64,
    height: f64,
    footprint: crate::model::FootprintKind,
    opacity: f32,
) {
    let radius =
        footprint.ring_diameter_in() * (width.min(height) / footprint.size_in().0) / 2.0 * 0.92;
    let radius = radius.min(width.min(height) / 2.0 * 0.94);
    let line = (radius * 0.045).clamp(2.0, 10.0);
    fill_circle(
        image,
        center_x,
        center_y,
        radius,
        [CYAN[0], CYAN[1], CYAN[2], 26],
        opacity,
    );
    stroke_circle(
        image,
        center_x,
        center_y,
        radius,
        line,
        CYAN,
        opacity * 0.85,
    );
    stroke_circle(
        image,
        center_x,
        center_y,
        radius * 0.62,
        line * 0.55,
        CYAN,
        opacity * 0.35,
    );
    draw_line(
        image,
        center_x - radius * 0.22,
        center_y,
        center_x + radius * 0.22,
        center_y,
        line * 0.8,
        CYAN,
        opacity * 0.8,
    );
    draw_line(
        image,
        center_x,
        center_y - radius * 0.22,
        center_x,
        center_y + radius * 0.22,
        line * 0.8,
        CYAN,
        opacity * 0.8,
    );
    let label = footprint.short_label();
    let label_size = (radius * 0.24).clamp(16.0, 64.0) as f32;
    text::draw_centered_line(
        image,
        center_x as f32,
        (center_y + radius * 0.62) as f32,
        label,
        label_size,
        Color32::from_rgba_unmultiplied(0x7D, 0xD3, 0xFC, 220),
        FontFace::Sans,
    );
}

fn render_pins(image: &mut RgbImage, document: &Document, dpi: f64) {
    let layer_opacity = document.layer(LayerId::GmPins).opacity;
    for pin in document.visible_pins() {
        let x = pin.x * dpi;
        let y = pin.y * dpi;
        let radius = 0.19 * dpi;
        fill_circle(
            image,
            x,
            y,
            radius + radius * 0.09,
            [DARK_INK[0], DARK_INK[1], DARK_INK[2], 230],
            layer_opacity,
        );
        fill_circle(image, x, y, radius, AMBER, layer_opacity);
        stroke_circle(
            image,
            x,
            y,
            radius,
            (radius * 0.08).max(2.0),
            AMBER_BRIGHT,
            layer_opacity,
        );
        let number = pin.number.to_string();
        let size = (radius * 1.05) as f32;
        text::draw_centered_line(
            image,
            x as f32,
            (y + size as f64 * 0.36) as f32,
            &number,
            size,
            Color32::from_rgba_unmultiplied(
                DARK_INK[0],
                DARK_INK[1],
                DARK_INK[2],
                (255.0 * layer_opacity) as u8,
            ),
            FontFace::Mono,
        );
        if document.export.print_pin_titles && !pin.title.trim().is_empty() {
            let size = (0.085 * dpi) as f32;
            let label =
                text::truncate_to_width(&pin.title, size, (2.2 * dpi) as f32, FontFace::Sans);
            let width = text::text_width(&label, size, FontFace::Sans);
            let box_x = x + radius + 0.08 * dpi;
            let box_y = y - size as f64 * 0.9;
            fill_rect(
                image,
                box_x,
                box_y,
                width as f64 + 0.16 * dpi,
                size as f64 * 1.7,
                MATTE_PANEL,
                layer_opacity,
            );
            text::draw_line(
                image,
                (box_x + 0.08 * dpi) as f32,
                (box_y + size as f64 * 1.15) as f32,
                &label,
                size,
                Color32::from_rgba_unmultiplied(WHITE[0], WHITE[1], WHITE[2], 255),
                FontFace::Sans,
            );
        }
    }
}

fn render_scale_ruler(image: &mut RgbImage, document: &Document, dpi: f64) {
    let length_in = 5.0_f64.min(document.board.width_in - 0.8).max(1.0);
    let bar_y = 0.72 * dpi;
    let bar_x = 0.58 * dpi;
    let panel_w = length_in * dpi + 0.6 * dpi;
    let panel_h = 0.78 * dpi;
    fill_rect(
        image,
        bar_x - 0.28 * dpi,
        bar_y - 0.55 * dpi,
        panel_w,
        panel_h,
        MATTE_PANEL,
        0.92,
    );
    draw_line(
        image,
        bar_x,
        bar_y,
        bar_x + length_in * dpi,
        bar_y,
        (dpi * 0.018).max(2.0),
        AMBER,
        0.95,
    );
    for inch in 0..=length_in.ceil() as i64 {
        let x = bar_x + inch as f64 * dpi;
        if x > bar_x + length_in * dpi + 0.1 {
            break;
        }
        let height = if inch % 5 == 0 {
            0.22 * dpi
        } else {
            0.13 * dpi
        };
        draw_line(
            image,
            x,
            bar_y,
            x,
            bar_y - height,
            (dpi * 0.012).max(1.5),
            AMBER,
            0.95,
        );
        if inch % 5 == 0 {
            text::draw_line(
                image,
                (x + 0.05 * dpi) as f32,
                (bar_y - height - 0.06 * dpi) as f32,
                &format!("{inch}\""),
                (0.085 * dpi) as f32,
                Color32::from_rgba_unmultiplied(
                    AMBER_BRIGHT[0],
                    AMBER_BRIGHT[1],
                    AMBER_BRIGHT[2],
                    255,
                ),
                FontFace::Mono,
            );
        }
    }
    text::draw_line(
        image,
        (bar_x + 0.04 * dpi) as f32,
        (bar_y + 0.24 * dpi) as f32,
        "PHYSICAL SCALE",
        (0.072 * dpi) as f32,
        Color32::from_rgba_unmultiplied(MUTED[0], MUTED[1], MUTED[2], 255),
        FontFace::Sans,
    );
}

fn render_legend_inside(image: &mut RgbImage, document: &Document, dpi: f64) {
    let pins: Vec<_> = document.visible_pins().collect();
    if pins.is_empty() {
        return;
    }
    let columns = if pins.len() > 5 { 2 } else { 1 };
    let rows = pins.len().div_ceil(columns);
    let row_h = 0.52 * dpi;
    let header_h = 0.58 * dpi;
    let panel_h = (header_h + rows as f64 * row_h + 0.25 * dpi)
        .min(document.board.height_in * dpi * 0.42)
        .max(1.2 * dpi);
    let y0 = document.board.height_in * dpi - panel_h;
    fill_rect(
        image,
        0.0,
        y0,
        document.board.width_in * dpi,
        panel_h,
        MATTE_PANEL,
        0.96,
    );
    fill_rect(
        image,
        0.0,
        y0,
        document.board.width_in * dpi,
        (dpi * 0.025).max(2.0),
        AMBER,
        1.0,
    );
    let title_size = (0.085 * dpi) as f32;
    text::draw_line(
        image,
        (0.35 * dpi) as f32,
        (y0 + 0.35 * dpi) as f32,
        "GM ENCOUNTER KEY",
        title_size,
        Color32::from_rgba_unmultiplied(AMBER_BRIGHT[0], AMBER_BRIGHT[1], AMBER_BRIGHT[2], 255),
        FontFace::Sans,
    );
    let column_w = document.board.width_in * dpi / columns as f64;
    let row_size = (0.078 * dpi) as f32;
    let note_size = (0.058 * dpi) as f32;
    for (index, pin) in pins.iter().enumerate() {
        let column = index / rows;
        let row = index % rows;
        let x = 0.35 * dpi + column as f64 * column_w;
        let baseline = y0 + header_h + row as f64 * row_h + 0.19 * dpi;
        let badge_x = x + 0.09 * dpi;
        fill_circle(
            image,
            badge_x,
            baseline - 0.06 * dpi,
            0.105 * dpi,
            AMBER,
            1.0,
        );
        text::draw_centered_line(
            image,
            badge_x as f32,
            (baseline + 0.018 * dpi) as f32,
            &pin.number.to_string(),
            (0.058 * dpi) as f32,
            Color32::from_rgba_unmultiplied(DARK_INK[0], DARK_INK[1], DARK_INK[2], 255),
            FontFace::Mono,
        );
        let text_x = badge_x + 0.19 * dpi;
        let max_width = (column_w - 0.75 * dpi) as f32;
        let title = if pin.title.trim().is_empty() {
            format!("Callout {}", pin.number)
        } else {
            pin.title.clone()
        };
        let title = text::truncate_to_width(&title, row_size, max_width, FontFace::Sans);
        text::draw_line(
            image,
            text_x as f32,
            baseline as f32,
            &title,
            row_size,
            Color32::from_rgba_unmultiplied(WHITE[0], WHITE[1], WHITE[2], 255),
            FontFace::Sans,
        );
        let mut detail = pin.enemy_line();
        if !pin.notes.trim().is_empty() {
            if !detail.is_empty() {
                detail.push_str("  |  ");
            }
            detail.push_str(pin.notes.trim());
        }
        if !detail.is_empty() {
            let detail = text::truncate_to_width(&detail, note_size, max_width, FontFace::Sans);
            text::draw_line(
                image,
                text_x as f32,
                (baseline + 0.095 * dpi) as f32,
                &detail,
                note_size,
                Color32::from_rgba_unmultiplied(MUTED[0], MUTED[1], MUTED[2], 255),
                FontFace::Sans,
            );
        }
    }
}

fn render_legend_sheet(document: &Document, dpi: f64) -> RgbImage {
    let width = (8.5 * dpi).round() as u32;
    let height = (11.0 * dpi).round() as u32;
    let mut image = RgbImage::from_pixel(width, height, image::Rgb([0xF3, 0xF0, 0xE8]));
    let margin = 0.6 * dpi;
    let title_size = (0.22 * dpi) as f32;
    text::draw_line(
        &mut image,
        margin as f32,
        (margin + title_size as f64 * 0.9) as f32,
        "GridForge GM Encounter Key",
        title_size,
        Color32::from_rgb(0x1E, 0x27, 0x36),
        FontFace::Sans,
    );
    let subtitle_size = (0.09 * dpi) as f32;
    text::draw_line(
        &mut image,
        margin as f32,
        (margin + 0.38 * dpi) as f32,
        &document.title,
        subtitle_size,
        Color32::from_rgb(0x5A, 0x66, 0x78),
        FontFace::Sans,
    );
    draw_line(
        &mut image,
        margin,
        margin + 0.5 * dpi,
        width as f64 - margin,
        margin + 0.5 * dpi,
        (dpi * 0.012).max(1.5),
        AMBER,
        1.0,
    );
    let row_size = (0.10 * dpi) as f32;
    let note_size = (0.078 * dpi) as f32;
    let max_width = (width as f64 - margin * 2.0 - 0.55 * dpi) as f32;
    let mut y = margin + 0.85 * dpi;
    for pin in document.visible_pins() {
        if y > height as f64 - margin - 0.5 * dpi {
            break;
        }
        fill_circle(&mut image, margin + 0.16 * dpi, y, 0.14 * dpi, AMBER, 1.0);
        text::draw_centered_line(
            &mut image,
            (margin + 0.16 * dpi) as f32,
            (y + 0.05 * dpi) as f32,
            &pin.number.to_string(),
            (0.085 * dpi) as f32,
            Color32::from_rgb(0x2A, 0x18, 0x00),
            FontFace::Mono,
        );
        let title = if pin.title.trim().is_empty() {
            format!("Callout {}", pin.number)
        } else {
            pin.title.clone()
        };
        text::draw_line(
            &mut image,
            (margin + 0.42 * dpi) as f32,
            y as f32,
            &title,
            row_size,
            Color32::from_rgb(0x1E, 0x27, 0x36),
            FontFace::Sans,
        );
        let mut detail = pin.enemy_line();
        if !pin.notes.trim().is_empty() {
            if !detail.is_empty() {
                detail.push_str("  |  ");
            }
            detail.push_str(pin.notes.trim());
        }
        if !detail.is_empty() {
            let used = text::draw_text(
                &mut image,
                (margin + 0.42 * dpi) as f32,
                (y + 0.06 * dpi) as f32,
                &detail,
                note_size,
                Color32::from_rgb(0x5A, 0x66, 0x78),
                Some(max_width),
                FontFace::Sans,
            );
            y += used as f64 + 0.2 * dpi;
        } else {
            y += 0.46 * dpi;
        }
    }
    let footer_size = (0.075 * dpi) as f32;
    let footer = format!(
        "{} - {} - {} DPI - print at 100% / no scaling",
        crate::APP_NAME,
        document.board.pixel_dimensions(dpi).0,
        dpi.round()
    );
    text::draw_line(
        &mut image,
        margin as f32,
        (height as f64 - margin * 0.6) as f32,
        &footer,
        footer_size,
        Color32::from_rgb(0x7A, 0x84, 0x92),
        FontFace::Sans,
    );
    image
}

pub fn legend_path_for(path: &Path) -> PathBuf {
    let stem = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("gridforge");
    path.with_file_name(format!("{stem}-legend.png"))
}

pub fn pixels_per_metre(dpi: f64) -> u32 {
    if (dpi - 300.0).abs() < 1e-6 {
        PIXELS_PER_METRE_AT_300_DPI
    } else {
        (dpi / 0.0254).round() as u32
    }
}

pub fn write_png_file(
    path: &Path,
    image: &RgbImage,
    dpi: f64,
    kind: ExportKind,
) -> Result<(), String> {
    let file = File::create(path)
        .map_err(|error| format!("Could not create {}: {error}", path.display()))?;
    let writer = BufWriter::new(file);
    let mut encoder = png::Encoder::new(writer, image.width(), image.height());
    encoder.set_color(ColorType::Rgb);
    encoder.set_depth(BitDepth::Eight);
    let pixels_per_metre = pixels_per_metre(dpi);
    encoder.set_pixel_dims(Some(PixelDimensions {
        xppu: pixels_per_metre,
        yppu: pixels_per_metre,
        unit: Unit::Meter,
    }));
    let _ = encoder.add_text_chunk("Software".to_owned(), "GridForge".to_owned());
    let _ = encoder.add_text_chunk(
        "Comment".to_owned(),
        format!("{} export, {:.0} DPI, 1 inch grid", kind.label(), dpi),
    );
    let mut png_writer = encoder
        .write_header()
        .map_err(|error| format!("Could not write PNG header: {error}"))?;
    png_writer
        .write_image_data(image.as_raw())
        .map_err(|error| format!("Could not write PNG data: {error}"))?;
    png_writer
        .finish()
        .map_err(|error| format!("Could not finish PNG: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Pin;
    use crate::PIXELS_PER_METRE_AT_300_DPI;

    fn test_scene() -> ExportScene {
        let mut document = Document::new();
        document.title = "Export Test".to_owned();
        document.board.width_in = 2.0;
        document.board.height_in = 2.0;
        document.grid.pixels_per_inch = 300.0;
        document.grid.show = false;
        document.grid.include_in_export = false;
        document.export.legend = LegendPlacement::None;
        document.export.scale_ruler = false;
        document.base_map = Some(crate::model::BaseMap {
            source: AssetSource::Path {
                path: "base.png".to_owned(),
            },
            width_px: 600,
            height_px: 600,
            brightness: 0,
            contrast: 0,
            opacity: 1.0,
        });
        document.pins.push(Pin {
            id: 1,
            number: 1,
            x: 1.0,
            y: 1.0,
            title: "Shield Gate".to_owned(),
            notes: "The gate opens.".to_owned(),
            enemies: vec!["2 goblins".to_owned()],
            visible: true,
        });
        document.next_pin = 2;
        let base =
            DynamicImage::ImageRgb8(RgbImage::from_pixel(600, 600, image::Rgb([20, 90, 200])));
        ExportScene {
            document,
            base_image: Some(Arc::new(base)),
            item_images: HashMap::new(),
            project_dir: PathBuf::from("."),
        }
    }

    #[test]
    fn physical_metadata_constants_are_exact() {
        assert_eq!(pixels_per_metre(300.0), PIXELS_PER_METRE_AT_300_DPI);
        assert_eq!(pixels_per_metre(300.0), 11_811);
        assert_eq!(pixels_per_metre(150.0), 5_906);
    }

    #[test]
    fn export_has_exact_dimensions_and_300_dpi_metadata() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("player.png");
        let scene = test_scene();
        let progress = AtomicU32::new(0);
        let summary = export_png(&path, &scene, ExportKind::Player, &progress).unwrap();
        assert_eq!((summary.width, summary.height), (600, 600));
        assert_eq!(summary.pins, 0);
        let decoder = png::Decoder::new(std::io::BufReader::new(File::open(&path).unwrap()));
        let reader = decoder.read_info().unwrap();
        let dims = reader.info().pixel_dims.unwrap();
        assert_eq!(dims.xppu, PIXELS_PER_METRE_AT_300_DPI);
        assert_eq!(dims.yppu, PIXELS_PER_METRE_AT_300_DPI);
        assert_eq!(dims.unit, Unit::Meter);
        let image = image::open(&path).unwrap().to_rgb8();
        assert_eq!(image.get_pixel(300, 300).0, [20, 90, 200]);
    }

    #[test]
    fn gm_export_includes_pins() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("gm.png");
        let scene = test_scene();
        let progress = AtomicU32::new(0);
        let summary = export_png(&path, &scene, ExportKind::Gm, &progress).unwrap();
        assert_eq!(summary.pins, 1);
        let image = image::open(&path).unwrap().to_rgb8();
        let pin_pixel = image.get_pixel(300, 300).0;
        assert_ne!(pin_pixel, [20, 90, 200]);
        let mut found_amber = false;
        for y in 240..360 {
            for x in 240..360 {
                let pixel = image.get_pixel(x, y).0;
                if pixel[0] > 180 && pixel[1] > 90 && pixel[2] < 100 {
                    found_amber = true;
                }
            }
        }
        assert!(found_amber, "GM pin badge should contain amber pixels");
    }
}
