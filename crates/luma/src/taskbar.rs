//! Taskbars: centered icons, a labeled window list, or a dock with a top bar.

use crate::app::{Action, Luma};
use crate::paint::{self, Glyph};
use crate::style;
use eframe::egui::{self, Align, Color32, Layout, Rect, Response, Sense, pos2, vec2};
use luma_core::theme::{Alignment, BarStyle, Position};
use std::path::PathBuf;

/// Room kept for the buttons and clock at the end of a taskbar.
const TRAY_WIDTH: f32 = 190.0;
/// Space around the dock's plate.
pub const DOCK_MARGIN: f32 = 14.0;

/// The largest size, up to `ideal`, at which `count` buttons fit in `room`.
fn fit(room: f32, count: usize, gap: f32, ideal: f32) -> f32 {
    (room / count.max(1) as f32 - gap).clamp(20.0, ideal)
}

/// Something the taskbar can show: an app, or one of luma's own windows.
struct Item {
    name: String,
    icon: PathBuf,
    running: bool,
    active: bool,
    action: Action,
    pin: Option<PathBuf>,
    /// Off in shell mode, where a popup would not fit in the taskbar window.
    menu: bool,
}

fn app_items(luma: &Luma) -> Vec<Item> {
    let pinned = luma.config.pinned.iter().filter(|p| p.exists());
    let others = luma
        .running
        .iter()
        .filter(|p| !luma.config.pinned.contains(p));
    pinned
        .chain(others)
        .map(|path| Item {
            name: path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            icon: path.clone(),
            running: luma.running.contains(path),
            active: false,
            action: Action::Launch(path.clone()),
            pin: Some(path.clone()),
            menu: !luma.shell,
        })
        .collect()
}

fn window_items(luma: &Luma) -> Vec<Item> {
    // Ordered by creation, so buttons do not move when focus changes.
    let mut wins: Vec<_> = luma.wins.iter().collect();
    wins.sort_by_key(|w| w.id);
    wins.into_iter()
        .map(|w| Item {
            name: w.title(),
            icon: luma.window_icon(w),
            running: true,
            active: luma.focus == w.id && !w.minimized,
            action: Action::TaskbarClick(w.id),
            pin: None,
            menu: false,
        })
        .collect()
}

/// Everything the theme puts around the desktop, in one window.
pub fn show(luma: &mut Luma, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
    if luma.theme().taskbar.style == BarStyle::Dock {
        let top = menubar(luma, ui, actions);
        let bottom = dock(luma, ui, actions);
        luma.bars = vec![top, bottom];
    } else {
        bar(luma, ui, actions);
    }
}

/// Only the taskbar or dock, for the taskbar window of shell mode.
pub fn show_bar(luma: &mut Luma, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
    match luma.theme().taskbar.style {
        BarStyle::Dock => {
            dock(luma, ui, actions);
        }
        BarStyle::Icons | BarStyle::Labels => bar(luma, ui, actions),
    }
}

fn panel(position: Position, id: &'static str) -> egui::Panel {
    match position {
        Position::Top => egui::Panel::top(id),
        Position::Bottom => egui::Panel::bottom(id),
    }
}

/// A square button with an app icon and a mark when it is running.
fn icon_button(
    luma: &mut Luma,
    ui: &mut egui::Ui,
    item: &Item,
    side: f32,
    actions: &mut Vec<Action>,
) {
    let (rect, response) = ui.allocate_exact_size(vec2(side, side), Sense::click());
    let visuals = ui.visuals();
    let text = visuals.text_color();
    if item.active || response.hovered() {
        let fill = text.gamma_multiply(if item.active { 0.14 } else { 0.09 });
        ui.painter()
            .rect_filled(rect, visuals.widgets.hovered.corner_radius, fill);
    }
    if let Some(icon) = luma.icon(ui.ctx(), &item.icon) {
        let pressed = if response.is_pointer_button_down_on() {
            0.2
        } else {
            0.14
        };
        paint::image(ui.painter(), &icon, rect.shrink(side * pressed));
    }
    if item.running {
        let accent = style::color(luma.theme().colors.accent);
        let width = if item.active { side * 0.4 } else { 6.0 };
        let mark =
            Rect::from_center_size(pos2(rect.center().x, rect.bottom() - 2.0), vec2(width, 3.0));
        ui.painter().rect_filled(mark, 2.0, accent);
    }
    finish(response, item, actions);
}

fn finish(response: Response, item: &Item, actions: &mut Vec<Action>) {
    let response = response.on_hover_text(&item.name);
    if response.clicked() {
        actions.push(item.action.clone());
    }
    if let Some(path) = item.pin.as_ref().filter(|_| item.menu) {
        response.context_menu(|ui| {
            if ui.button("Pin or Unpin").clicked() {
                actions.push(Action::TogglePin(path.clone()));
            }
        });
    }
}

/// The button that opens the start menu.
fn start_button(
    luma: &Luma,
    ui: &mut egui::Ui,
    size: egui::Vec2,
    label: Option<&str>,
    actions: &mut Vec<Action>,
) {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let visuals = ui.visuals();
    if luma.menu.is_some() || response.hovered() {
        ui.painter().rect_filled(
            rect,
            visuals.widgets.hovered.corner_radius,
            visuals.text_color().gamma_multiply(0.1),
        );
    }
    let accent = style::color(luma.theme().colors.accent);
    match label {
        Some(label) => {
            paint::logo(
                ui.painter(),
                rect.left_center() + vec2(17.0, 0.0),
                9.0,
                accent,
            );
            paint::line(
                ui.painter(),
                rect.left_center() + vec2(32.0, 0.0),
                size.x - 36.0,
                label,
                14.0,
                visuals.text_color(),
            );
        }
        None => paint::logo(ui.painter(), rect.center(), size.y * 0.28, accent),
    }
    if response.on_hover_text("Apps (⌘K)").clicked() {
        actions.push(Action::ToggleMenu);
    }
}

fn clock(ui: &mut egui::Ui, two_lines: bool) {
    let now = jiff::ZonedDateTime::now();
    if two_lines {
        let height = ui.available_height();
        let (rect, _) = ui.allocate_exact_size(vec2(78.0, height), Sense::hover());
        let lines = [("%H:%M", -8.0), ("%d %b %Y", 8.0)];
        for (format, offset) in lines {
            ui.painter().text(
                rect.right_center() + vec2(0.0, offset),
                egui::Align2::RIGHT_CENTER,
                now.strftime(format).to_string(),
                egui::FontId::proportional(12.0),
                ui.visuals().text_color(),
            );
        }
    } else {
        ui.label(now.strftime("%a %d %b   %H:%M").to_string());
    }
}

/// A full-width taskbar.
fn bar(luma: &mut Luma, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
    let theme = luma.theme().clone();
    let height = theme.metrics.taskbar_height;
    let labels = theme.taskbar.style == BarStyle::Labels;
    let frame = egui::Frame::new()
        .fill(style::color(theme.colors.taskbar).gamma_multiply(0.95))
        .inner_margin(egui::Margin::symmetric(8, 0));
    let shown = panel(luma.taskbar_position(), "taskbar")
        .exact_size(height)
        .frame(frame)
        .show_separator_line(false)
        .show(ui, |ui| {
            let full = ui.max_rect();
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let width_id = egui::Id::unique("taskbar-items");
                if theme.taskbar.alignment == Alignment::Center {
                    let last: f32 = ui.data(|d| d.get_temp(width_id)).unwrap_or(0.0);
                    let left = full.center().x - last / 2.0 - ui.cursor().left();
                    ui.add_space(left.max(0.0));
                }
                let start = ui.cursor().left();
                let side = height - 8.0;
                if labels {
                    let label = theme.taskbar.menu_label.clone();
                    start_button(luma, ui, vec2(84.0, side - 4.0), Some(&label), actions);
                } else {
                    start_button(luma, ui, vec2(side, side), None, actions);
                }
                if labels {
                    // Launchers first, then one titled button per open thing.
                    let (launchers, running): (Vec<_>, Vec<_>) =
                        app_items(luma).into_iter().partition(|i| !i.running);
                    let pinned = |i: &Item| {
                        i.pin
                            .as_ref()
                            .is_some_and(|p| luma.config.pinned.contains(p))
                    };
                    let mut open = window_items(luma);
                    let (kept, others): (Vec<_>, Vec<_>) = running.into_iter().partition(pinned);
                    open.extend(others);
                    files_launcher(luma, ui, side - 4.0, actions);
                    for item in launchers.into_iter().chain(kept) {
                        icon_button(luma, ui, &item, side - 4.0, actions);
                    }
                    ui.separator();
                    // Titles narrow as the list grows, so the tray stays clear.
                    let room = full.right() - TRAY_WIDTH - ui.cursor().left();
                    let width = fit(room, open.len(), 4.0, 160.0);
                    for item in open {
                        label_button(luma, ui, &item, vec2(width, side - 6.0), actions);
                    }
                } else {
                    let items: Vec<_> = window_items(luma)
                        .into_iter()
                        .chain(app_items(luma))
                        .collect();
                    // Centered icons need the tray's width free on both sides.
                    let reserved = match theme.taskbar.alignment {
                        Alignment::Center => TRAY_WIDTH * 2.0,
                        Alignment::Start => TRAY_WIDTH + side,
                    };
                    let side = fit(full.width() - reserved, items.len() + 1, 4.0, side);
                    files_launcher(luma, ui, side, actions);
                    for item in items {
                        icon_button(luma, ui, &item, side, actions);
                    }
                }
                let width = ui.cursor().left() - start;
                ui.data_mut(|d| d.insert_temp(width_id, width));

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_space(4.0);
                    clock(ui, !labels);
                    if paint::glyph_button(ui, Glyph::Gear, true, "Personalize").clicked() {
                        actions.push(Action::Personalize);
                    }
                    if paint::glyph_button(ui, Glyph::Minimize, true, "Show desktop").clicked() {
                        actions.push(Action::ShowDesktop);
                    }
                });
            });
        });
    luma.bars = vec![shown.response.rect];
}

/// Opens a new Files window.
fn files_launcher(luma: &mut Luma, ui: &mut egui::Ui, side: f32, actions: &mut Vec<Action>) {
    let home = std::env::home_dir().unwrap_or_else(|| "/".into());
    let item = Item {
        name: "New Files window (⌘N)".into(),
        icon: home.clone(),
        running: false,
        active: false,
        action: Action::OpenFolder(home),
        pin: None,
        menu: false,
    };
    icon_button(luma, ui, &item, side, actions);
}

fn label_button(
    luma: &mut Luma,
    ui: &mut egui::Ui,
    item: &Item,
    size: egui::Vec2,
    actions: &mut Vec<Action>,
) {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let visuals = ui.visuals();
    let text = visuals.text_color();
    let strength = match (item.active, response.hovered()) {
        (true, _) => 0.15,
        (false, true) => 0.1,
        _ => 0.05,
    };
    ui.painter().rect_filled(
        rect,
        visuals.widgets.hovered.corner_radius,
        text.gamma_multiply(strength),
    );
    if item.active {
        let accent = style::color(luma.theme().colors.accent);
        let mark = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 2.0), rect.max);
        ui.painter().rect_filled(mark, 0.0, accent);
    }
    if let Some(icon) = luma.icon(ui.ctx(), &item.icon) {
        let at = Rect::from_center_size(rect.left_center() + vec2(17.0, 0.0), vec2(20.0, 20.0));
        paint::image(ui.painter(), &icon, at);
    }
    paint::line(
        ui.painter(),
        rect.left_center() + vec2(32.0, 0.0),
        rect.width() - 38.0,
        &item.name,
        13.0,
        text,
    );
    finish(response, item, actions);
}

fn glass(luma: &Luma) -> Color32 {
    style::color(luma.theme().colors.taskbar).gamma_multiply(0.82)
}

/// The dock style's bar along the top. Returns where it was drawn.
pub fn menubar(luma: &mut Luma, ui: &mut egui::Ui, actions: &mut Vec<Action>) -> Rect {
    let glass = glass(luma);
    let top = egui::Panel::top("menubar")
        .exact_size(30.0)
        .frame(
            egui::Frame::new()
                .fill(glass)
                .inner_margin(egui::Margin::symmetric(10, 0)),
        )
        .show_separator_line(false)
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                start_button(luma, ui, vec2(26.0, 24.0), None, actions);
                let title = luma
                    .wins
                    .iter()
                    .find(|w| w.id == luma.focus)
                    .map_or_else(|| "Desktop".to_owned(), |w| w.title());
                ui.strong(title);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    clock(ui, false);
                    if paint::glyph_button(ui, Glyph::Gear, true, "Personalize").clicked() {
                        actions.push(Action::Personalize);
                    }
                });
            });
        });
    top.response.rect
}

/// Room for every dock button, up to `max`.
pub fn dock_width(luma: &Luma, max: f32) -> f32 {
    let count = app_items(luma).len() + window_items(luma).len() + 2;
    let side = luma.theme().metrics.taskbar_height - 10.0;
    (count as f32 * (side + 4.0) + 28.0).min(max)
}

/// The floating dock. Returns where it was drawn.
fn dock(luma: &mut Luma, ui: &mut egui::Ui, actions: &mut Vec<Action>) -> Rect {
    let theme = luma.theme().clone();
    let glass = glass(luma);
    let height = theme.metrics.taskbar_height;
    let position = luma.taskbar_position();
    let shown = panel(position, "dock")
        .exact_size(height + DOCK_MARGIN)
        .frame(egui::Frame::new())
        .show_separator_line(false)
        .show(ui, |ui| {
            let full = ui.max_rect();
            let mut items = app_items(luma);
            items.extend(window_items(luma));
            let side = fit(full.width() - 32.0, items.len() + 2, 4.0, height - 10.0);
            let wanted = (items.len() + 2) as f32 * (side + 4.0) + 12.0;
            let width = wanted.min(full.width() - 16.0);
            let plate = Rect::from_center_size(full.center(), vec2(width, height));
            let radius = theme.metrics.corner_radius.saturating_mul(2);
            ui.painter()
                .add(style::shadow().as_shape(plate, egui::CornerRadius::same(radius)));
            ui.painter().rect_filled(plate, radius, glass);
            ui.painter().rect_stroke(
                plate,
                radius,
                style::hairline(&theme),
                egui::StrokeKind::Inside,
            );
            let inner = egui::UiBuilder::new()
                .max_rect(plate.shrink2(vec2(8.0, 5.0)))
                .layout(Layout::left_to_right(Align::Center));
            ui.scope_builder(inner, |ui| {
                ui.set_clip_rect(plate);
                ui.spacing_mut().item_spacing.x = 4.0;
                files_launcher(luma, ui, side, actions);
                start_button(luma, ui, vec2(side, side), None, actions);
                for item in items {
                    icon_button(luma, ui, &item, side, actions);
                }
            });
        });
    shown.response.rect
}
