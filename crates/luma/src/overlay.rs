//! Shell mode: the taskbar and start menu are windows of their own, above all
//! apps, while the desktop window stays behind them.

use crate::app::{Action, Luma};
use crate::{menu, taskbar};
use eframe::egui::{self, Rect, ViewportBuilder, ViewportId, pos2, vec2};
use luma_core::theme::{Alignment, BarStyle, MenuStyle, Position};

pub const DESKTOP_TITLE: &str = "luma";
const TASKBAR_TITLE: &str = "luma taskbar";
const MENU_TITLE: &str = "luma menu";

pub fn arrange() {
    luma_platform::arrange_shell(DESKTOP_TITLE, &[TASKBAR_TITLE, MENU_TITLE]);
}

/// Height the taskbar takes from the desktop.
pub fn bar_height(luma: &Luma) -> f32 {
    let height = luma.theme().metrics.taskbar_height;
    match luma.theme().taskbar.style {
        BarStyle::Dock => height + taskbar::DOCK_MARGIN,
        BarStyle::Icons | BarStyle::Labels => height,
    }
}

fn overlay(title: &str, rect: Rect) -> ViewportBuilder {
    ViewportBuilder::default()
        .with_title(title)
        .with_decorations(false)
        .with_resizable(false)
        .with_has_shadow(false)
        .with_transparent(true)
        .with_window_level(egui::WindowLevel::AlwaysOnTop)
        .with_position(rect.min)
        .with_inner_size(rect.size())
}

/// Where the taskbar window goes, in screen points.
fn bar_rect(luma: &Luma, screen: luma_platform::Screen) -> Rect {
    let height = bar_height(luma);
    let width = match luma.theme().taskbar.style {
        BarStyle::Dock => taskbar::dock_width(luma, screen.width),
        BarStyle::Icons | BarStyle::Labels => screen.width,
    };
    let y = match luma.taskbar_position() {
        // Below the menu bar, which macOS shows while another app is active.
        Position::Top => screen.menu_bar,
        Position::Bottom => screen.height - height,
    };
    Rect::from_min_size(pos2((screen.width - width) / 2.0, y), vec2(width, height))
}

fn menu_rect(luma: &Luma, screen: luma_platform::Screen) -> Rect {
    let bar = bar_rect(luma, screen);
    let top = match luma.taskbar_position() {
        Position::Top => bar.bottom(),
        Position::Bottom => screen.menu_bar,
    };
    let free = Rect::from_min_size(
        pos2(0.0, top),
        vec2(screen.width, screen.height - bar.height() - screen.menu_bar),
    );
    let style = luma.theme().menu;
    if style == MenuStyle::Grid {
        return free;
    }
    let size = (menu::size(style) + vec2(20.0, 20.0)).min(free.size());
    let x = match luma.theme().taskbar.alignment {
        Alignment::Center => free.center().x - size.x / 2.0,
        Alignment::Start => free.left(),
    };
    let y = match luma.taskbar_position() {
        Position::Top => free.top(),
        Position::Bottom => free.bottom() - size.y,
    };
    Rect::from_min_size(pos2(x, y), size)
}

pub fn show(luma: &mut Luma, ctx: &egui::Context, actions: &mut Vec<Action>) {
    let Some(screen) = luma_platform::screen() else {
        return;
    };
    let bar = overlay(TASKBAR_TITLE, bar_rect(luma, screen));
    ctx.show_viewport_immediate(ViewportId::from_hash_of(TASKBAR_TITLE), bar, |ui, _| {
        // A tooltip would be cut off by a window only as tall as the bar.
        ui.style_mut().interaction.tooltip_delay = f32::MAX;
        taskbar::show_bar(luma, ui, actions);
    });

    if luma.menu.is_none() {
        return;
    }
    let rect = menu_rect(luma, screen);
    let builder = overlay(MENU_TITLE, rect);
    ctx.show_viewport_immediate(ViewportId::from_hash_of(MENU_TITLE), builder, |ui, _| {
        let ctx = ui.ctx().clone();
        // The menu lays itself out inside `work`, here its own window.
        let desktop = std::mem::replace(&mut luma.work, ui.max_rect());
        menu::show(luma, &ctx, actions);
        luma.work = desktop;
        keys_and_focus(luma, &ctx, actions);
    });
}

/// Keeps the menu window typing-ready, and closes it on Escape or when the user
/// moves to another app.
fn keys_and_focus(luma: &mut Luma, ctx: &egui::Context, actions: &mut Vec<Action>) {
    let Some(menu) = &mut luma.menu else {
        return;
    };
    if !std::mem::replace(&mut menu.raised, true) {
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }
    let active = luma_platform::is_active();
    menu.was_active |= active;
    let left = menu.was_active && !active;
    let dismissed = ctx.input_mut(|i| {
        i.key_pressed(egui::Key::Escape) || i.consume_key(egui::Modifiers::COMMAND, egui::Key::K)
    });
    if left || dismissed {
        actions.push(Action::CloseMenu);
    }
}
