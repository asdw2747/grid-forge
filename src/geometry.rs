//! Viewport transforms and screen/world geometry helpers.

use egui::{Pos2, Rect, Vec2};

use crate::{SCREEN_PIXELS_PER_INCH, ZOOM_MAX, ZOOM_MIN};

/// World units are inches. `zoom == 1.0` maps one inch to 96 screen points.
#[derive(Clone, Copy, Debug)]
pub struct Viewport {
    pub center: Vec2,
    pub zoom: f32,
}

impl Default for Viewport {
    fn default() -> Self {
        Self {
            center: Vec2::new(11.0, 14.0),
            zoom: 1.0,
        }
    }
}

impl Viewport {
    pub fn pixels_per_inch(&self) -> f32 {
        SCREEN_PIXELS_PER_INCH * self.zoom.max(ZOOM_MIN)
    }

    pub fn screen_to_world(&self, canvas: Rect, screen: Pos2) -> Vec2 {
        let scale = self.pixels_per_inch();
        self.center + (screen - canvas.center()) / scale
    }

    pub fn world_to_screen(&self, canvas: Rect, world: Vec2) -> Pos2 {
        let scale = self.pixels_per_inch();
        canvas.center() + (world - self.center) * scale
    }

    pub fn zoom_to(&mut self, new_zoom: f32) {
        self.zoom = new_zoom.clamp(ZOOM_MIN, ZOOM_MAX);
    }

    pub fn zoom_at(&mut self, canvas: Rect, screen: Pos2, factor: f32) {
        let before = self.screen_to_world(canvas, screen);
        self.zoom = (self.zoom * factor).clamp(ZOOM_MIN, ZOOM_MAX);
        let scale = self.pixels_per_inch();
        self.center = before - (screen - canvas.center()) / scale;
    }

    pub fn pan_by(&mut self, delta_screen: Vec2) {
        self.center -= delta_screen / self.pixels_per_inch();
    }

    pub fn fit(&mut self, canvas: Rect, board_w: f64, board_h: f64) {
        let padding = 64.0;
        let available_w = (canvas.width() - padding).max(40.0);
        let available_h = (canvas.height() - padding).max(40.0);
        let board_w = board_w.max(0.1) as f32;
        let board_h = board_h.max(0.1) as f32;
        let zoom = (available_w / (board_w * SCREEN_PIXELS_PER_INCH))
            .min(available_h / (board_h * SCREEN_PIXELS_PER_INCH));
        self.zoom = zoom.clamp(ZOOM_MIN, ZOOM_MAX);
        self.center = Vec2::new(board_w / 2.0, board_h / 2.0);
    }

    pub fn reset_100(&mut self, board_w: f64, board_h: f64) {
        self.zoom = 1.0;
        self.center = Vec2::new(board_w as f32 / 2.0, board_h as f32 / 2.0);
    }
}

pub fn screen_rect(canvas: Rect, view: &Viewport, x: f64, y: f64, w: f64, h: f64) -> Rect {
    let min = view.world_to_screen(canvas, Vec2::new(x as f32, y as f32));
    let max = view.world_to_screen(canvas, Vec2::new((x + w) as f32, (y + h) as f32));
    Rect::from_min_max(min, max)
}

pub fn distance(a: Pos2, b: Pos2) -> f32 {
    (b - a).length()
}

pub fn dashed_line(
    painter: &egui::Painter,
    a: Pos2,
    b: Pos2,
    dash: f32,
    gap: f32,
    stroke: egui::Stroke,
) {
    let delta = b - a;
    let len = delta.length();
    if len <= f32::EPSILON {
        return;
    }
    let dir = delta / len;
    let mut t = 0.0;
    while t < len {
        let end = (t + dash).min(len);
        painter.line_segment([a + dir * t, a + dir * end], stroke);
        t = end + gap;
    }
}

pub fn rotated_point(center: Vec2, rotation_deg: f32, local: Vec2) -> Vec2 {
    let (sin, cos) = rotation_deg.to_radians().sin_cos();
    Vec2::new(
        center.x + local.x * cos - local.y * sin,
        center.y + local.x * sin + local.y * cos,
    )
}
