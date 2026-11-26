//! Interactive central viewport: base map, calibrated grid, props, footprints,
//! GM pins, guides, selection gizmo, and pointer tools.

use egui::epaint::{Mesh, Vertex};
use egui::{
    Align2, Color32, CornerRadius, CursorIcon, FontId, Frame, Key, Painter, PointerButton, Pos2,
    Rect, Sense, Shape, Stroke, TextureId, Ui, Vec2,
};

use crate::app::{DragState, GridForgeApp, Selection, Tool};
use crate::assets::AssetDrag;
use crate::export::asset_key;
use crate::geometry::{dashed_line, Viewport};
use crate::gizmo::{self, HandleHit};
use crate::grid;
use crate::model::{ItemKind, LayerId};
use crate::theme;

impl GridForgeApp {
    pub(crate) fn canvas_contents(&mut self, ui: &mut Ui) {
        let (inner, dropped) = ui.dnd_drop_zone::<AssetDrag, _>(Frame::NONE, |ui| {
            let size = ui.available_size();
            ui.allocate_painter(size.max(Vec2::new(80.0, 80.0)), Sense::click_and_drag())
        });
        let (response, painter) = inner.inner;
        let rect = response.rect;
        self.last_canvas_rect = rect;
        if self.pending_fit {
            self.view
                .fit(rect, self.doc.board.width_in, self.doc.board.height_in);
            self.pending_fit = false;
        }

        let painter = painter.with_clip_rect(rect);
        painter.rect_filled(rect, 0.0, theme::CANVAS_BG);
        self.draw_canvas_background(&painter, rect);

        let board_rect = self.board_screen_rect(rect);
        painter.rect_filled(
            board_rect.expand(10.0),
            CornerRadius::same(5),
            Color32::from_rgba_unmultiplied(0, 0, 0, 130),
        );
        painter.rect_filled(
            board_rect,
            CornerRadius::same(2),
            Color32::from_rgb(0x14, 0x19, 0x24),
        );

        self.draw_base_map(&painter, rect);
        self.draw_items(&painter, rect);
        self.draw_pins(&painter, rect);
        self.dim_outside_board(&painter, rect, board_rect);
        self.draw_grid(&painter, board_rect);
        self.draw_guides(&painter, rect);
        self.draw_board_readout(&painter, rect, board_rect);
        self.draw_calibration(&painter, rect);
        self.draw_selection(&painter, rect);
        self.draw_tool_hint(&painter, rect);
        self.draw_drop_hint(&painter, rect, ui);

        self.handle_canvas_input(ui, rect, &response);

        if let Some(payload) = dropped {
            let pointer = ui
                .input(|input| input.pointer.hover_pos())
                .unwrap_or(rect.center());
            if rect.contains(pointer) {
                let world = self.view.screen_to_world(rect, pointer);
                self.place_asset_path(&payload.path, world);
            }
        }
    }

    fn board_screen_rect(&self, canvas: Rect) -> Rect {
        let min = self.view.world_to_screen(canvas, Vec2::ZERO);
        let max = self.view.world_to_screen(
            canvas,
            Vec2::new(
                self.doc.board.width_in as f32,
                self.doc.board.height_in as f32,
            ),
        );
        Rect::from_min_max(min, max)
    }

    fn draw_canvas_background(&self, painter: &Painter, rect: Rect) {
        let step = 32.0;
        let start_x = (rect.left() / step).floor() * step;
        let start_y = (rect.top() / step).floor() * step;
        let color = Color32::from_rgba_unmultiplied(0x38, 0xBD, 0xF8, 10);
        let mut x = start_x;
        while x < rect.right() {
            let mut y = start_y;
            while y < rect.bottom() {
                painter.circle_filled(Pos2::new(x, y), 1.0, color);
                y += step;
            }
            x += step;
        }
    }

    fn draw_base_map(&self, painter: &Painter, canvas: Rect) {
        let layer = self.doc.layer(LayerId::BaseMap);
        if !layer.visible {
            return;
        }
        let Some(base) = &self.doc.base_map else {
            return;
        };
        let Some(texture) = &self.base_preview else {
            return;
        };
        let (width_in, height_in) = base.physical_size_in(self.doc.grid.pixels_per_inch);
        let target = Rect::from_min_max(
            self.view.world_to_screen(canvas, Vec2::ZERO),
            self.view
                .world_to_screen(canvas, Vec2::new(width_in as f32, height_in as f32)),
        );
        let alpha = (base.opacity * layer.opacity * 255.0).round() as u8;
        painter.image(
            texture.id(),
            target,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::from_white_alpha(alpha),
        );
    }

    fn draw_items(&self, painter: &Painter, canvas: Rect) {
        for layer in &self.doc.layers {
            if !layer.visible || layer.id == LayerId::GmPins {
                continue;
            }
            for item in self.doc.items.iter().filter(|item| item.layer == layer.id) {
                if item.opacity <= 0.0 || layer.opacity <= 0.0 {
                    continue;
                }
                let opacity = item.opacity * layer.opacity;
                match &item.kind {
                    ItemKind::Asset { source } => {
                        let key = asset_key(source);
                        if let Some(texture) = self.item_textures.get(&key) {
                            let corners = item.corners().map(|(x, y)| {
                                self.view
                                    .world_to_screen(canvas, Vec2::new(x as f32, y as f32))
                            });
                            draw_textured_quad(
                                painter,
                                texture.id(),
                                corners,
                                item.flip_h,
                                item.flip_v,
                                Color32::from_white_alpha((opacity * 255.0) as u8),
                            );
                        } else {
                            let bounds = item_screen_bounds(&self.view, canvas, item);
                            painter.rect_filled(
                                bounds,
                                CornerRadius::same(3),
                                Color32::from_rgba_unmultiplied(0x38, 0xBD, 0xF8, 30),
                            );
                            painter.rect_stroke(
                                bounds,
                                CornerRadius::same(3),
                                Stroke::new(1.0, theme::CYAN),
                                egui::StrokeKind::Inside,
                            );
                            painter.text(
                                bounds.center(),
                                Align2::CENTER_CENTER,
                                &item.name,
                                FontId::proportional(10.0),
                                theme::MUTED,
                            );
                        }
                    }
                    ItemKind::Footprint { footprint } => {
                        draw_footprint(painter, &self.view, canvas, item, *footprint, opacity);
                    }
                }
            }
        }
    }

    fn draw_pins(&self, painter: &Painter, canvas: Rect) {
        let layer = self.doc.layer(LayerId::GmPins);
        if !layer.visible {
            return;
        }
        let scale = self.view.pixels_per_inch();
        for pin in self.doc.visible_pins() {
            let center = self
                .view
                .world_to_screen(canvas, Vec2::new(pin.x as f32, pin.y as f32));
            let radius = (0.19 * scale).clamp(8.0, 22.0);
            painter.circle_filled(
                center,
                radius + 2.0,
                Color32::from_rgba_unmultiplied(0, 0, 0, 180),
            );
            painter.circle_filled(
                center,
                radius,
                theme::with_alpha(theme::AMBER, (layer.opacity * 255.0) as u8),
            );
            painter.circle_stroke(center, radius, Stroke::new(1.2, theme::AMBER_BRIGHT));
            painter.text(
                center,
                Align2::CENTER_CENTER,
                pin.number.to_string(),
                FontId::monospace((radius * 1.05).max(9.0)),
                theme::AMBER_INK,
            );
            if self.selection == Selection::Pin(pin.id) {
                painter.circle_stroke(center, radius + 5.0, Stroke::new(1.5, theme::CYAN_BRIGHT));
                if !pin.title.trim().is_empty() {
                    draw_chip(
                        painter,
                        center + Vec2::new(radius + 9.0, -radius),
                        &pin.title,
                        theme::TEXT,
                        Color32::from_rgba_unmultiplied(0x0B, 0x0E, 0x14, 225),
                        Align2::LEFT_TOP,
                    );
                }
            }
        }
    }

    fn dim_outside_board(&self, painter: &Painter, canvas: Rect, board: Rect) {
        let shade = Color32::from_rgba_unmultiplied(0x0B, 0x0E, 0x14, 190);
        let bands = [
            Rect::from_min_max(
                canvas.left_top(),
                Pos2::new(
                    canvas.right(),
                    board.top().clamp(canvas.top(), canvas.bottom()),
                ),
            ),
            Rect::from_min_max(
                Pos2::new(
                    canvas.left(),
                    board.bottom().clamp(canvas.top(), canvas.bottom()),
                ),
                canvas.right_bottom(),
            ),
            Rect::from_min_max(
                Pos2::new(
                    canvas.left(),
                    board.top().clamp(canvas.top(), canvas.bottom()),
                ),
                Pos2::new(
                    board.left().clamp(canvas.left(), canvas.right()),
                    board.bottom().clamp(canvas.top(), canvas.bottom()),
                ),
            ),
            Rect::from_min_max(
                Pos2::new(
                    board.right().clamp(canvas.left(), canvas.right()),
                    board.top().clamp(canvas.top(), canvas.bottom()),
                ),
                Pos2::new(
                    canvas.right(),
                    board.bottom().clamp(canvas.top(), canvas.bottom()),
                ),
            ),
        ];
        for band in bands {
            if band.width() > 0.0 && band.height() > 0.0 {
                painter.rect_filled(band, 0.0, shade);
            }
        }
        painter.rect_stroke(
            board,
            CornerRadius::same(2),
            Stroke::new(1.2, theme::with_alpha(theme::CYAN, 190)),
            egui::StrokeKind::Inside,
        );
    }

    fn draw_grid(&self, painter: &Painter, board: Rect) {
        let settings = &self.doc.grid;
        if !settings.show || settings.opacity <= 0.0 {
            return;
        }
        let color = theme::color32(settings.color);
        let alpha = (color.a() as f32 * settings.opacity) as u8;
        let base = theme::with_alpha(color, alpha);
        let major = theme::with_alpha(color, (alpha as f32 * 0.85) as u8);
        let board_w = self.doc.board.width_in;
        let board_h = self.doc.board.height_in;
        let scale = self.view.pixels_per_inch();
        let mut x = 0.0;
        while x <= board_w + 0.001 {
            let screen_x = board.left() + x as f32 * scale;
            let is_major = (x.round() as i64) % 5 == 0;
            let thickness = if is_major {
                settings.thickness_px * 1.35
            } else {
                settings.thickness_px
            };
            painter.line_segment(
                [
                    Pos2::new(screen_x, board.top()),
                    Pos2::new(screen_x, board.bottom()),
                ],
                Stroke::new(thickness, if is_major { major } else { base }),
            );
            x += 1.0;
        }
        let mut y = 0.0;
        while y <= board_h + 0.001 {
            let screen_y = board.top() + y as f32 * scale;
            let is_major = (y.round() as i64) % 5 == 0;
            let thickness = if is_major {
                settings.thickness_px * 1.35
            } else {
                settings.thickness_px
            };
            painter.line_segment(
                [
                    Pos2::new(board.left(), screen_y),
                    Pos2::new(board.right(), screen_y),
                ],
                Stroke::new(thickness, if is_major { major } else { base }),
            );
            y += 1.0;
        }
    }

    fn draw_guides(&self, painter: &Painter, canvas: Rect) {
        if self.doc.grid.show_guides {
            let board = self.board_screen_rect(canvas);
            let stroke = Stroke::new(1.2, theme::with_alpha(theme::AMBER, 210));
            dashed_line(
                painter,
                board.left_top(),
                board.right_top(),
                8.0,
                5.0,
                stroke,
            );
            dashed_line(
                painter,
                board.right_top(),
                board.right_bottom(),
                8.0,
                5.0,
                stroke,
            );
            dashed_line(
                painter,
                board.right_bottom(),
                board.left_bottom(),
                8.0,
                5.0,
                stroke,
            );
            dashed_line(
                painter,
                board.left_bottom(),
                board.left_top(),
                8.0,
                5.0,
                stroke,
            );
        }
        if self.doc.grid.show_poster_guide {
            let rect = world_rect_screen(&self.view, canvas, 0.0, 0.0, 22.0, 28.0);
            let stroke = Stroke::new(1.0, theme::with_alpha(theme::AMBER_BRIGHT, 160));
            dashed_line(
                painter,
                rect.left_top(),
                rect.right_top(),
                10.0,
                7.0,
                stroke,
            );
            dashed_line(
                painter,
                rect.right_top(),
                rect.right_bottom(),
                10.0,
                7.0,
                stroke,
            );
            dashed_line(
                painter,
                rect.right_bottom(),
                rect.left_bottom(),
                10.0,
                7.0,
                stroke,
            );
            dashed_line(
                painter,
                rect.left_bottom(),
                rect.left_top(),
                10.0,
                7.0,
                stroke,
            );
            draw_chip(
                painter,
                rect.right_top() + Vec2::new(8.0, 0.0),
                "22 x 28 in poster",
                theme::AMBER_BRIGHT,
                Color32::from_rgba_unmultiplied(0x0B, 0x0E, 0x14, 210),
                Align2::LEFT_TOP,
            );
        }
        if self.doc.grid.show_sheet_guides {
            let (mut paper_w, mut paper_h) = self.doc.grid.paper.dimensions_in();
            if self.doc.board.width_in > self.doc.board.height_in {
                std::mem::swap(&mut paper_w, &mut paper_h);
            }
            let sheets = grid::sheet_layout(
                self.doc.board.width_in,
                self.doc.board.height_in,
                paper_w,
                paper_h,
                self.doc.grid.sheet_overlap_in,
            );
            let stroke = Stroke::new(0.9, theme::with_alpha(theme::CYAN, 150));
            for sheet in sheets {
                let screen = world_rect_screen(
                    &self.view,
                    canvas,
                    sheet.x,
                    sheet.y,
                    sheet.width,
                    sheet.height,
                );
                dashed_line(
                    painter,
                    screen.left_top(),
                    screen.right_top(),
                    6.0,
                    4.0,
                    stroke,
                );
                dashed_line(
                    painter,
                    screen.right_top(),
                    screen.right_bottom(),
                    6.0,
                    4.0,
                    stroke,
                );
                dashed_line(
                    painter,
                    screen.right_bottom(),
                    screen.left_bottom(),
                    6.0,
                    4.0,
                    stroke,
                );
                dashed_line(
                    painter,
                    screen.left_bottom(),
                    screen.left_top(),
                    6.0,
                    4.0,
                    stroke,
                );
                painter.text(
                    screen.center(),
                    Align2::CENTER_CENTER,
                    &sheet.label,
                    FontId::monospace(10.0),
                    theme::with_alpha(theme::CYAN_BRIGHT, 170),
                );
            }
        }
    }

    fn draw_board_readout(&self, painter: &Painter, canvas: Rect, board: Rect) {
        let (px_w, px_h) = self.doc.board.pixel_dimensions(self.doc.export.dpi);
        let text = format!(
            "{:.2} x {:.2} in  |  {} x {} px at {} DPI",
            self.doc.board.width_in,
            self.doc.board.height_in,
            px_w,
            px_h,
            self.doc.export.dpi.round()
        );
        let chip_rect = draw_chip(
            painter,
            canvas.left_top() + Vec2::new(14.0, 14.0),
            &text,
            theme::TEXT,
            Color32::from_rgba_unmultiplied(0x1B, 0x21, 0x30, 230),
            Align2::LEFT_TOP,
        );
        let ppi = format!(
            "{:.2} source px/in  |  {} pin{}",
            self.doc.grid.pixels_per_inch,
            self.doc.pins.len(),
            if self.doc.pins.len() == 1 { "" } else { "s" }
        );
        draw_chip(
            painter,
            chip_rect.left_bottom() + Vec2::new(0.0, 6.0),
            &ppi,
            theme::MUTED,
            Color32::from_rgba_unmultiplied(0x1B, 0x21, 0x30, 180),
            Align2::LEFT_TOP,
        );
        let _ = board;
    }

    fn draw_calibration(&self, painter: &Painter, canvas: Rect) {
        if self.tool != Tool::CalibrateGrid {
            return;
        }
        let ppi = self.doc.grid.pixels_per_inch.max(0.1);
        let point = |input: (f64, f64)| {
            self.view.world_to_screen(
                canvas,
                Vec2::new((input.0 / ppi) as f32, (input.1 / ppi) as f32),
            )
        };
        if let Some(first) = self.calibration.first {
            draw_crosshair(painter, point(first), theme::AMBER, "P1");
        }
        if let Some(second) = self.calibration.second {
            let p2 = point(second);
            draw_crosshair(painter, p2, theme::AMBER, "P2");
            if let Some(first) = self.calibration.first {
                let p1 = point(first);
                dashed_line(
                    painter,
                    p1,
                    p2,
                    7.0,
                    5.0,
                    Stroke::new(1.5, theme::AMBER_BRIGHT),
                );
                let distance = grid::calibration_distance_px(first.0, first.1, second.0, second.1);
                let text = match self.calibration.result {
                    Some(result) => format!(
                        "{:.1} px / {:.0} sq = {:.2} px/in",
                        distance, self.calibration.squares, result
                    ),
                    None => "Choose a valid square count".to_owned(),
                };
                draw_chip(
                    painter,
                    Pos2::new((p1.x + p2.x) / 2.0, (p1.y + p2.y) / 2.0) + Vec2::new(10.0, -10.0),
                    &text,
                    theme::AMBER_BRIGHT,
                    Color32::from_rgba_unmultiplied(0x0B, 0x0E, 0x14, 230),
                    Align2::LEFT_BOTTOM,
                );
            }
        } else if self.calibration.first.is_none() {
            draw_chip(
                painter,
                canvas.center_top() + Vec2::new(0.0, 22.0),
                "Calibrate: click the first grid intersection",
                theme::AMBER_BRIGHT,
                Color32::from_rgba_unmultiplied(0x0B, 0x0E, 0x14, 220),
                Align2::CENTER_TOP,
            );
        }
    }

    fn draw_selection(&self, painter: &Painter, canvas: Rect) {
        let Selection::Item(id) = self.selection else {
            return;
        };
        let Some(item) = self.doc.items.iter().find(|item| item.id == id) else {
            return;
        };
        let active = match &self.drag {
            DragState::ScaleItem { corner, .. } => Some(HandleHit::Corner(*corner)),
            DragState::RotateItem { .. } => Some(HandleHit::Rotate),
            _ => None,
        };
        let layout = gizmo::layout(canvas, &self.view, item);
        gizmo::draw(painter, &layout, active);
        if item.rotation.abs() > 0.01 {
            draw_chip(
                painter,
                layout.center + Vec2::new(12.0, 12.0),
                &format!("{:.1} deg", item.rotation),
                theme::CYAN_BRIGHT,
                Color32::from_rgba_unmultiplied(0x0B, 0x0E, 0x14, 210),
                Align2::LEFT_TOP,
            );
        }
    }

    fn draw_tool_hint(&self, painter: &Painter, canvas: Rect) {
        if self.tool == Tool::Select {
            return;
        }
        draw_chip(
            painter,
            canvas.left_bottom() + Vec2::new(14.0, -14.0),
            &self.tool.hint(),
            theme::CYAN_BRIGHT,
            Color32::from_rgba_unmultiplied(0x0B, 0x0E, 0x14, 225),
            Align2::LEFT_BOTTOM,
        );
    }

    fn draw_drop_hint(&self, painter: &Painter, canvas: Rect, ui: &Ui) {
        let hovering = ui.ctx().input(|input| !input.raw.hovered_files.is_empty());
        if !hovering {
            return;
        }
        let rect = Rect::from_center_size(canvas.center(), Vec2::new(360.0, 74.0));
        painter.rect_filled(
            rect,
            CornerRadius::same(10),
            Color32::from_rgba_unmultiplied(0x0B, 0x0E, 0x14, 235),
        );
        painter.rect_stroke(
            rect,
            CornerRadius::same(10),
            Stroke::new(1.5, theme::CYAN),
            egui::StrokeKind::Inside,
        );
        painter.text(
            rect.center_top() + Vec2::new(0.0, 20.0),
            Align2::CENTER_CENTER,
            "Drop to import",
            FontId::proportional(15.0),
            theme::CYAN_BRIGHT,
        );
        painter.text(
            rect.center_bottom() - Vec2::new(0.0, 18.0),
            Align2::CENTER_CENTER,
            "PNG / JPG / WebP / JXL stamps at the cursor - .gforge opens the project",
            FontId::proportional(10.5),
            theme::MUTED,
        );
    }

    fn handle_canvas_input(&mut self, ui: &Ui, canvas: Rect, response: &egui::Response) {
        let pointer = ui.input(|input| input.pointer.hover_pos());
        if response.hovered() {
            self.hover_world = pointer.map(|position| self.view.screen_to_world(canvas, position));
        } else if matches!(self.drag, DragState::None) {
            self.hover_world = None;
        }

        if response.hovered() {
            let (scroll, zoom_delta) =
                ui.input(|input| (input.smooth_scroll_delta.y, input.zoom_delta()));
            if scroll.abs() > 0.01 {
                let factor = (scroll * 0.0018).exp();
                let anchor = pointer.unwrap_or_else(|| canvas.center());
                self.view.zoom_at(canvas, anchor, factor);
            }
            if (zoom_delta - 1.0).abs() > 0.001 {
                let anchor = pointer.unwrap_or_else(|| canvas.center());
                self.view.zoom_at(canvas, anchor, zoom_delta);
            }
        }

        let space_down =
            ui.input(|input| input.key_down(Key::Space)) && !ui.ctx().egui_wants_keyboard_input();
        if response.dragged_by(PointerButton::Middle)
            || (space_down && response.dragged_by(PointerButton::Primary))
        {
            self.view.pan_by(response.drag_delta());
            self.drag = DragState::None;
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            return;
        }

        let primary_pressed = ui.input(|input| input.pointer.primary_pressed());
        if primary_pressed && response.hovered() && !space_down {
            if let Some(position) = pointer {
                self.on_canvas_press(canvas, position);
            }
        }

        if ui.input(|input| input.pointer.primary_down()) {
            if let Some(position) = pointer {
                self.update_drag(canvas, position, ui);
            }
        } else if !matches!(self.drag, DragState::None) {
            self.drag = DragState::None;
        }

        if response.hovered() {
            if self.tool == Tool::CalibrateGrid || self.tool == Tool::AddPin {
                ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
            } else if self.tool.is_stamp() {
                ui.ctx().set_cursor_icon(CursorIcon::Copy);
            } else if let Some(item) = self.selected_item() {
                let layout = gizmo::layout(canvas, &self.view, item);
                if let Some(position) = pointer {
                    if let Some(hit) = gizmo::hit(&layout, position) {
                        ui.ctx().set_cursor_icon(match hit {
                            HandleHit::Rotate => CursorIcon::Alias,
                            HandleHit::Corner(_) => CursorIcon::ResizeNwSe,
                        });
                    }
                }
            }
        }
    }

    fn on_canvas_press(&mut self, canvas: Rect, position: Pos2) {
        let world = self.view.screen_to_world(canvas, position);
        match self.tool.clone() {
            Tool::CalibrateGrid => {
                self.calibration_click(world);
                return;
            }
            Tool::AddPin => {
                self.add_pin_at(world);
                return;
            }
            Tool::StampAsset { path, .. } => {
                self.place_asset_path(&path, world);
                return;
            }
            Tool::StampFootprint(kind) => {
                self.place_footprint(kind, world);
                return;
            }
            Tool::Select => {}
        }

        if let Some(item) = self.selected_item() {
            if !self.doc.layer(item.layer).locked && !item.locked {
                let layout = gizmo::layout(canvas, &self.view, item);
                if let Some(hit) = gizmo::hit(&layout, position) {
                    let original = item.clone();
                    self.push_undo();
                    match hit {
                        HandleHit::Rotate => {
                            self.drag = DragState::RotateItem {
                                id: original.id,
                                start_pointer: position,
                                original,
                            };
                        }
                        HandleHit::Corner(corner) => {
                            let fixed = original.corners()[(corner + 2) % 4];
                            self.drag = DragState::ScaleItem {
                                id: original.id,
                                corner,
                                fixed_world: Vec2::new(fixed.0 as f32, fixed.1 as f32),
                                original,
                            };
                        }
                    }
                    return;
                }
            }
        }

        if let Some(pin) = self.hit_pin(canvas, position).cloned() {
            self.selection = Selection::Pin(pin.id);
            let original_x = pin.x;
            let original_y = pin.y;
            let id = pin.id;
            self.push_undo();
            self.drag = DragState::MovePin {
                id,
                start_pointer: position,
                original_x,
                original_y,
            };
            return;
        }

        if let Some(item) = self.hit_item(world).cloned() {
            self.selection = Selection::Item(item.id);
            let original = item.clone();
            self.push_undo();
            self.drag = DragState::MoveItem {
                id: original.id,
                start_pointer: position,
                original,
            };
            return;
        }
        self.selection = Selection::None;
    }

    fn update_drag(&mut self, canvas: Rect, position: Pos2, ui: &Ui) {
        let shift = ui.input(|input| input.modifiers.shift);
        match self.drag.clone() {
            DragState::None => {}
            DragState::MoveItem {
                id,
                start_pointer,
                original,
            } => {
                let scale = self.view.pixels_per_inch();
                let delta = (position - start_pointer) / scale;
                let x = crate::model::snap_value(original.x + delta.x as f64, self.doc.grid.snap);
                let y = crate::model::snap_value(original.y + delta.y as f64, self.doc.grid.snap);
                if let Some(item) = self.doc.items.iter_mut().find(|item| item.id == id) {
                    item.x = x;
                    item.y = y;
                }
                self.dirty = true;
            }
            DragState::ScaleItem {
                id,
                corner,
                fixed_world,
                original,
            } => {
                let pointer_world = self.view.screen_to_world(canvas, position);
                let updated = gizmo::scale_item(
                    &original,
                    corner,
                    fixed_world,
                    pointer_world,
                    !shift,
                    self.doc.grid.snap,
                );
                if let Some(item) = self.doc.items.iter_mut().find(|item| item.id == id) {
                    *item = updated;
                }
                self.dirty = true;
            }
            DragState::RotateItem {
                id,
                start_pointer,
                original,
            } => {
                let center_world = Vec2::new(
                    (original.x + original.width_in / 2.0) as f32,
                    (original.y + original.height_in / 2.0) as f32,
                );
                let center_screen = self.view.world_to_screen(canvas, center_world);
                let angle = gizmo::rotated_angle(
                    original.rotation,
                    center_screen,
                    start_pointer,
                    position,
                    self.doc.grid.rotation_snap,
                );
                if let Some(item) = self.doc.items.iter_mut().find(|item| item.id == id) {
                    item.rotation = angle;
                }
                self.dirty = true;
            }
            DragState::MovePin {
                id,
                start_pointer,
                original_x,
                original_y,
            } => {
                let scale = self.view.pixels_per_inch();
                let delta = (position - start_pointer) / scale;
                if let Some(pin) = self.doc.pins.iter_mut().find(|pin| pin.id == id) {
                    pin.x = original_x + delta.x as f64;
                    pin.y = original_y + delta.y as f64;
                }
                self.dirty = true;
            }
        }
    }

    fn hit_item(&self, world: Vec2) -> Option<&crate::model::Item> {
        for layer in self.doc.layers.iter().rev() {
            if !layer.visible || layer.locked || layer.id == LayerId::GmPins {
                continue;
            }
            if let Some(item) = self.doc.items.iter().rev().find(|item| {
                item.layer == layer.id
                    && !item.locked
                    && item.contains_point(world.x as f64, world.y as f64)
            }) {
                return Some(item);
            }
        }
        None
    }

    fn hit_pin(&self, canvas: Rect, position: Pos2) -> Option<&crate::model::Pin> {
        let layer = self.doc.layer(LayerId::GmPins);
        if !layer.visible || layer.locked {
            return None;
        }
        let scale = self.view.pixels_per_inch();
        let radius = (0.19 * scale).clamp(8.0, 22.0) + 3.0;
        self.doc.visible_pins().find(|pin| {
            let center = self
                .view
                .world_to_screen(canvas, Vec2::new(pin.x as f32, pin.y as f32));
            center.distance(position) <= radius
        })
    }
}

fn world_rect_screen(
    view: &Viewport,
    canvas: Rect,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) -> Rect {
    Rect::from_min_max(
        view.world_to_screen(canvas, Vec2::new(x as f32, y as f32)),
        view.world_to_screen(canvas, Vec2::new((x + width) as f32, (y + height) as f32)),
    )
}

fn item_screen_bounds(view: &Viewport, canvas: Rect, item: &crate::model::Item) -> Rect {
    let corners = item.corners();
    let points = corners.map(|(x, y)| view.world_to_screen(canvas, Vec2::new(x as f32, y as f32)));
    Rect::from_points(&points)
}

fn draw_textured_quad(
    painter: &Painter,
    texture: TextureId,
    corners: [Pos2; 4],
    flip_h: bool,
    flip_v: bool,
    color: Color32,
) {
    let uvs = [
        (
            if flip_h { 1.0 } else { 0.0 },
            if flip_v { 1.0 } else { 0.0 },
        ),
        (
            if flip_h { 0.0 } else { 1.0 },
            if flip_v { 1.0 } else { 0.0 },
        ),
        (
            if flip_h { 0.0 } else { 1.0 },
            if flip_v { 0.0 } else { 1.0 },
        ),
        (
            if flip_h { 1.0 } else { 0.0 },
            if flip_v { 0.0 } else { 1.0 },
        ),
    ];
    let mut mesh = Mesh::with_texture(texture);
    for (corner, uv) in corners.iter().zip(uvs.iter()) {
        mesh.vertices.push(Vertex {
            pos: *corner,
            uv: Pos2::new(uv.0, uv.1),
            color,
        });
    }
    mesh.indices = vec![0, 1, 2, 0, 2, 3];
    painter.add(Shape::mesh(mesh));
}

fn draw_footprint(
    painter: &Painter,
    view: &Viewport,
    canvas: Rect,
    item: &crate::model::Item,
    footprint: crate::model::FootprintKind,
    opacity: f32,
) {
    let center = view.world_to_screen(
        canvas,
        Vec2::new(
            (item.x + item.width_in / 2.0) as f32,
            (item.y + item.height_in / 2.0) as f32,
        ),
    );
    let scale = view.pixels_per_inch();
    let size_scale = (item.width_in / footprint.size_in().0)
        .min(item.height_in / footprint.size_in().1)
        .max(0.01) as f32;
    let radius = footprint.ring_diameter_in() as f32 * 0.92 * scale * size_scale / 2.0;
    let base = Color32::from_rgba_unmultiplied(
        theme::CYAN.r(),
        theme::CYAN.g(),
        theme::CYAN.b(),
        (18.0 * opacity) as u8,
    );
    painter.circle_filled(center, radius, base);
    painter.circle_stroke(
        center,
        radius,
        Stroke::new(
            (radius * 0.035).clamp(1.0, 3.0),
            theme::with_alpha(theme::CYAN, (220.0 * opacity) as u8),
        ),
    );
    painter.circle_stroke(
        center,
        radius * 0.62,
        Stroke::new(1.0, theme::with_alpha(theme::CYAN, (90.0 * opacity) as u8)),
    );
    let tick = radius * 0.2;
    painter.line_segment(
        [center - Vec2::new(tick, 0.0), center + Vec2::new(tick, 0.0)],
        Stroke::new(1.2, theme::with_alpha(theme::CYAN, (200.0 * opacity) as u8)),
    );
    painter.line_segment(
        [center - Vec2::new(0.0, tick), center + Vec2::new(0.0, tick)],
        Stroke::new(1.2, theme::with_alpha(theme::CYAN, (200.0 * opacity) as u8)),
    );
    if radius > 18.0 {
        painter.text(
            center + Vec2::new(0.0, radius * 0.62),
            Align2::CENTER_CENTER,
            footprint.short_label(),
            FontId::proportional((radius * 0.2).clamp(8.0, 22.0)),
            theme::with_alpha(theme::CYAN_BRIGHT, (220.0 * opacity) as u8),
        );
    }
}

fn draw_crosshair(painter: &Painter, position: Pos2, color: Color32, label: &str) {
    let radius = 9.0;
    painter.circle_stroke(position, radius, Stroke::new(1.6, color));
    painter.line_segment(
        [
            position - Vec2::new(radius + 5.0, 0.0),
            position + Vec2::new(radius + 5.0, 0.0),
        ],
        Stroke::new(1.4, color),
    );
    painter.line_segment(
        [
            position - Vec2::new(0.0, radius + 5.0),
            position + Vec2::new(0.0, radius + 5.0),
        ],
        Stroke::new(1.4, color),
    );
    painter.text(
        position + Vec2::new(12.0, -12.0),
        Align2::LEFT_BOTTOM,
        label,
        FontId::monospace(10.0),
        color,
    );
}

fn draw_chip(
    painter: &Painter,
    anchor: Pos2,
    text: &str,
    text_color: Color32,
    background: Color32,
    align: Align2,
) -> Rect {
    let galley = painter.layout_no_wrap(text.to_owned(), FontId::proportional(11.0), text_color);
    let padding = Vec2::new(8.0, 5.0);
    let size = galley.size() + padding * 2.0;
    let mut rect = align.anchor_size(anchor, size);
    if rect.right() > painter.clip_rect().right() - 4.0 {
        rect = rect.translate(Vec2::new(
            painter.clip_rect().right() - 4.0 - rect.right(),
            0.0,
        ));
    }
    if rect.left() < painter.clip_rect().left() + 4.0 {
        rect = rect.translate(Vec2::new(
            painter.clip_rect().left() + 4.0 - rect.left(),
            0.0,
        ));
    }
    painter.rect_filled(rect, CornerRadius::same(6), background);
    painter.rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(1.0, theme::with_alpha(theme::CYAN, 70)),
        egui::StrokeKind::Inside,
    );
    painter.galley(rect.min + padding, galley, text_color);
    rect
}
