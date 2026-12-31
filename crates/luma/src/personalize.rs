//! The Personalize window: theme, wallpaper, taskbar and desktop.

use crate::app::{Action, Luma};
use crate::{paint, style};
use eframe::egui::{self, CornerRadius, Rect, Sense, pos2, vec2};
use luma_core::theme::{BarStyle, Position, Theme};

const CARD: egui::Vec2 = vec2(180.0, 112.0);

pub fn show(luma: &mut Luma, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
    egui::Frame::new().inner_margin(20).show(ui, |ui| {
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.heading("Theme");
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(14.0, 14.0);
                    for theme in luma.themes.clone() {
                        theme_card(luma, ui, &theme, actions);
                    }
                });
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Create theme from current").clicked() {
                        actions.push(Action::DuplicateTheme);
                    }
                    if ui.button("Reload themes").clicked() {
                        actions.push(Action::ReloadThemes);
                    }
                });

                ui.add_space(18.0);
                ui.heading("Wallpaper");
                let current = luma.config.wallpaper.clone();
                for (value, label) in [("theme", "From the theme"), ("system", "Same as macOS")] {
                    if ui.radio(current == value, label).clicked() {
                        actions.push(Action::SetWallpaper(value.into()));
                    }
                }
                if current != "theme" && current != "system" {
                    ui.label(format!("Image: {current}"));
                }
                ui.weak(
                    "To use your own picture, right click it in Files and choose Set as Wallpaper.",
                );

                ui.add_space(18.0);
                ui.heading("Taskbar");
                ui.horizontal(|ui| {
                    for (label, value) in [
                        ("Theme default", None),
                        ("Top", Some(Position::Top)),
                        ("Bottom", Some(Position::Bottom)),
                    ] {
                        if ui
                            .radio(luma.config.taskbar_position == value, label)
                            .clicked()
                        {
                            actions.push(Action::SetTaskbarPosition(value));
                        }
                    }
                });

                ui.add_space(18.0);
                ui.heading("Desktop");
                let mut icons = luma.config.desktop_icons;
                if ui.checkbox(&mut icons, "Show desktop icons").changed() {
                    actions.push(Action::ToggleDesktopIcons);
                }

                ui.add_space(18.0);
                ui.heading("macOS Dock");
                let mut hide = luma.config.hide_dock;
                if ui
                    .checkbox(&mut hide, "Keep the Dock hidden while luma runs")
                    .changed()
                {
                    actions.push(Action::ToggleHideDock);
                }
                ui.weak("Your Dock settings come back when luma quits.");
            });
    });
}

/// A miniature of the theme: its wallpaper with its taskbar.
fn theme_card(luma: &mut Luma, ui: &mut egui::Ui, theme: &Theme, actions: &mut Vec<Action>) {
    let (rect, response) = ui.allocate_exact_size(CARD + vec2(0.0, 24.0), Sense::click());
    let preview = Rect::from_min_size(rect.min, CARD);
    let selected = luma.theme().id == theme.id;
    let texture = luma.preview(ui.ctx(), theme);
    let radius = CornerRadius::same(theme.metrics.corner_radius);
    paint::image_cover(ui.painter(), &texture, preview, radius);

    let bar = style::color(theme.colors.taskbar);
    let accent = style::color(theme.colors.accent);
    let painter = ui.painter();
    let strip = match theme.taskbar.style {
        BarStyle::Dock => Rect::from_center_size(
            pos2(preview.center().x, preview.bottom() - 12.0),
            vec2(90.0, 14.0),
        ),
        _ => Rect::from_min_max(pos2(preview.left(), preview.bottom() - 15.0), preview.max),
    };
    painter.rect_filled(strip, 3.0, bar);
    let first = match theme.taskbar.style {
        BarStyle::Labels => strip.left() + 10.0,
        _ => strip.center().x - 24.0,
    };
    for i in 0..4 {
        let at = pos2(first + i as f32 * 16.0, strip.center().y);
        let color = if i == 0 {
            accent
        } else {
            style::color(theme.colors.text).gamma_multiply(0.45)
        };
        painter.circle_filled(at, 4.0, color);
    }

    let stroke = if selected {
        egui::Stroke::new(3.0, ui.visuals().selection.stroke.color)
    } else if response.hovered() {
        egui::Stroke::new(2.0, ui.visuals().text_color().gamma_multiply(0.4))
    } else {
        egui::Stroke::NONE
    };
    ui.painter()
        .rect_stroke(preview, radius, stroke, egui::StrokeKind::Outside);
    ui.painter().text(
        pos2(rect.center().x, rect.bottom() - 9.0),
        egui::Align2::CENTER_CENTER,
        &theme.name,
        egui::FontId::proportional(13.0),
        ui.visuals().text_color(),
    );
    if response.clicked() {
        actions.push(Action::SetTheme(theme.id.clone()));
    }
}
