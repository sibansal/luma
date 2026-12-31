//! Turns a luma theme into egui styling.

use eframe::egui::{self, Color32, CornerRadius, Stroke};
use luma_core::theme::{Rgb, Theme};
use std::sync::Arc;

pub fn color(rgb: Rgb) -> Color32 {
    Color32::from_rgb(rgb.0, rgb.1, rgb.2)
}

/// Uses the macOS system font when present; egui's own font otherwise.
pub fn install_fonts(ctx: &egui::Context) {
    let Ok(bytes) = std::fs::read("/System/Library/Fonts/SFNS.ttf") else {
        return;
    };
    let mut fonts = egui::FontDefinitions::default();
    fonts
        .font_data
        .insert("system".into(), Arc::new(egui::FontData::from_owned(bytes)));
    if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
        family.insert(0, "system".into());
    }
    ctx.set_fonts(fonts);
}

/// A faint outline that reads on both light and dark surfaces.
pub fn hairline(theme: &Theme) -> Stroke {
    Stroke::new(1.0, color(theme.colors.text).gamma_multiply(0.14))
}

pub fn shadow() -> egui::Shadow {
    egui::Shadow {
        offset: [0, 10],
        blur: 34,
        spread: 0,
        color: Color32::from_black_alpha(110),
    }
}

pub fn radius(theme: &Theme) -> CornerRadius {
    CornerRadius::same(theme.metrics.corner_radius)
}

pub fn apply(ctx: &egui::Context, theme: &Theme) {
    let mut visuals = if theme.dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    let c = &theme.colors;
    let accent = color(c.accent);
    let text = color(c.text);
    visuals.panel_fill = color(c.background);
    visuals.window_fill = color(c.panel);
    visuals.extreme_bg_color = color(c.background);
    visuals.override_text_color = Some(text);
    visuals.weak_text_color = Some(text.gamma_multiply(0.6));
    visuals.hyperlink_color = accent;
    visuals.selection.bg_fill = accent.gamma_multiply(0.45);
    visuals.selection.stroke = Stroke::new(1.0, accent);
    visuals.window_stroke = hairline(theme);
    visuals.window_shadow = shadow();
    visuals.popup_shadow = shadow();
    visuals.menu_corner_radius = radius(theme);
    let widgets = &mut visuals.widgets;
    for widget in [
        &mut widgets.noninteractive,
        &mut widgets.inactive,
        &mut widgets.hovered,
        &mut widgets.active,
        &mut widgets.open,
    ] {
        widget.corner_radius = radius(theme);
        widget.bg_stroke = Stroke::NONE;
        widget.expansion = 0.0;
    }
    widgets.noninteractive.bg_stroke = hairline(theme);
    widgets.inactive.weak_bg_fill = text.gamma_multiply(0.07);
    widgets.inactive.bg_fill = text.gamma_multiply(0.18);
    widgets.hovered.weak_bg_fill = text.gamma_multiply(0.13);
    widgets.active.weak_bg_fill = accent.gamma_multiply(0.45);
    ctx.set_theme(if theme.dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    });
    ctx.set_visuals(visuals);
    ctx.all_styles_mut(|style| {
        style.spacing.button_padding = egui::vec2(10.0, 5.0);
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.interact_size.y = 26.0;
        style.interaction.selectable_labels = false;
    });
}
