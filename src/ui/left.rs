//! Left sidebar: asset browser, footprint stamps, and the layer stack.

use egui::{Context, RichText, Stroke, Ui};

use crate::app::{GridForgeApp, Selection, Tool};
use crate::assets::{AssetDrag, AssetEntry};
use crate::model::{FootprintKind, LayerId};
use crate::theme;

pub fn left_panel(app: &mut GridForgeApp, root: &mut Ui) {
    let ctx = root.ctx().clone();
    egui::Frame::new()
        .fill(theme::BG)
        .inner_margin(egui::Margin::symmetric(10, 10))
        .show(root, |ui| {
            ui.set_min_width(246.0);
            ui.set_min_height(ui.available_height());
            theme::panel_header(
                ui,
                "ASSET TRAY & LAYERS",
                "Loose PNG/JXL props, stamps, and z-order",
            );
            ui.add_space(6.0);
            egui::ScrollArea::vertical()
                .id_salt("left_outer_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    asset_browser(app, &ctx, ui);
                    ui.add_space(8.0);
                    footprint_stamps(app, ui);
                    ui.add_space(8.0);
                    layer_stack(app, ui);
                });
        });
    let rect = root.max_rect();
    root.painter().vline(
        rect.right() - 0.5,
        rect.y_range(),
        egui::Stroke::new(1.0, theme::BORDER_SOFT),
    );
}

fn asset_browser(app: &mut GridForgeApp, ctx: &Context, ui: &mut egui::Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::section_title(
            ui,
            "ASSET BROWSER",
            Some(&format!("{} files", app.assets.count())),
        );
        if theme::ghost_button(ui, "+ Add Image Asset Folder").clicked() {
            app.add_asset_folder();
        }
        if !app.assets.folders.is_empty() {
            let folders: Vec<String> = app
                .assets
                .folders
                .iter()
                .map(|path| path.display().to_string())
                .collect();
            for (index, folder) in folders.iter().enumerate() {
                ui.horizontal(|ui| {
                    let label = std::path::Path::new(folder)
                        .file_name()
                        .and_then(|name| name.to_str())
                        .unwrap_or(folder);
                    ui.add(
                        egui::Label::new(RichText::new(label).size(10.5).color(theme::MUTED))
                            .truncate(),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("x").size(10.0).color(theme::ERROR),
                                )
                                .frame(false),
                            )
                            .on_hover_text(format!("Remove {folder}"))
                            .clicked()
                        {
                            app.remove_asset_folder(index);
                        }
                    });
                });
            }
            if theme::ghost_button(ui, "Rescan folders").clicked() {
                app.rescan_assets();
            }
        }
        if let Some(error) = &app.assets.last_error {
            theme::label_wrapped(ui, error, 10.5, theme::WARNING);
        }
        ui.add(
            egui::TextEdit::singleline(&mut app.assets.query)
                .hint_text("Search assets...")
                .desired_width(f32::INFINITY),
        );
        let entries: Vec<AssetEntry> = app.assets.visible_entries().take(300).cloned().collect();
        if entries.is_empty() {
            theme::hint(
                ui,
                if app.assets.count() == 0 {
                    "Add a folder of loose PNG/JXL props, tokens, or furniture."
                } else {
                    "No assets match that search."
                },
            );
        } else {
            let rows = entries.len().div_ceil(2);
            egui::ScrollArea::vertical()
                .id_salt("asset_grid_scroll")
                .max_height(230.0)
                .auto_shrink([false, true])
                .show_rows(ui, 118.0, rows, |ui, row_range| {
                    for row in row_range {
                        ui.horizontal(|ui| {
                            for column in 0..2 {
                                let index = row * 2 + column;
                                let Some(entry) = entries.get(index) else {
                                    break;
                                };
                                let texture = app.assets.thumbnail(ctx, entry);
                                let path = entry.path.clone();
                                let name = entry.name.clone();
                                let drag_name = name.clone();
                                let drag_path = path.clone();
                                let dragged = ui.dnd_drag_source(
                                    ui.make_persistent_id((
                                        "asset_card",
                                        path.to_string_lossy().to_string(),
                                    )),
                                    AssetDrag {
                                        path: drag_path,
                                        name: drag_name,
                                    },
                                    |ui| {
                                        asset_card(ui, texture.as_ref(), &name);
                                    },
                                );
                                if dragged.response.clicked() {
                                    app.tool = Tool::StampAsset { path, name };
                                }
                            }
                        });
                    }
                });
            theme::hint(ui, "Click to arm a stamp, or drag a card onto the canvas.");
        }
    });
}

fn asset_card(ui: &mut egui::Ui, texture: Option<&egui::TextureHandle>, name: &str) {
    egui::Frame::new()
        .fill(theme::CARD_ALT)
        .stroke(Stroke::new(1.0, theme::BORDER_SOFT))
        .corner_radius(egui::CornerRadius::same(7))
        .inner_margin(5)
        .show(ui, |ui| {
            ui.set_width(102.0);
            ui.vertical(|ui| {
                let size = egui::vec2(100.0, 72.0);
                if let Some(texture) = texture {
                    ui.add(
                        egui::Image::new(egui::load::SizedTexture::new(texture.id(), size))
                            .fit_to_exact_size(size)
                            .corner_radius(egui::CornerRadius::same(4)),
                    );
                } else {
                    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                    ui.painter()
                        .rect_filled(rect, egui::CornerRadius::same(4), theme::CARD);
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "loading",
                        egui::FontId::proportional(9.5),
                        theme::DIM,
                    );
                }
                ui.add(
                    egui::Label::new(RichText::new(name).size(9.8).color(theme::TEXT)).truncate(),
                );
            });
        });
}

fn footprint_stamps(app: &mut GridForgeApp, ui: &mut egui::Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::section_title(ui, "MINIATURE FOOTPRINTS", None);
        theme::hint(ui, "One-click translucent rings for scale checking.");
        for kind in FootprintKind::ALL {
            let selected = app.tool == Tool::StampFootprint(kind);
            if theme::toggle_chip(ui, selected, kind.label())
                .on_hover_text("Click, then place on the canvas")
                .clicked()
            {
                app.tool = if selected {
                    Tool::Select
                } else {
                    Tool::StampFootprint(kind)
                };
            }
        }
    });
}

fn layer_stack(app: &mut GridForgeApp, ui: &mut egui::Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::section_title(ui, "LAYER STACK", Some("Top to bottom"));
        let layers = app.doc.layers.clone();
        let len = layers.len();
        for display_index in (0..len).rev() {
            let layer = layers[display_index].clone();
            layer_row(app, ui, &layer, display_index, len);
        }
        theme::divider(ui);
        ui.horizontal(|ui| {
            let has_item = matches!(app.selection, Selection::Item(_));
            if ui
                .add_enabled(
                    has_item,
                    egui::Button::new(RichText::new("Bring Forward").size(10.5)),
                )
                .clicked()
            {
                app.bring_forward();
            }
            if ui
                .add_enabled(
                    has_item,
                    egui::Button::new(RichText::new("Send Backward").size(10.5)),
                )
                .clicked()
            {
                app.send_backward();
            }
            if ui
                .add_enabled(
                    !matches!(app.selection, Selection::None),
                    egui::Button::new(RichText::new("Delete").size(10.5).color(theme::ERROR)),
                )
                .on_hover_text("Delete selects the selected item or GM pin (Del)")
                .clicked()
            {
                app.delete_selection();
            }
        });
        theme::hint(
            ui,
            "Del deletes. Layer order controls canvas and export z-order.",
        );
    });
}

fn layer_row(
    app: &mut GridForgeApp,
    ui: &mut egui::Ui,
    layer: &crate::model::Layer,
    index: usize,
    len: usize,
) {
    egui::Frame::new()
        .fill(theme::CARD_ALT)
        .stroke(Stroke::new(1.0, theme::BORDER_SOFT))
        .corner_radius(egui::CornerRadius::same(7))
        .inner_margin(7)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let eye = if layer.visible { "V" } else { "-" };
                if ui
                    .add(
                        egui::Button::new(RichText::new(eye).size(12.0).color(if layer.visible {
                            theme::CYAN
                        } else {
                            theme::DIM
                        }))
                        .frame(false),
                    )
                    .on_hover_text(if layer.visible {
                        "Hide layer"
                    } else {
                        "Show layer"
                    })
                    .clicked()
                {
                    app.push_undo();
                    app.doc.layer_mut(layer.id).visible = !layer.visible;
                }
                let lock_color = if layer.locked {
                    theme::AMBER
                } else {
                    theme::DIM
                };
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new(if layer.locked { "L" } else { "U" })
                                .size(10.5)
                                .monospace()
                                .color(lock_color),
                        )
                        .frame(false),
                    )
                    .on_hover_text(if layer.locked {
                        "Unlock layer"
                    } else {
                        "Lock layer"
                    })
                    .clicked()
                {
                    app.push_undo();
                    app.doc.layer_mut(layer.id).locked = !layer.locked;
                }
                ui.label(
                    RichText::new(layer.id.name())
                        .size(10.8)
                        .color(if layer.visible {
                            theme::TEXT
                        } else {
                            theme::MUTED
                        }),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(RichText::new("Dn").size(8.5).color(theme::MUTED))
                                .frame(false),
                        )
                        .on_hover_text("Move layer down")
                        .clicked()
                        && index > 0
                    {
                        app.push_undo();
                        app.doc.layers.swap(index, index - 1);
                    }
                    ui.add_space(4.0);
                    if ui
                        .add(
                            egui::Button::new(RichText::new("Up").size(8.5).color(theme::MUTED))
                                .frame(false),
                        )
                        .on_hover_text("Move layer up")
                        .clicked()
                        && index + 1 < len
                    {
                        app.push_undo();
                        app.doc.layers.swap(index, index + 1);
                    }
                });
            });
            ui.horizontal(|ui| {
                theme::hint(ui, "Opacity");
                let mut opacity = layer.opacity;
                let response = ui.add(
                    egui::Slider::new(&mut opacity, 0.0..=1.0)
                        .show_value(false)
                        .trailing_fill(true),
                );
                if response.drag_started() || response.gained_focus() {
                    app.push_undo();
                }
                if response.changed() {
                    app.doc.layer_mut(layer.id).opacity = opacity;
                    app.dirty = true;
                }
                ui.label(
                    RichText::new(format!("{:.0}%", opacity * 100.0))
                        .monospace()
                        .size(9.5)
                        .color(theme::MUTED),
                );
            });
            if layer.id == LayerId::BaseMap && app.doc.base_map.is_none() {
                theme::hint(ui, "No base map imported yet.");
            }
        });
}
