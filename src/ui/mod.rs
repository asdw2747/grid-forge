pub mod left;
pub mod right;
pub mod status;
pub mod top;

use crate::app::{GridForgeApp, PendingAction};
use crate::theme;

pub fn show_unsaved_modal(app: &mut GridForgeApp, ctx: &egui::Context) {
    let Some(action) = app.pending_action.clone() else {
        return;
    };
    let detail = match &action {
        PendingAction::New => {
            "Start a new map? The current project has unsaved changes.".to_owned()
        }
        PendingAction::Open(path) => format!(
            "Open {}? The current project has unsaved changes.",
            path.display()
        ),
        PendingAction::Quit => {
            "Quit GridForge? The current project has unsaved changes.".to_owned()
        }
    };
    let mut close = false;
    let mut discard = false;
    let mut save = false;
    egui::Window::new("Unsaved changes")
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .collapsible(false)
        .resizable(false)
        .movable(false)
        .frame(theme::card())
        .show(ctx, |ui| {
            ui.set_min_width(420.0);
            ui.label(egui::RichText::new(detail).size(13.0).color(theme::TEXT));
            theme::hint(
                ui,
                "Save the .gforge project before continuing, or discard the changes.",
            );
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if theme::primary_button(ui, "Save and continue").clicked() {
                    save = true;
                }
                if theme::ghost_button(ui, "Discard changes").clicked() {
                    discard = true;
                }
                if theme::ghost_button(ui, "Cancel").clicked() {
                    close = true;
                }
            });
        });

    if save {
        if app.save_project(false) {
            app.pending_action = None;
            if matches!(action, PendingAction::Quit) {
                app.dirty = false;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            } else {
                app.execute_pending(action);
            }
        }
    } else if discard {
        app.pending_action = None;
        app.dirty = false;
        if matches!(action, PendingAction::Quit) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else {
            app.execute_pending(action);
        }
    } else if close {
        app.pending_action = None;
    }
}
