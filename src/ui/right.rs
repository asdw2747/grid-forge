//! Right inspector: physical print setup, grid, base map, selection, GM pins,
//! and project settings.

use egui::{RichText, Ui};

use crate::app::{snapshot_on_edit, GridForgeApp, Selection, Tool};
use crate::export::ExportKind;
use crate::model::{BoardPreset, LayerId, LegendPlacement, PaperSize, SnapMode};
use crate::theme;

pub fn right_panel(app: &mut GridForgeApp, root: &mut Ui) {
    egui::Frame::new()
        .fill(theme::BG)
        .inner_margin(egui::Margin::symmetric(10, 10))
        .show(root, |ui| {
            ui.set_min_width(276.0);
            ui.set_min_height(ui.available_height());
            theme::panel_header(
                ui,
                "GRID, PRINT & GM NOTES",
                "1:1 physical calibration and annotations",
            );
            ui.add_space(6.0);
            ui.spacing_mut().slider_width = 96.0;
            egui::ScrollArea::vertical()
                .id_salt("right_outer_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    board_section(app, ui);
                    ui.add_space(8.0);
                    grid_section(app, ui);
                    ui.add_space(8.0);
                    base_map_section(app, ui);
                    ui.add_space(8.0);
                    selection_section(app, ui);
                    ui.add_space(8.0);
                    gm_pins_section(app, ui);
                    ui.add_space(8.0);
                    project_section(app, ui);
                });
        });
    let rect = root.max_rect();
    root.painter().vline(
        rect.left() + 0.5,
        rect.y_range(),
        egui::Stroke::new(1.0, theme::BORDER_SOFT),
    );
}

fn board_section(app: &mut GridForgeApp, ui: &mut egui::Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::section_title(ui, "PHYSICAL BOARD & PRINT", Some("1 in grid"));
        for preset in [
            BoardPreset::BossRoom12,
            BoardPreset::Sheets19,
            BoardPreset::Poster22x28,
        ] {
            let selected = app.doc.board.preset == preset;
            if theme::toggle_chip(ui, selected, preset.label()).clicked() && !selected {
                app.push_undo();
                app.doc.board.apply_preset(preset);
                app.dirty = true;
            }
        }
        ui.add_space(3.0);
        let mut changed = false;
        let mut snapshot = false;
        let mut width = app.doc.board.width_in;
        let mut height = app.doc.board.height_in;
        ui.horizontal(|ui| {
            theme::hint(ui, "Custom");
            let rw = ui.add(
                egui::DragValue::new(&mut width)
                    .range(1.0..=120.0)
                    .speed(0.5)
                    .suffix(" sq w"),
            );
            snapshot |= rw.drag_started() || rw.gained_focus();
            changed |= rw.changed();
            let rh = ui.add(
                egui::DragValue::new(&mut height)
                    .range(1.0..=120.0)
                    .speed(0.5)
                    .suffix(" sq h"),
            );
            snapshot |= rh.drag_started() || rh.gained_focus();
            changed |= rh.changed();
        });
        if changed {
            if !snapshot {
                app.push_undo();
            }
            app.doc.board.width_in = width.clamp(1.0, 120.0);
            app.doc.board.height_in = height.clamp(1.0, 120.0);
            app.doc.board.preset = BoardPreset::Custom;
            app.dirty = true;
        }

        let (px_w, px_h) = app.doc.board.pixel_dimensions(app.doc.export.dpi);
        theme::label_wrapped(
            ui,
            &format!(
                "{} x {} at {} DPI  ->  {} x {} px",
                crate::model::format_inches(app.doc.board.width_in),
                crate::model::format_inches(app.doc.board.height_in),
                app.doc.export.dpi.round(),
                px_w,
                px_h
            ),
            10.2,
            theme::MUTED,
        );

        if theme::ghost_button(ui, "Match Board to Map").clicked() {
            if let Some(base) = &app.doc.base_map {
                let (w, h) = base.physical_size_in(app.doc.grid.pixels_per_inch);
                app.push_undo();
                app.doc.board.width_in = w;
                app.doc.board.height_in = h;
                app.doc.board.preset = BoardPreset::Custom;
                app.dirty = true;
                app.set_notice(
                    format!("Board matched to map: {:.2} x {:.2} in", w, h),
                    theme::SUCCESS,
                );
            } else {
                app.set_notice("Import a base map first", theme::WARNING);
            }
        }
        if theme::ghost_button(ui, "Fit Map to Board").clicked() {
            if let Some(base) = &app.doc.base_map {
                let ppi = (base.width_px as f64 / app.doc.board.width_in)
                    .max(base.height_px as f64 / app.doc.board.height_in);
                if ppi.is_finite() && ppi > 0.0 {
                    app.push_undo();
                    app.doc.grid.pixels_per_inch = (ppi * 100.0).round() / 100.0;
                    app.dirty = true;
                    app.base_preview_key.clear();
                }
            } else {
                app.set_notice("Import a base map first", theme::WARNING);
            }
        }

        ui.add_space(3.0);
        let mut ppi = app.doc.grid.pixels_per_inch;
        let response = ui.add(
            egui::DragValue::new(&mut ppi)
                .range(5.0..=4000.0)
                .speed(0.1)
                .suffix(" source px/in"),
        );
        snapshot_on_edit(app, &response);
        if response.changed() {
            app.doc.grid.pixels_per_inch = ppi;
            app.dirty = true;
            app.base_preview_key.clear();
        }
        let calibrating = app.tool == Tool::CalibrateGrid;
        if theme::toggle_chip(ui, calibrating, "2-Point Grid Calibrate").clicked() {
            app.tool = if calibrating {
                Tool::Select
            } else {
                app.calibration.reset();
                Tool::CalibrateGrid
            };
        }
        if calibrating {
            calibration_controls(app, ui);
        }

        ui.horizontal(|ui| {
            theme::hint(ui, "Export DPI");
            let mut dpi = app.doc.export.dpi;
            egui::ComboBox::from_id_salt("export_dpi")
                .selected_text(format!("{} DPI", dpi.round()))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut dpi, 300.0, "300 DPI (print)");
                    ui.selectable_value(&mut dpi, 150.0, "150 DPI (draft)");
                });
            if (dpi - app.doc.export.dpi).abs() > 0.01 {
                app.push_undo();
                app.doc.export.dpi = dpi;
                app.dirty = true;
            }
        });
        theme::hint(
            ui,
            &format!(
                "Embedded pHYs: {} px/m at {} DPI",
                crate::export::pixels_per_metre(app.doc.export.dpi),
                app.doc.export.dpi.round()
            ),
        );
        ui.horizontal(|ui| {
            if theme::primary_button(ui, "Player PNG").clicked() {
                app.start_export(ExportKind::Player, ui.ctx());
            }
            if theme::amber_button(ui, "GM PNG").clicked() {
                app.start_export(ExportKind::Gm, ui.ctx());
            }
        });
    });
}

fn calibration_controls(app: &mut GridForgeApp, ui: &mut egui::Ui) {
    theme::inset().show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::hint(
            ui,
            "Click two grid intersections on the map. Use the same horizontal or vertical grid line.",
        );
        let mut squares = app.calibration.squares;
        let response = ui.add(
            egui::DragValue::new(&mut squares)
                .range(1.0..=1000.0)
                .speed(1.0)
                .suffix(" squares apart"),
        );
        if response.changed() {
            app.calibration.squares = squares;
            app.calibration.recompute();
        }
        if let Some(first) = app.calibration.first {
            let second = app.calibration.second.unwrap_or(first);
            let distance =
                crate::grid::calibration_distance_px(first.0, first.1, second.0, second.1);
            theme::label_wrapped(
                ui,
                &format!("Measured {distance:.1} px between clicks"),
                10.0,
                theme::MUTED,
            );
        }
        match app.calibration.result {
            Some(ppi) => {
                theme::label_wrapped(
                    ui,
                    &format!("Calibrated source density: {ppi:.2} px/in"),
                    11.0,
                    theme::CYAN_BRIGHT,
                );
                if theme::primary_button(ui, "Apply Calibration").clicked() {
                    app.apply_calibration();
                }
            }
            None => theme::hint(ui, "Waiting for two valid calibration points."),
        }
    });
}

fn grid_section(app: &mut GridForgeApp, ui: &mut egui::Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::section_title(ui, "GRID & PRINT GUIDES", None);
        let mut show = app.doc.grid.show;
        if ui.checkbox(&mut show, "Show Grid Overlay").changed() {
            app.push_undo();
            app.doc.grid.show = show;
            app.dirty = true;
        }
        let mut include = app.doc.grid.include_in_export;
        if ui
            .checkbox(&mut include, "Include grid in exports")
            .on_hover_text("Turn off for maps with a grid already baked into the artwork")
            .changed()
        {
            app.push_undo();
            app.doc.grid.include_in_export = include;
            app.dirty = true;
        }
        ui.horizontal(|ui| {
            theme::hint(ui, "Grid color");
            let mut color = theme::color32(app.doc.grid.color);
            let response = ui.color_edit_button_srgba(&mut color);
            if response.clicked() || response.drag_started() {
                app.push_undo();
            }
            if response.changed() {
                app.doc.grid.color = [color.r(), color.g(), color.b(), color.a()];
                app.dirty = true;
            }
        });
        let mut opacity = app.doc.grid.opacity;
        let response = ui.add(
            egui::Slider::new(&mut opacity, 0.0..=1.0)
                .text("Grid opacity")
                .show_value(true),
        );
        if response.drag_started() || response.gained_focus() {
            app.push_undo();
        }
        if response.changed() {
            app.doc.grid.opacity = opacity;
            app.dirty = true;
        }
        let mut thickness = app.doc.grid.thickness_px;
        ui.horizontal(|ui| {
            theme::hint(ui, "Line thickness");
            let response = ui.add(
                egui::Slider::new(&mut thickness, 1.0..=3.0)
                    .show_value(false)
                    .step_by(0.25),
            );
            if response.drag_started() || response.gained_focus() {
                app.push_undo();
            }
            if response.changed() {
                app.doc.grid.thickness_px = thickness;
                app.dirty = true;
            }
            ui.label(
                RichText::new(format!("{thickness:.2} px"))
                    .monospace()
                    .size(9.5)
                    .color(theme::MUTED),
            );
        });
        ui.horizontal(|ui| {
            theme::hint(ui, "Snap to grid");
            let old = app.doc.grid.snap;
            let mut snap = old;
            egui::ComboBox::from_id_salt("snap_mode")
                .selected_text(snap.label())
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut snap, SnapMode::Full, SnapMode::Full.label());
                    ui.selectable_value(&mut snap, SnapMode::Half, SnapMode::Half.label());
                    ui.selectable_value(&mut snap, SnapMode::Free, SnapMode::Free.label());
                });
            if snap != old {
                app.push_undo();
                app.doc.grid.snap = snap;
                app.dirty = true;
            }
        });
        let mut rot_snap = app.doc.grid.rotation_snap;
        if ui
            .checkbox(&mut rot_snap, "Snap rotation to 15 deg")
            .changed()
        {
            app.push_undo();
            app.doc.grid.rotation_snap = rot_snap;
            app.dirty = true;
        }
        theme::divider(ui);
        let mut guides = app.doc.grid.show_guides;
        if ui
            .checkbox(&mut guides, "Board & sheet trim guides")
            .changed()
        {
            app.push_undo();
            app.doc.grid.show_guides = guides;
            app.dirty = true;
        }
        let mut poster = app.doc.grid.show_poster_guide;
        if ui
            .checkbox(&mut poster, "Show 22 x 28 in poster board guide")
            .changed()
        {
            app.push_undo();
            app.doc.grid.show_poster_guide = poster;
            app.dirty = true;
        }
        let mut sheets = app.doc.grid.show_sheet_guides;
        if ui
            .checkbox(&mut sheets, "Show multi-sheet trim bounds")
            .changed()
        {
            app.push_undo();
            app.doc.grid.show_sheet_guides = sheets;
            app.dirty = true;
        }
        if app.doc.grid.show_sheet_guides {
            ui.horizontal(|ui| {
                let mut paper = app.doc.grid.paper;
                egui::ComboBox::from_id_salt("paper_size")
                    .selected_text(paper.label())
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut paper,
                            PaperSize::Letter,
                            PaperSize::Letter.label(),
                        );
                        ui.selectable_value(&mut paper, PaperSize::A4, PaperSize::A4.label());
                    });
                if paper != app.doc.grid.paper {
                    app.push_undo();
                    app.doc.grid.paper = paper;
                    app.dirty = true;
                }
            });
            let mut overlap = app.doc.grid.sheet_overlap_in;
            let response = ui.add(
                egui::Slider::new(&mut overlap, 0.0..=1.5)
                    .text("Sheet overlap (in)")
                    .step_by(0.05),
            );
            if response.drag_started() || response.gained_focus() {
                app.push_undo();
            }
            if response.changed() {
                app.doc.grid.sheet_overlap_in = overlap;
                app.dirty = true;
            }
        }
    });
}

fn base_map_section(app: &mut GridForgeApp, ui: &mut egui::Ui) {
    let Some(base) = app.doc.base_map.clone() else {
        return;
    };
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::section_title(
            ui,
            "BASE MAP",
            Some(&format!("{} x {} px", base.width_px, base.height_px)),
        );
        let (physical_w, physical_h) = base.physical_size_in(app.doc.grid.pixels_per_inch);
        theme::label_wrapped(
            ui,
            &format!(
                "Physical size at current calibration: {:.2} x {:.2} in",
                physical_w, physical_h
            ),
            10.2,
            theme::MUTED,
        );
        let mut brightness = base.brightness;
        let response = ui.add(
            egui::Slider::new(&mut brightness, -100..=100)
                .text("Brightness")
                .show_value(true),
        );
        if response.drag_started() || response.gained_focus() {
            app.push_undo();
        }
        if response.changed() {
            if let Some(target) = &mut app.doc.base_map {
                target.brightness = brightness;
            }
            app.dirty = true;
        }
        let mut contrast = base.contrast;
        let response = ui.add(
            egui::Slider::new(&mut contrast, -100..=100)
                .text("Contrast")
                .show_value(true),
        );
        if response.drag_started() || response.gained_focus() {
            app.push_undo();
        }
        if response.changed() {
            if let Some(target) = &mut app.doc.base_map {
                target.contrast = contrast;
            }
            app.dirty = true;
        }
        let mut opacity = base.opacity;
        let response = ui.add(
            egui::Slider::new(&mut opacity, 0.0..=1.0)
                .text("Base opacity")
                .show_value(true),
        );
        if response.drag_started() || response.gained_focus() {
            app.push_undo();
        }
        if response.changed() {
            if let Some(target) = &mut app.doc.base_map {
                target.opacity = opacity;
            }
            app.dirty = true;
        }
        if theme::ghost_button(ui, "Replace Base Map...").clicked() {
            app.import_base_map_dialog(ui.ctx());
        }
    });
}

fn selection_section(app: &mut GridForgeApp, ui: &mut egui::Ui) {
    let Some(item) = app.selected_item().cloned() else {
        if app.selected_pin().is_some() {
            theme::card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                theme::section_title(ui, "SELECTED GM PIN", None);
                theme::hint(ui, "Edit the pin title, notes, and enemy roster below.");
            });
        }
        return;
    };
    let layer_opacity = app.doc.layer(item.layer).opacity;
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::section_title(ui, "SELECTED ITEM", Some(item.layer.short_name()));
        ui.label(
            RichText::new(&item.name)
                .size(12.0)
                .strong()
                .color(theme::CYAN_BRIGHT),
        );
        let mut x = item.x;
        let mut y = item.y;
        let mut width = item.width_in;
        let mut height = item.height_in;
        let mut rotation = item.rotation;
        let mut opacity = item.opacity;
        let mut locked = item.locked;
        let mut changed = false;
        let mut snapshot = false;
        ui.horizontal(|ui| {
            theme::hint(ui, "X");
            let r = ui.add(egui::DragValue::new(&mut x).speed(0.05).suffix(" sq"));
            snapshot |= r.drag_started() || r.gained_focus();
            changed |= r.changed();
            theme::hint(ui, "Y");
            let r = ui.add(egui::DragValue::new(&mut y).speed(0.05).suffix(" sq"));
            snapshot |= r.drag_started() || r.gained_focus();
            changed |= r.changed();
        });
        ui.horizontal(|ui| {
            theme::hint(ui, "W");
            let r = ui.add(
                egui::DragValue::new(&mut width)
                    .range(0.05..=500.0)
                    .speed(0.05)
                    .suffix(" sq"),
            );
            snapshot |= r.drag_started() || r.gained_focus();
            changed |= r.changed();
            theme::hint(ui, "H");
            let r = ui.add(
                egui::DragValue::new(&mut height)
                    .range(0.05..=500.0)
                    .speed(0.05)
                    .suffix(" sq"),
            );
            snapshot |= r.drag_started() || r.gained_focus();
            changed |= r.changed();
        });
        let r = ui.add(
            egui::Slider::new(&mut rotation, 0.0..=360.0)
                .text("Rotation")
                .suffix(" deg")
                .step_by(0.5),
        );
        snapshot |= r.drag_started() || r.gained_focus();
        changed |= r.changed();
        let r = ui.add(
            egui::Slider::new(&mut opacity, 0.0..=1.0)
                .text("Item opacity")
                .show_value(true),
        );
        snapshot |= r.drag_started() || r.gained_focus();
        changed |= r.changed();
        if ui.checkbox(&mut locked, "Lock Item").changed() {
            changed = true;
        }
        theme::hint(ui, &format!("Layer opacity: {:.0}%", layer_opacity * 100.0));
        ui.horizontal(|ui| {
            if theme::ghost_button(ui, "Flip H (H)").clicked() {
                app.flip_selected(true);
            }
            if theme::ghost_button(ui, "Flip V (V)").clicked() {
                app.flip_selected(false);
            }
        });
        ui.horizontal(|ui| {
            if theme::ghost_button(ui, "Duplicate (Ctrl+D)").clicked() {
                app.duplicate_selected();
            }
            if theme::danger_button(ui, "Delete (Del)").clicked() {
                app.delete_selection();
            }
        });
        if changed {
            if !snapshot {
                app.push_undo();
            }
            if let Some(target) = app.selected_item_mut() {
                target.x = x;
                target.y = y;
                target.width_in = width.clamp(0.05, 500.0);
                target.height_in = height.clamp(0.05, 500.0);
                target.rotation = rotation.rem_euclid(360.0);
                target.opacity = opacity.clamp(0.0, 1.0);
                target.locked = locked;
                target.ensure_sane();
                app.dirty = true;
            }
        }
    });
}

fn gm_pins_section(app: &mut GridForgeApp, ui: &mut egui::Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::section_title(ui, "GM ENCOUNTER PINS", Some("Player export hides these"));
        let adding = app.tool == Tool::AddPin;
        if theme::toggle_chip(
            ui,
            adding,
            if adding {
                "Add GM Pin (armed)"
            } else {
                "Add GM Pin"
            },
        )
        .clicked()
        {
            app.tool = if adding { Tool::Select } else { Tool::AddPin };
        }
        let mut show = app.doc.layer(LayerId::GmPins).visible;
        if ui.checkbox(&mut show, "Show GM pins on canvas").changed() {
            app.push_undo();
            app.doc.layer_mut(LayerId::GmPins).visible = show;
            app.dirty = true;
        }
        let pins = app.doc.pins.clone();
        if pins.is_empty() {
            theme::hint(
                ui,
                "Arm Add GM Pin and click the map to create the first callout.",
            );
        } else {
            egui::ScrollArea::vertical()
                .id_salt("pin_list")
                .max_height(170.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    for pin in &pins {
                        let selected = app.selection == Selection::Pin(pin.id);
                        ui.horizontal(|ui| {
                            let badge = format!("{:>2}", pin.number);
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(badge)
                                            .monospace()
                                            .size(10.5)
                                            .color(theme::AMBER_INK),
                                    )
                                    .fill(if selected {
                                        theme::AMBER_BRIGHT
                                    } else {
                                        theme::AMBER
                                    })
                                    .corner_radius(egui::CornerRadius::same(9))
                                    .min_size(egui::vec2(24.0, 20.0)),
                                )
                                .clicked()
                            {
                                app.selection = Selection::Pin(pin.id);
                            }
                            let label = if pin.title.trim().is_empty() {
                                format!("Callout {}", pin.number)
                            } else {
                                pin.title.clone()
                            };
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(label).size(10.5).color(theme::TEXT),
                                    )
                                    .frame(false)
                                    .truncate(),
                                )
                                .clicked()
                            {
                                app.selection = Selection::Pin(pin.id);
                            }
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new("x").size(10.0).color(theme::ERROR),
                                            )
                                            .frame(false),
                                        )
                                        .on_hover_text("Delete pin")
                                        .clicked()
                                    {
                                        app.selection = Selection::Pin(pin.id);
                                        app.delete_selection();
                                    }
                                    let eye = if pin.visible { "V" } else { "-" };
                                    if ui
                                        .add(
                                            egui::Button::new(RichText::new(eye).size(11.0).color(
                                                if pin.visible {
                                                    theme::AMBER
                                                } else {
                                                    theme::DIM
                                                },
                                            ))
                                            .frame(false),
                                        )
                                        .clicked()
                                    {
                                        app.push_undo();
                                        if let Some(target) = app
                                            .doc
                                            .pins
                                            .iter_mut()
                                            .find(|candidate| candidate.id == pin.id)
                                        {
                                            target.visible = !pin.visible;
                                        }
                                        app.dirty = true;
                                    }
                                },
                            );
                        });
                    }
                });
        }
        theme::divider(ui);
        pin_editor(app, ui);
        ui.horizontal(|ui| {
            let old = app.doc.export.legend;
            let mut legend = old;
            egui::ComboBox::from_id_salt("legend_placement")
                .selected_text(legend.label())
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut legend, LegendPlacement::None, "Off");
                    ui.selectable_value(
                        &mut legend,
                        LegendPlacement::InsideBoard,
                        "Inside board footer",
                    );
                    ui.selectable_value(
                        &mut legend,
                        LegendPlacement::SeparateSheet,
                        "Separate Letter sheet",
                    );
                });
            if legend != old {
                app.push_undo();
                app.doc.export.legend = legend;
                app.dirty = true;
            }
        });
        let mut ruler = app.doc.export.scale_ruler;
        if ui
            .checkbox(&mut ruler, "Print scale ruler on GM export")
            .changed()
        {
            app.push_undo();
            app.doc.export.scale_ruler = ruler;
            app.dirty = true;
        }
        let mut titles = app.doc.export.print_pin_titles;
        if ui
            .checkbox(&mut titles, "Print pin titles beside badges")
            .changed()
        {
            app.push_undo();
            app.doc.export.print_pin_titles = titles;
            app.dirty = true;
        }
        if !pins.is_empty() && theme::ghost_button(ui, "Renumber pins 1..N").clicked() {
            app.push_undo();
            for (index, pin) in app.doc.pins.iter_mut().enumerate() {
                pin.number = (index + 1) as u32;
            }
            app.doc.next_pin = app.doc.pins.len() as u32 + 1;
            app.dirty = true;
        }
    });
}

fn pin_editor(app: &mut GridForgeApp, ui: &mut egui::Ui) {
    let Some(pin) = app.selected_pin().cloned() else {
        return;
    };
    theme::inset().show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::section_title(ui, &format!("PIN {}", pin.number), None);
        let mut title = pin.title.clone();
        let r = ui.add(
            egui::TextEdit::singleline(&mut title)
                .hint_text("Room 1: Carnival Entrance")
                .desired_width(f32::INFINITY),
        );
        if r.gained_focus() {
            app.push_undo();
        }
        if r.changed() {
            if let Some(target) = app.selected_pin_mut() {
                target.title = title;
            }
            app.dirty = true;
        }
        let mut notes = pin.notes.clone();
        let r = ui.add(
            egui::TextEdit::multiline(&mut notes)
                .hint_text("Read-aloud text, trap trigger, tactical reminder...")
                .desired_rows(3)
                .desired_width(f32::INFINITY),
        );
        if r.gained_focus() {
            app.push_undo();
        }
        if r.changed() {
            if let Some(target) = app.selected_pin_mut() {
                target.notes = notes;
            }
            app.dirty = true;
        }
        let mut enemies = pin.enemies.join(", ");
        let r = ui.add(
            egui::TextEdit::singleline(&mut enemies)
                .hint_text("Enemy roster: 2 goblins, 1 bugbear")
                .desired_width(f32::INFINITY),
        );
        if r.gained_focus() {
            app.push_undo();
        }
        if r.changed() {
            if let Some(target) = app.selected_pin_mut() {
                target.enemies = enemies
                    .split(',')
                    .map(str::trim)
                    .filter(|tag| !tag.is_empty())
                    .map(str::to_owned)
                    .collect();
            }
            app.dirty = true;
        }
        ui.horizontal(|ui| {
            theme::hint(ui, "Position");
            let mut x = pin.x;
            let mut y = pin.y;
            let rx = ui.add(egui::DragValue::new(&mut x).speed(0.05).suffix(" sq"));
            let ry = ui.add(egui::DragValue::new(&mut y).speed(0.05).suffix(" sq"));
            if rx.drag_started() || ry.drag_started() || rx.gained_focus() || ry.gained_focus() {
                app.push_undo();
            }
            if rx.changed() || ry.changed() {
                if let Some(target) = app.selected_pin_mut() {
                    target.x = x;
                    target.y = y;
                }
                app.dirty = true;
            }
        });
    });
}

fn project_section(app: &mut GridForgeApp, ui: &mut egui::Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::section_title(ui, "PROJECT", Some(if app.dirty { "Unsaved" } else { "Saved" }));
        let mut title = app.doc.title.clone();
        let title_response = ui.add(
            egui::TextEdit::singleline(&mut title)
                .hint_text("Project title")
                .desired_width(f32::INFINITY),
        );
        if title_response.gained_focus() {
            app.push_undo();
        }
        if title_response.changed() {
            app.doc.title = title;
            app.dirty = true;
        }
        let mut embed = app.doc.embed_assets;
        if ui
            .checkbox(&mut embed, "Embed assets when saving")
            .on_hover_text("Portable .gforge files, potentially very large")
            .changed()
        {
            app.push_undo();
            app.doc.embed_assets = embed;
            app.dirty = true;
        }
        theme::hint(
            ui,
            &format!(
                "{} asset folders - {} files indexed",
                app.doc.asset_folders.len(),
                app.assets.count()
            ),
        );
        if let Some(path) = &app.project_path {
            theme::label_wrapped(ui, &path.display().to_string(), 9.8, theme::DIM);
        } else {
            theme::hint(ui, "Not saved yet. Save as .gforge to keep relative asset paths.");
        }
        ui.horizontal(|ui| {
            if theme::ghost_button(ui, "Save").clicked() {
                app.save_project(false);
            }
            if theme::ghost_button(ui, "Save As...").clicked() {
                app.save_project(true);
            }
        });
        theme::divider(ui);
        theme::hint(
            ui,
            "Ctrl+Z / Ctrl+Y undo - Del delete - Ctrl+D duplicate - H/V flip - F fit - Esc cancel tool",
        );
    });
}
