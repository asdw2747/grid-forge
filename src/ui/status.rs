//! Status footer with coordinates, physical readout, export progress, and
//! transient notices.

use egui::{RichText, Stroke, Ui};

use crate::app::{GridForgeApp, Selection};
use crate::theme;

pub fn status_bar(app: &mut GridForgeApp, root: &mut Ui) {
    egui::Panel::bottom("gridforge_status")
        .exact_size(30.0)
        .frame(
            egui::Frame::new()
                .fill(theme::BG)
                .inner_margin(egui::Margin::symmetric(12, 4))
                .stroke(Stroke::new(1.0, theme::BORDER_SOFT)),
        )
        .show(root, |ui| {
            ui.horizontal(|ui| {
                let dot = if app.dirty {
                    theme::AMBER
                } else {
                    theme::SUCCESS
                };
                ui.label(RichText::new("●").size(8.0).color(dot));
                ui.label(
                    RichText::new(&app.doc.title)
                        .size(11.0)
                        .strong()
                        .color(theme::TEXT),
                );
                if let Some(notice) = &app.notice {
                    ui.separator();
                    ui.add(
                        egui::Label::new(
                            RichText::new(&notice.text).size(10.5).color(notice.color),
                        )
                        .truncate(),
                    );
                }
                if let Some(world) = app.hover_world {
                    ui.separator();
                    ui.label(
                        RichText::new(format!("X {:.2}  Y {:.2} sq", world.x, world.y))
                            .monospace()
                            .size(10.0)
                            .color(theme::MUTED),
                    );
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(job) = &app.export_job {
                        ui.add(
                            egui::ProgressBar::new(job.progress())
                                .desired_width(130.0)
                                .text(format!("{:.0}%", job.progress() * 100.0)),
                        );
                    } else {
                        ui.label(
                            RichText::new(format!("{:.0}% zoom", app.view.zoom * 100.0))
                                .monospace()
                                .size(10.0)
                                .color(theme::CYAN),
                        );
                    }
                    ui.label(
                        RichText::new(format!(
                            "{:.2} px/in  |  {:.1} x {:.1} in  |  {} DPI",
                            app.doc.grid.pixels_per_inch,
                            app.doc.board.width_in,
                            app.doc.board.height_in,
                            app.doc.export.dpi.round()
                        ))
                        .monospace()
                        .size(10.0)
                        .color(theme::MUTED),
                    );
                    let selection = match app.selection {
                        Selection::None => "No selection".to_owned(),
                        Selection::Item(id) => app
                            .doc
                            .items
                            .iter()
                            .find(|item| item.id == id)
                            .map(|item| format!("Selected: {}", item.name))
                            .unwrap_or_else(|| "No selection".to_owned()),
                        Selection::Pin(id) => app
                            .doc
                            .pins
                            .iter()
                            .find(|pin| pin.id == id)
                            .map(|pin| format!("Pin {}", pin.number))
                            .unwrap_or_else(|| "No selection".to_owned()),
                    };
                    ui.label(RichText::new(selection).size(10.0).color(theme::DIM));
                });
            });
        });
}
