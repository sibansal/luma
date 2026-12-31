mod app;
mod desktop;
mod files;
mod menu;
mod overlay;
mod paint;
mod pane;
mod personalize;
mod shell;
mod style;
mod taskbar;
mod wm;

use eframe::egui;

fn main() -> eframe::Result {
    // Also the way to recover by hand if the Dock was left hidden.
    if std::env::args().any(|a| a == "--restore-dock") {
        if let Some(backup) = luma_core::config::dock_backup()
            && let Err(e) = luma_platform::dock::restore(&backup)
        {
            eprintln!("Could not restore the Dock: {e}");
            std::process::exit(1);
        }
        return Ok(());
    }
    // `--windowed` keeps luma in a normal window during development.
    let windowed = std::env::args().any(|a| a == "--windowed");
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(overlay::DESKTOP_TITLE)
        .with_inner_size([1280.0, 820.0]);
    if !windowed {
        // Not macOS full screen: that is a separate Space, which luma would
        // leave behind as soon as another app opened. Instead the desktop is a
        // borderless window the size of the screen, behind every app.
        viewport = viewport
            .with_decorations(false)
            .with_resizable(false)
            .with_has_shadow(false)
            .with_position([0.0, 0.0])
            .with_window_level(egui::WindowLevel::AlwaysOnBottom);
    }
    eframe::run_native(
        "luma",
        eframe::NativeOptions {
            viewport,
            // A remembered size would fight the screen-sized desktop.
            persist_window: false,
            ..Default::default()
        },
        Box::new(move |cc| Ok(Box::new(app::Luma::new(cc, !windowed)))),
    )
}
