#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;

use eframe::egui;
use grid_forge::app::GridForgeApp;
use grid_forge::icon;

fn main() -> eframe::Result {
    install_panic_hook();

    let startup_path: Option<PathBuf> =
        std::env::args_os().skip(1).map(PathBuf::from).find(|path| {
            path.extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| extension.eq_ignore_ascii_case("gforge"))
        });

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("GridForge")
            .with_app_id("grid-forge")
            .with_inner_size([1500.0, 940.0])
            .with_min_inner_size([1180.0, 760.0])
            .with_icon(icon::load_icon()),
        renderer: eframe::Renderer::Glow,
        centered: true,
        ..Default::default()
    };

    let result = eframe::run_native(
        "GridForge",
        native_options,
        Box::new(move |cc| Ok(Box::new(GridForgeApp::new(cc, startup_path)))),
    );

    if let Err(error) = &result {
        let message = format!(
            "GridForge could not start the graphical interface.\n\n{error}\n\n\
             On Linux, check that an X11/Wayland OpenGL session is available. On Windows, \
             verify the executable was built with the included static-CRT configuration."
        );
        eprintln!("{message}");
        let _ = rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("GridForge - Startup Error")
            .set_description(&message)
            .show();
    }
    result
}

fn install_panic_hook() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        default_hook(panic_info);
        let message = format!("GridForge encountered an unexpected error:\n\n{panic_info}");
        let _ = rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("GridForge - Unexpected Error")
            .set_description(&message)
            .set_buttons(rfd::MessageButtons::Ok)
            .show();
    }));
}
