//! Top project, base-map, canvas, and export toolbar.

use egui::{RichText, Stroke, Ui};

use crate::app::GridForgeApp;
use crate::export::ExportKind;
use crate::model::LayerId;
use crate::theme;

pub fn top_bar(app: &mut GridForgeApp, root: &mut Ui) {
    let ctx = root.ctx().clone();
    egui::Panel::top("gridforge_toolbar")
        .frame(
            egui::Frame::new()
                .fill(theme::BG)
                .inner_margin(egui::Margin::symmetric(12, 7))
                .stroke(Stroke::new(1.0, theme::BORDER_SOFT)),
        )
        .show(root, |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(6.0, 5.0);
            ui.horizontal_wrapped(|ui| {
                theme::pill(ui, "PROJECT", theme::MUTED);
                if theme::ghost_button(ui, "New Map").clicked() {
                    app.request_new();
                }
                if theme::ghost_button(ui, "Open .gforge").clicked() {
                    app.request_open();
                }
                if theme::ghost_button(ui, "Save .gforge").clicked() {
                    app.save_project(false);
                }
                ui.separator();

                theme::pill(ui, "BASE MAP", theme::MUTED);
                if theme::ghost_button(ui, "Import Base Map").clicked() {
                    app.import_base_map_dialog(&ctx);
                }
                let locked = app.doc.layer(LayerId::BaseMap).locked;
                let lock_label = if locked {
                    "Base Locked"
                } else {
                    "Lock Base Layer"
                };
                if theme::toggle_chip(ui, locked, lock_label).clicked() {
                    app.push_undo();
                    let layer = app.doc.layer_mut(LayerId::BaseMap);
                    layer.locked = !locked;
                }
                ui.separator();

                theme::pill(ui, "VIEW", theme::MUTED);
                let undo = ui.add_enabled(
                    !app.undo_stack.is_empty(),
                    egui::Button::new(RichText::new("Undo").size(12.0))
                        .fill(theme::CARD_ALT)
                        .stroke(Stroke::new(1.0, theme::BORDER))
                        .corner_radius(egui::CornerRadius::same(7)),
                );
                if undo.clicked() {
                    app.undo(&ctx);
                }
                let redo = ui.add_enabled(
                    !app.redo_stack.is_empty(),
                    egui::Button::new(RichText::new("Redo").size(12.0))
                        .fill(theme::CARD_ALT)
                        .stroke(Stroke::new(1.0, theme::BORDER))
                        .corner_radius(egui::CornerRadius::same(7)),
                );
                if redo.clicked() {
                    app.redo(&ctx);
                }
                if theme::ghost_button(ui, "-")
                    .on_hover_text("Zoom out")
                    .clicked()
                {
                    app.view.zoom_to(app.view.zoom / 1.25);
                }
                ui.label(
                    RichText::new(format!("{:.0}%", app.view.zoom * 100.0))
                        .monospace()
                        .size(11.5)
                        .color(theme::CYAN_BRIGHT),
                );
                if theme::ghost_button(ui, "+")
                    .on_hover_text("Zoom in")
                    .clicked()
                {
                    app.view.zoom_to(app.view.zoom * 1.25);
                }
                if theme::ghost_button(ui, "Fit to View").clicked() {
                    app.pending_fit = true;
                }
                if theme::ghost_button(ui, "100% Scale").clicked() {
                    app.view
                        .reset_100(app.doc.board.width_in, app.doc.board.height_in);
                }
            });
            ui.horizontal_wrapped(|ui| {
                theme::pill(ui, "EXPORT", theme::MUTED);
                if theme::primary_button(ui, "Export Player PNG (300 DPI)")
                    .on_hover_text(format!(
                        "Render the player-clean map at the selected {} DPI",
                        app.doc.export.dpi.round()
                    ))
                    .clicked()
                {
                    app.start_export(ExportKind::Player, &ctx);
                }
                if theme::amber_button(ui, "Export GM Annotated PNG (300 DPI)")
                    .on_hover_text("Render numbered GM pins, optional legend, and scale ruler")
                    .clicked()
                {
                    app.start_export(ExportKind::Gm, &ctx);
                }
                ui.separator();
                ui.label(
                    RichText::new(&app.doc.title)
                        .size(11.0)
                        .strong()
                        .color(theme::TEXT),
                );
                if app.dirty {
                    theme::pill(ui, "UNSAVED", theme::AMBER);
                }
                ui.label(
                    RichText::new(app.tool.hint())
                        .size(10.5)
                        .color(theme::MUTED),
                );
            });
        });
}
