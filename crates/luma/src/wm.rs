//! luma's window manager: stacking, moving, resizing and window frames.

use crate::app::{Action, Luma};
use crate::paint::{self, Glyph};
use crate::pane::{Pane, folder_title};
use crate::{files, personalize, style};
use eframe::egui::{self, Color32, CornerRadius, CursorIcon, Rect, Sense, UiBuilder, pos2, vec2};
use luma_core::theme::Side;

const TITLE_HEIGHT: f32 = 36.0;
const MIN_SIZE: egui::Vec2 = vec2(420.0, 280.0);

pub enum Kind {
    Files(Pane),
    Personalize,
}

pub struct Win {
    pub id: u64,
    pub kind: Kind,
    pub rect: Rect,
    pub minimized: bool,
    pub maximized: bool,
}

impl Win {
    pub fn title(&self) -> String {
        match &self.kind {
            Kind::Files(pane) => folder_title(&pane.dir),
            Kind::Personalize => "Personalize".into(),
        }
    }

    pub fn layer(&self) -> egui::Id {
        egui::Id::unique(("window", self.id))
    }

    /// Where the window is drawn inside `work`, the area the taskbar leaves.
    pub fn placed(&self, work: Rect) -> Rect {
        if self.maximized {
            return work;
        }
        let size = self.rect.size().min(work.size()).max(MIN_SIZE);
        // The title bar always stays reachable.
        let x = self
            .rect
            .left()
            .clamp(work.left() - size.x + 120.0, work.right() - 120.0);
        let y = self
            .rect
            .top()
            .clamp(work.top(), (work.bottom() - TITLE_HEIGHT).max(work.top()));
        Rect::from_min_size(pos2(x, y), size)
    }
}

/// Draws every open window, bottom first.
pub fn show(luma: &mut Luma, ctx: &egui::Context, actions: &mut Vec<Action>) {
    for index in 0..luma.wins.len() {
        // Taken out so its content can borrow the rest of the state.
        let mut win = luma.wins.remove(index);
        if !win.minimized {
            window(luma, ctx, &mut win, actions);
        }
        luma.wins.insert(index, win);
    }
}

fn window(luma: &mut Luma, ctx: &egui::Context, win: &mut Win, actions: &mut Vec<Action>) {
    let theme = luma.theme().clone();
    let rect = win.placed(luma.work);
    let focused = luma.focus == win.id;
    let radius = if win.maximized {
        0
    } else {
        theme.metrics.corner_radius
    };
    let area = egui::Area::new(win.layer())
        .order(egui::Order::Middle)
        .fixed_pos(rect.min)
        .constrain(false)
        .fade_in(false)
        .show(ctx, |ui| {
            ui.set_clip_rect(rect.expand(60.0));
            // Claims the whole window so clicks do not reach what is behind.
            ui.allocate_rect(rect, Sense::click_and_drag());
            let painter = ui.painter();
            if !win.maximized {
                painter.add(style::shadow().as_shape(rect, CornerRadius::same(radius)));
            }
            painter.rect_filled(rect, radius, style::color(theme.colors.background));
            let title = Rect::from_min_size(rect.min, vec2(rect.width(), TITLE_HEIGHT));
            title_bar(luma, ui, win, title, radius, actions);

            let body = Rect::from_min_max(title.left_bottom(), rect.max);
            ui.scope_builder(UiBuilder::new().max_rect(body), |ui| {
                ui.set_clip_rect(body);
                let id = win.id;
                match &mut win.kind {
                    Kind::Files(pane) => files::show(luma, ui, id, pane, actions),
                    Kind::Personalize => personalize::show(luma, ui, actions),
                }
            });

            let outline = if focused {
                egui::Stroke::new(1.0, style::color(theme.colors.text).gamma_multiply(0.3))
            } else {
                style::hairline(&theme)
            };
            ui.painter()
                .rect_stroke(rect, radius, outline, egui::StrokeKind::Inside);
            if !win.maximized {
                resize_grips(ui, win, rect);
            }
        });
    // Keeps egui's stacking equal to ours.
    ctx.move_to_top(area.response.layer_id);
}

fn title_bar(
    luma: &Luma,
    ui: &mut egui::Ui,
    win: &mut Win,
    bar: Rect,
    radius: u8,
    actions: &mut Vec<Action>,
) {
    let theme = luma.theme();
    let top = CornerRadius {
        nw: radius,
        ne: radius,
        sw: 0,
        se: 0,
    };
    ui.painter()
        .rect_filled(bar, top, style::color(theme.colors.panel));
    ui.painter()
        .hline(bar.x_range(), bar.bottom() - 0.5, style::hairline(theme));

    let drag = ui.interact(bar, win.layer().with("title"), Sense::click_and_drag());
    if drag.double_clicked() {
        actions.push(Action::ToggleMaximize(win.id));
    } else if drag.dragged() && !win.maximized {
        win.rect = win.placed(luma.work).translate(drag.drag_delta());
    }

    let text = style::color(theme.colors.text);
    let color = if luma.focus == win.id {
        text
    } else {
        text.gamma_multiply(0.45)
    };
    ui.painter().text(
        bar.center(),
        egui::Align2::CENTER_CENTER,
        win.title(),
        egui::FontId::proportional(13.5),
        color,
    );

    let buttons = [
        (
            Glyph::Close,
            Action::Close(win.id),
            Color32::from_rgb(255, 95, 87),
        ),
        (
            Glyph::Maximize,
            Action::ToggleMaximize(win.id),
            Color32::from_rgb(40, 200, 64),
        ),
        (
            Glyph::Minimize,
            Action::Minimize(win.id),
            Color32::from_rgb(254, 188, 46),
        ),
    ];
    match theme.window_controls {
        // Colored dots, ordered close, minimize, maximize.
        Side::Left => {
            for (slot, (glyph, action, fill)) in buttons.into_iter().enumerate() {
                let order = [0.0, 2.0, 1.0][slot];
                let center = pos2(bar.left() + 20.0 + order * 21.0, bar.center().y);
                let hit = Rect::from_center_size(center, vec2(19.0, 19.0));
                let response = ui.interact(hit, win.layer().with(slot), Sense::click());
                ui.painter().circle_filled(center, 6.5, fill);
                if response.hovered() {
                    let inner = Rect::from_center_size(center, vec2(8.0, 8.0));
                    paint::glyph(ui.painter(), inner, glyph, Color32::from_black_alpha(160));
                }
                if response.clicked() {
                    actions.push(action);
                }
            }
        }
        Side::Right => {
            for (slot, (glyph, action, _)) in buttons.into_iter().enumerate() {
                let right = bar.right() - slot as f32 * 44.0;
                let hit = Rect::from_min_max(
                    pos2(right - 44.0, bar.top() + 1.0),
                    pos2(right, bar.bottom() - 1.0),
                );
                let response = ui.interact(hit, win.layer().with(slot), Sense::click());
                let mut icon_color = color;
                if response.hovered() {
                    let close = matches!(glyph, Glyph::Close);
                    let fill = if close {
                        icon_color = Color32::WHITE;
                        Color32::from_rgb(196, 43, 28)
                    } else {
                        text.gamma_multiply(0.12)
                    };
                    let corner = CornerRadius {
                        ne: if close { radius } else { 0 },
                        ..CornerRadius::ZERO
                    };
                    ui.painter().rect_filled(hit, corner, fill);
                }
                let inner = Rect::from_center_size(hit.center(), vec2(12.0, 12.0));
                paint::glyph(ui.painter(), inner, glyph, icon_color);
                if response.clicked() {
                    actions.push(action);
                }
            }
        }
    }
}

fn resize_grips(ui: &mut egui::Ui, win: &mut Win, rect: Rect) {
    const GRIP: f32 = 7.0;
    let grips = [
        (
            Rect::from_min_max(
                pos2(rect.right() - GRIP, rect.top() + TITLE_HEIGHT),
                pos2(rect.right(), rect.bottom() - GRIP),
            ),
            CursorIcon::ResizeHorizontal,
            vec2(1.0, 0.0),
        ),
        (
            Rect::from_min_max(
                pos2(rect.left(), rect.bottom() - GRIP),
                pos2(rect.right() - GRIP, rect.bottom()),
            ),
            CursorIcon::ResizeVertical,
            vec2(0.0, 1.0),
        ),
        (
            Rect::from_min_max(rect.max - vec2(GRIP * 2.0, GRIP * 2.0), rect.max),
            CursorIcon::ResizeNwSe,
            vec2(1.0, 1.0),
        ),
    ];
    for (i, (grip, cursor, axis)) in grips.into_iter().enumerate() {
        let response = ui.interact(grip, win.layer().with(("grip", i)), Sense::drag());
        if response.hovered() || response.dragged() {
            ui.ctx().set_cursor_icon(cursor);
        }
        if response.dragged() {
            let size = (rect.size() + response.drag_delta() * axis).max(MIN_SIZE);
            win.rect = Rect::from_min_size(rect.min, size);
        }
    }
}
