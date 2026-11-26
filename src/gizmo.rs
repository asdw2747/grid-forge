//! Selection gizmo geometry and transform math.

use egui::{Color32, Painter, Pos2, Stroke, Vec2};

use crate::geometry::{dashed_line, Viewport};
use crate::model::{snap_value, Item, SnapMode};
use crate::theme;

pub const HANDLE_RADIUS: f32 = 6.5;
pub const HANDLE_HIT_RADIUS: f32 = 11.0;
pub const ROTATE_OFFSET: f32 = 30.0;

#[derive(Clone, Debug)]
pub struct GizmoLayout {
    pub corners: [Pos2; 4],
    pub center: Pos2,
    pub rotation_handle: Pos2,
    pub top_mid: Pos2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleHit {
    Corner(usize),
    Rotate,
}

pub fn layout(canvas: egui::Rect, view: &Viewport, item: &Item) -> GizmoLayout {
    let corners = item
        .corners()
        .map(|(x, y)| view.world_to_screen(canvas, Vec2::new(x as f32, y as f32)));
    let center = view.world_to_screen(
        canvas,
        Vec2::new(
            (item.x + item.width_in / 2.0) as f32,
            (item.y + item.height_in / 2.0) as f32,
        ),
    );
    let top_mid = corners[0] + (corners[1] - corners[0]) / 2.0;
    let outward = (top_mid - center).normalized();
    let rotation_handle = top_mid + outward * ROTATE_OFFSET;
    GizmoLayout {
        corners,
        center,
        rotation_handle,
        top_mid,
    }
}

pub fn hit(layout: &GizmoLayout, pointer: Pos2) -> Option<HandleHit> {
    if pointer.distance(layout.rotation_handle) <= HANDLE_HIT_RADIUS {
        return Some(HandleHit::Rotate);
    }
    for (index, corner) in layout.corners.iter().enumerate() {
        if pointer.distance(*corner) <= HANDLE_HIT_RADIUS {
            return Some(HandleHit::Corner(index));
        }
    }
    None
}

pub fn draw(painter: &Painter, layout: &GizmoLayout, active_handle: Option<HandleHit>) {
    let outline = Stroke::new(1.4, theme::CYAN_BRIGHT);
    for index in 0..4 {
        dashed_line(
            painter,
            layout.corners[index],
            layout.corners[(index + 1) % 4],
            5.0,
            4.0,
            outline,
        );
    }
    painter.line_segment(
        [layout.top_mid, layout.rotation_handle],
        Stroke::new(1.2, theme::with_alpha(theme::CYAN, 180)),
    );
    let rotation_active = active_handle == Some(HandleHit::Rotate);
    painter.circle_filled(
        layout.rotation_handle,
        HANDLE_RADIUS + if rotation_active { 1.5 } else { 0.0 },
        if rotation_active {
            theme::AMBER
        } else {
            theme::CYAN
        },
    );
    painter.circle_stroke(
        layout.rotation_handle,
        HANDLE_RADIUS + if rotation_active { 1.5 } else { 0.0 },
        Stroke::new(1.4, theme::CYAN_INK),
    );
    painter.circle_filled(layout.rotation_handle, 2.0, theme::CYAN_INK);
    for (index, corner) in layout.corners.iter().enumerate() {
        let active = active_handle == Some(HandleHit::Corner(index));
        let color = if active {
            theme::AMBER
        } else {
            theme::CYAN_BRIGHT
        };
        let radius = HANDLE_RADIUS + if active { 1.5 } else { 0.0 };
        painter.circle_filled(*corner, radius, color);
        painter.circle_stroke(*corner, radius, Stroke::new(1.2, theme::CYAN_INK));
    }
    painter.circle_filled(
        layout.center,
        2.5,
        Color32::from_rgba_unmultiplied(255, 255, 255, 180),
    );
}

pub fn scale_item(
    original: &Item,
    corner: usize,
    fixed_world: Vec2,
    pointer_world: Vec2,
    keep_aspect: bool,
    snap: SnapMode,
) -> Item {
    const SIGNS: [(f64, f64); 4] = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let (sx, sy) = SIGNS[corner.min(3)];
    let radians = original.rotation as f64 * std::f64::consts::PI / 180.0;
    let (sin, cos) = radians.sin_cos();
    let u = (cos, sin);
    let v = (-sin, cos);
    let dx = pointer_world.x as f64 - fixed_world.x as f64;
    let dy = pointer_world.y as f64 - fixed_world.y as f64;
    let raw_w = (dx * u.0 + dy * u.1) * sx;
    let raw_h = (dx * v.0 + dy * v.1) * sy;
    let ratio = (original.width_in / original.height_in.max(0.01)).max(0.01);

    let (width, height) = if keep_aspect {
        let scale_x = raw_w / original.width_in.max(0.01);
        let scale_y = raw_h / original.height_in.max(0.01);
        let scale = if (scale_x - 1.0).abs() >= (scale_y - 1.0).abs() {
            scale_x
        } else {
            scale_y
        }
        .max(0.02);
        let width = (original.width_in * scale).max(0.1);
        let width = snap_value(width, snap).max(0.1);
        (width, (width / ratio).max(0.1))
    } else {
        (
            snap_value(raw_w.max(0.1), snap).max(0.1),
            snap_value(raw_h.max(0.1), snap).max(0.1),
        )
    };

    let center_x = fixed_world.x as f64 + u.0 * (sx * width / 2.0) + v.0 * (sy * height / 2.0);
    let center_y = fixed_world.y as f64 + u.1 * (sx * width / 2.0) + v.1 * (sy * height / 2.0);
    let mut item = original.clone();
    item.width_in = width;
    item.height_in = height;
    item.x = center_x - width / 2.0;
    item.y = center_y - height / 2.0;
    item.ensure_sane();
    item
}

pub fn rotated_angle(
    original_rotation: f32,
    center_screen: Pos2,
    start_pointer: Pos2,
    current_pointer: Pos2,
    snap: bool,
) -> f32 {
    let start = (start_pointer.y - center_screen.y).atan2(start_pointer.x - center_screen.x);
    let current = (current_pointer.y - center_screen.y).atan2(current_pointer.x - center_screen.x);
    let mut angle = original_rotation + (current - start).to_degrees();
    angle = angle.rem_euclid(360.0);
    if snap {
        angle = (angle / 15.0).round() * 15.0;
        if (angle - 360.0).abs() < 0.01 {
            angle = 0.0;
        }
    }
    angle
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{FootprintKind, ItemKind, LayerId};

    fn item() -> Item {
        Item {
            id: 1,
            name: "Crate".to_owned(),
            layer: LayerId::Props,
            kind: ItemKind::Footprint {
                footprint: FootprintKind::Large2x2,
            },
            x: 1.0,
            y: 1.0,
            width_in: 2.0,
            height_in: 2.0,
            rotation: 0.0,
            opacity: 1.0,
            locked: false,
            flip_h: false,
            flip_v: false,
        }
    }

    #[test]
    fn bottom_right_scale_keeps_top_left_fixed() {
        let original = item();
        let scaled = scale_item(
            &original,
            2,
            Vec2::new(1.0, 1.0),
            Vec2::new(4.0, 5.0),
            false,
            SnapMode::Free,
        );
        assert!((scaled.x - 1.0).abs() < 1e-6);
        assert!((scaled.y - 1.0).abs() < 1e-6);
        assert!((scaled.width_in - 3.0).abs() < 1e-6);
        assert!((scaled.height_in - 4.0).abs() < 1e-6);
    }

    #[test]
    fn aspect_scale_preserves_ratio() {
        let original = item();
        let scaled = scale_item(
            &original,
            2,
            Vec2::new(1.0, 1.0),
            Vec2::new(5.0, 3.0),
            true,
            SnapMode::Free,
        );
        assert!((scaled.width_in - scaled.height_in).abs() < 1e-6);
    }
}
