mod app;
mod desktop;
mod files;
mod menu;
mod paint;
mod pane;
mod personalize;
mod shell;
mod style;
mod taskbar;
mod wm;

use eframe::egui;

fn main() -> eframe::Result {
    // `--windowed` keeps luma in a normal window during development.
    let windowed = std::env::args().any(|a| a == "--windowed");
    let viewport = egui::ViewportBuilder::default()
        .with_inner_size([1280.0, 820.0])
        .with_fullscreen(!windowed);
    eframe::run_native(
        "luma",
        eframe::NativeOptions {
            viewport,
            ..Default::default()
        },
        Box::new(|cc| Ok(Box::new(app::Luma::new(cc)))),
    )
}
