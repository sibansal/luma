//! Small drawing helpers. Glyphs are drawn as shapes so they stay crisp and do
//! not depend on what a font happens to include.

use eframe::egui::{
    self, Align2, Color32, FontId, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, pos2, vec2,
};

#[derive(Clone, Copy)]
pub enum Glyph {
    Back,
    Forward,
    Up,
    Close,
    Minimize,
    Maximize,
    Power,
    Sleep,
    Gear,
}

pub fn glyph(painter: &egui::Painter, rect: Rect, glyph: Glyph, color: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) / 2.0;
    let stroke = Stroke::new((r / 5.0).max(1.4), color);
    let at = |x: f32, y: f32| pos2(c.x + x * r, c.y + y * r);
    let line = |points: Vec<Pos2>| painter.add(egui::Shape::line(points, stroke));
    let arc = |radius: f32, from: f32, to: f32| {
        (0..=24)
            .map(|i| {
                let a = from + (to - from) * i as f32 / 24.0;
                at(a.cos() * radius, a.sin() * radius)
            })
            .collect::<Vec<_>>()
    };
    match glyph {
        Glyph::Back => {
            line(vec![at(0.3, -0.6), at(-0.35, 0.0), at(0.3, 0.6)]);
        }
        Glyph::Forward => {
            line(vec![at(-0.3, -0.6), at(0.35, 0.0), at(-0.3, 0.6)]);
        }
        Glyph::Up => {
            line(vec![at(-0.6, 0.3), at(0.0, -0.35), at(0.6, 0.3)]);
        }
        Glyph::Close => {
            line(vec![at(-0.55, -0.55), at(0.55, 0.55)]);
            line(vec![at(0.55, -0.55), at(-0.55, 0.55)]);
        }
        Glyph::Minimize => {
            line(vec![at(-0.6, 0.0), at(0.6, 0.0)]);
        }
        Glyph::Maximize => {
            let square = Rect::from_center_size(c, vec2(r * 1.1, r * 1.1));
            painter.rect_stroke(square, 1.0, stroke, StrokeKind::Middle);
        }
        Glyph::Power => {
            use std::f32::consts::PI;
            line(arc(0.7, -0.3 * PI, 1.3 * PI));
            line(vec![at(0.0, -0.85), at(0.0, -0.1)]);
        }
        Glyph::Sleep => {
            let mut moon = arc(0.7, 0.25, 4.45);
            moon.extend([at(0.0, 0.0), moon[0]]);
            line(moon);
        }
        Glyph::Gear => {
            painter.circle_stroke(c, r * 0.3, stroke);
            painter.circle_stroke(c, r * 0.62, stroke);
            for i in 0..8 {
                let (sin, cos) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                line(vec![at(cos * 0.62, sin * 0.62), at(cos * 0.9, sin * 0.9)]);
            }
        }
    }
}

/// luma's own mark: a ringed dot with a highlight.
pub fn logo(painter: &egui::Painter, center: Pos2, radius: f32, accent: Color32) {
    painter.circle_filled(center, radius, accent);
    painter.circle_filled(
        center + vec2(radius * 0.26, -radius * 0.26),
        radius * 0.46,
        Color32::from_white_alpha(235),
    );
}

/// A borderless square button showing a glyph.
pub fn glyph_button(ui: &mut Ui, shape: Glyph, enabled: bool, tip: &str) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(vec2(28.0, 28.0), sense);
    let visuals = ui.visuals();
    if enabled && response.hovered() {
        ui.painter().rect_filled(
            rect,
            visuals.widgets.hovered.corner_radius,
            visuals.widgets.hovered.weak_bg_fill,
        );
    }
    let color = if enabled {
        visuals.text_color()
    } else {
        visuals.text_color().gamma_multiply(0.3)
    };
    glyph(ui.painter(), rect.shrink(8.0), shape, color);
    response.on_hover_text(tip)
}

/// Text on one or two centered lines, cut with an ellipsis.
pub fn caption(ui: &Ui, top: Pos2, width: f32, text: &str, color: Color32, shadow: bool) {
    let mut job = egui::text::LayoutJob::simple(
        text.to_owned(),
        FontId::proportional(12.5),
        Color32::PLACEHOLDER,
        width,
    );
    job.wrap.max_rows = 2;
    job.halign = egui::Align::Center;
    let galley = ui.painter().layout_job(job);
    // A centered galley is laid out around x = 0.
    if shadow {
        for offset in [vec2(0.0, 1.0), vec2(1.0, 1.0)] {
            ui.painter()
                .galley(top + offset, galley.clone(), Color32::from_black_alpha(190));
        }
    }
    ui.painter().galley(top, galley, color);
}

/// An icon with a caption under it, used on the desktop and in menus.
pub struct Tile<'a> {
    pub icon: Option<&'a egui::TextureHandle>,
    pub label: &'a str,
    pub icon_side: f32,
    pub selected: bool,
    /// White text with a shadow, for use on top of a wallpaper.
    pub on_wallpaper: bool,
}

impl Tile<'_> {
    pub fn show(self, ui: &Ui, rect: Rect, response: &Response) {
        let visuals = ui.visuals();
        let radius = visuals.widgets.hovered.corner_radius;
        let highlight = if self.on_wallpaper {
            Color32::WHITE
        } else {
            visuals.text_color()
        };
        if self.selected {
            ui.painter()
                .rect_filled(rect, radius, highlight.gamma_multiply(0.2));
        } else if response.hovered() {
            ui.painter()
                .rect_filled(rect, radius, highlight.gamma_multiply(0.1));
        }
        let icon = Rect::from_center_size(
            pos2(rect.center().x, rect.top() + 8.0 + self.icon_side / 2.0),
            vec2(self.icon_side, self.icon_side),
        );
        if let Some(texture) = self.icon {
            image(ui.painter(), texture, icon);
        }
        let color = if self.on_wallpaper {
            Color32::WHITE
        } else {
            visuals.text_color()
        };
        caption(
            ui,
            pos2(rect.center().x, icon.bottom() + 5.0),
            rect.width() - 8.0,
            self.label,
            color,
            self.on_wallpaper,
        );
    }
}

pub fn image(painter: &egui::Painter, texture: &egui::TextureHandle, rect: Rect) {
    let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    painter.image(texture.id(), rect, uv, Color32::WHITE);
}

/// Fills `rect` with the texture, cropping the excess instead of stretching.
pub fn image_cover(
    painter: &egui::Painter,
    texture: &egui::TextureHandle,
    rect: Rect,
    radius: egui::CornerRadius,
) {
    let size = texture.resolution_vec2();
    let scale = (rect.width() / size.x).max(rect.height() / size.y);
    let used = vec2(
        rect.width() / (size.x * scale),
        rect.height() / (size.y * scale),
    );
    let uv = Rect::from_center_size(pos2(0.5, 0.5), used);
    painter.add(
        egui::epaint::RectShape::filled(rect, radius, Color32::WHITE)
            .with_texture(texture.id(), uv),
    );
}

/// A single line of text, cut with an ellipsis, anchored at its left center.
pub fn line(
    painter: &egui::Painter,
    left: Pos2,
    width: f32,
    text: &str,
    size: f32,
    color: Color32,
) {
    let mut job = egui::text::LayoutJob::simple_singleline(
        text.to_owned(),
        FontId::proportional(size),
        color,
    );
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(0.0));
    let galley = painter.layout_job(job);
    let pos = Align2::LEFT_CENTER.anchor_size(left, galley.size()).min;
    painter.galley(pos, galley, color);
}
