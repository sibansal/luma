//! The start menu, in the three layouts a theme can choose.

use crate::app::{Action, Luma};
use crate::paint::{self, Glyph, Tile};
use crate::style;
use eframe::egui::{self, Align, Align2, Color32, Layout, Rect, Sense, UiBuilder, pos2, vec2};
use luma_core::apps::{App, Category};
use luma_core::search;
use luma_core::theme::{Alignment, MenuStyle, Position};
use std::path::PathBuf;

#[derive(Default)]
pub struct Menu {
    pub query: String,
    category: Option<Category>,
    focused: bool,
    /// Used in shell mode, where the menu is its own window.
    pub raised: bool,
    pub was_active: bool,
}

/// The size of a popup layout. The grid fills the screen instead.
pub fn size(style: MenuStyle) -> egui::Vec2 {
    match style {
        MenuStyle::Windows => vec2(620.0, 660.0),
        MenuStyle::Cinnamon => vec2(640.0, 520.0),
        MenuStyle::Grid => egui::Vec2::INFINITY,
    }
}

pub fn show(luma: &mut Luma, ctx: &egui::Context, actions: &mut Vec<Action>) {
    let Some(mut menu) = luma.menu.take() else {
        return;
    };
    let style = luma.theme().menu;
    match style {
        MenuStyle::Windows => popup(luma, ctx, &mut menu, size(style), windows, actions),
        MenuStyle::Cinnamon => popup(luma, ctx, &mut menu, size(style), cinnamon, actions),
        MenuStyle::Grid => grid(luma, ctx, &mut menu, actions),
    }
    luma.menu = Some(menu);
}

type Body = fn(&mut Luma, &mut egui::Ui, &mut Menu, &mut Vec<Action>);

/// A panel attached to the taskbar.
fn popup(
    luma: &mut Luma,
    ctx: &egui::Context,
    menu: &mut Menu,
    size: egui::Vec2,
    body: Body,
    actions: &mut Vec<Action>,
) {
    let theme = luma.theme().clone();
    let work = luma.work.shrink(10.0);
    let size = size.min(work.size());
    let x = match theme.taskbar.alignment {
        Alignment::Center => work.center().x - size.x / 2.0,
        Alignment::Start => work.left(),
    };
    let y = match luma.taskbar_position() {
        Position::Top => work.top(),
        Position::Bottom => work.bottom() - size.y,
    };
    let rect = Rect::from_min_size(pos2(x, y), size);
    egui::Area::new(egui::Id::unique("start-menu"))
        .order(egui::Order::Foreground)
        .fixed_pos(rect.min)
        .constrain(false)
        .fade_in(false)
        .show(ctx, |ui| {
            ui.allocate_rect(rect, Sense::click());
            let radius = theme.metrics.corner_radius.saturating_add(4);
            ui.painter()
                .add(style::shadow().as_shape(rect, egui::CornerRadius::same(radius)));
            ui.painter()
                .rect_filled(rect, radius, style::color(theme.colors.panel));
            ui.painter().rect_stroke(
                rect,
                radius,
                style::hairline(&theme),
                egui::StrokeKind::Inside,
            );
            ui.scope_builder(UiBuilder::new().max_rect(rect.shrink(18.0)), |ui| {
                ui.set_clip_rect(rect);
                body(luma, ui, menu, actions);
            });
        });
}

/// The search box. Returns true when Return was pressed in it.
fn search_box(ui: &mut egui::Ui, menu: &mut Menu, width: f32) -> bool {
    let field = ui.add(
        egui::TextEdit::singleline(&mut menu.query)
            .hint_text("Search apps")
            .margin(vec2(14.0, 9.0))
            .desired_width(width),
    );
    if !menu.focused {
        field.request_focus();
        menu.focused = true;
    }
    field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))
}

/// Apps matching the query, or all of them in `category` when it is empty.
fn matches(luma: &Luma, menu: &Menu) -> Vec<App> {
    search::rank(&menu.query, luma.apps.iter().map(|a| a.name.as_str()))
        .into_iter()
        .map(|i| &luma.apps[i])
        .filter(|a| !menu.query.is_empty() || menu.category.is_none_or(|c| a.category == c))
        .cloned()
        .collect()
}

fn app_menu(luma: &Luma, response: &egui::Response, path: &PathBuf, actions: &mut Vec<Action>) {
    let pinned = luma.config.pinned.contains(path);
    response.context_menu(|ui| {
        let label = if pinned {
            "Unpin from Taskbar"
        } else {
            "Pin to Taskbar"
        };
        if ui.button(label).clicked() {
            actions.push(Action::TogglePin(path.clone()));
        }
    });
}

fn app_row(luma: &mut Luma, ui: &mut egui::Ui, app: &App, actions: &mut Vec<Action>) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
    if response.hovered() {
        let hovered = &ui.visuals().widgets.hovered;
        ui.painter()
            .rect_filled(rect, hovered.corner_radius, hovered.weak_bg_fill);
    }
    if ui.is_rect_visible(rect) {
        if let Some(icon) = luma.icon(ui.ctx(), &app.path) {
            let at = Rect::from_center_size(rect.left_center() + vec2(20.0, 0.0), vec2(24.0, 24.0));
            paint::image(ui.painter(), &icon, at);
        }
        paint::line(
            ui.painter(),
            rect.left_center() + vec2(42.0, 0.0),
            rect.width() - 50.0,
            &app.name,
            14.0,
            ui.visuals().text_color(),
        );
    }
    if response.clicked() {
        actions.push(Action::Launch(app.path.clone()));
    }
    app_menu(luma, &response, &app.path, actions);
}

fn app_list(luma: &mut Luma, ui: &mut egui::Ui, apps: &[App], actions: &mut Vec<Action>) {
    ui.spacing_mut().item_spacing.y = 1.0;
    egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            if apps.is_empty() {
                ui.weak("No apps found");
            }
            for app in apps {
                app_row(luma, ui, app, actions);
            }
        });
}

/// How a launcher tile is drawn.
#[derive(Clone, Copy)]
struct TileStyle {
    size: egui::Vec2,
    icon_side: f32,
    on_wallpaper: bool,
}

fn app_tile(
    luma: &mut Luma,
    ui: &mut egui::Ui,
    path: &PathBuf,
    name: &str,
    style: TileStyle,
    actions: &mut Vec<Action>,
) {
    let (rect, response) = ui.allocate_exact_size(style.size, Sense::click());
    if ui.is_rect_visible(rect) {
        let icon = luma.icon(ui.ctx(), path);
        Tile {
            icon: icon.as_ref(),
            label: name,
            icon_side: style.icon_side,
            selected: false,
            on_wallpaper: style.on_wallpaper,
        }
        .show(ui, rect, &response);
    }
    if response.clicked() {
        actions.push(Action::Launch(path.clone()));
    }
    app_menu(luma, &response, path, actions);
}

fn name_of(path: &std::path::Path) -> String {
    path.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// Windows layout: search, pinned apps, every app, then the user bar.
fn windows(luma: &mut Luma, ui: &mut egui::Ui, menu: &mut Menu, actions: &mut Vec<Action>) {
    let all = ui.max_rect();
    let submitted = search_box(ui, menu, ui.available_width());
    ui.add_space(8.0);
    let footer = Rect::from_min_max(pos2(all.left(), all.bottom() - 40.0), all.max);
    let body = Rect::from_min_max(ui.cursor().min, pos2(all.right(), footer.top() - 8.0));

    let found = matches(luma, menu);
    if submitted && let Some(first) = found.first() {
        actions.push(Action::Launch(first.path.clone()));
    }
    ui.scope_builder(UiBuilder::new().max_rect(body), |ui| {
        ui.set_clip_rect(body);
        if menu.query.is_empty() {
            ui.strong("Pinned");
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(2.0, 2.0);
                for path in luma.config.pinned.clone() {
                    if path.exists() {
                        let name = name_of(&path);
                        let style = TileStyle {
                            size: vec2(92.0, 86.0),
                            icon_side: 36.0,
                            on_wallpaper: false,
                        };
                        app_tile(luma, ui, &path, &name, style, actions);
                    }
                }
            });
            ui.add_space(6.0);
            ui.strong("All apps");
        } else {
            ui.strong("Results");
        }
        app_list(luma, ui, &found, actions);
    });

    ui.painter().hline(
        all.x_range(),
        footer.top() - 4.0,
        style::hairline(luma.theme()),
    );
    ui.scope_builder(UiBuilder::new().max_rect(footer), |ui| {
        ui.horizontal_centered(|ui| {
            let user = std::env::var("USER").unwrap_or_else(|_| "User".into());
            let (rect, _) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::hover());
            paint::logo(
                ui.painter(),
                rect.center(),
                14.0,
                style::color(luma.theme().colors.accent),
            );
            ui.label(user);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                power_buttons(ui, actions);
            });
        });
    });
}

fn power_buttons(ui: &mut egui::Ui, actions: &mut Vec<Action>) {
    if paint::glyph_button(ui, Glyph::Power, true, "Quit luma").clicked() {
        actions.push(Action::Quit);
    }
    if paint::glyph_button(ui, Glyph::Sleep, true, "Sleep").clicked() {
        actions.push(Action::Sleep);
    }
    if paint::glyph_button(ui, Glyph::Gear, true, "Personalize").clicked() {
        actions.push(Action::Personalize);
    }
}

/// Cinnamon layout: favorites rail, categories, then apps under the search.
fn cinnamon(luma: &mut Luma, ui: &mut egui::Ui, menu: &mut Menu, actions: &mut Vec<Action>) {
    let all = ui.max_rect();
    let rail = Rect::from_min_size(all.min, vec2(46.0, all.height()));
    let categories = Rect::from_min_size(
        rail.right_top() + vec2(12.0, 0.0),
        vec2(150.0, all.height()),
    );
    let main = Rect::from_min_max(categories.right_top() + vec2(12.0, 0.0), all.max);

    ui.painter().rect_filled(
        rail,
        style::radius(luma.theme()),
        style::color(luma.theme().colors.taskbar),
    );
    ui.scope_builder(
        UiBuilder::new().max_rect(rail.shrink2(vec2(0.0, 8.0))),
        |ui| {
            ui.vertical_centered(|ui| {
                for path in luma.config.pinned.clone().into_iter().take(7) {
                    if !path.exists() {
                        continue;
                    }
                    let (rect, response) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::click());
                    if let Some(icon) = luma.icon(ui.ctx(), &path) {
                        let grow = if response.hovered() { 0.0 } else { 3.0 };
                        paint::image(ui.painter(), &icon, rect.shrink(grow));
                    }
                    if response.clicked() {
                        actions.push(Action::Launch(path.clone()));
                    }
                    response.on_hover_text(name_of(&path));
                }
                ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                    power_buttons(ui, actions);
                });
            });
        },
    );

    let present: Vec<Category> = Category::ALL
        .into_iter()
        .filter(|c| luma.apps.iter().any(|a| a.category == *c))
        .collect();
    ui.scope_builder(UiBuilder::new().max_rect(categories), |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        let entries = std::iter::once((None, "All Applications"))
            .chain(present.iter().map(|c| (Some(*c), c.label())));
        for (value, label) in entries {
            let button = egui::Button::selectable(menu.category == value, label)
                .right_text("")
                .min_size(vec2(categories.width(), 30.0));
            let response = ui.add(button);
            // As in Cinnamon, pointing at a category is enough.
            if response.hovered() || response.clicked() {
                menu.category = value;
            }
        }
    });

    ui.scope_builder(UiBuilder::new().max_rect(main), |ui| {
        ui.set_clip_rect(main);
        let submitted = search_box(ui, menu, ui.available_width());
        ui.add_space(6.0);
        let found = matches(luma, menu);
        if submitted && let Some(first) = found.first() {
            actions.push(Action::Launch(first.path.clone()));
        }
        app_list(luma, ui, &found, actions);
    });
}

/// Full-screen grid over a dimmed desktop.
fn grid(luma: &mut Luma, ctx: &egui::Context, menu: &mut Menu, actions: &mut Vec<Action>) {
    let rect = luma.work;
    egui::Area::new(egui::Id::unique("start-menu"))
        .order(egui::Order::Foreground)
        .fixed_pos(rect.min)
        .constrain(false)
        .fade_in(false)
        .show(ctx, |ui| {
            if ui.allocate_rect(rect, Sense::click()).clicked() {
                actions.push(Action::CloseMenu);
            }
            // The wallpaper again, so windows and desktop icons are hidden.
            paint::image_cover(
                ui.painter(),
                &luma.wallpaper(ui.ctx()),
                rect,
                egui::CornerRadius::ZERO,
            );
            ui.painter()
                .rect_filled(rect, 0.0, Color32::from_black_alpha(150));
            ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
                ui.set_clip_rect(rect);
                // Text sits on a dark veil in every theme.
                ui.visuals_mut().override_text_color = Some(Color32::WHITE);
                ui.visuals_mut().extreme_bg_color = Color32::from_white_alpha(36);
                ui.add_space(28.0);
                let submitted = ui.vertical_centered(|ui| search_box(ui, menu, 380.0)).inner;
                ui.add_space(24.0);
                let found = matches(luma, menu);
                if submitted && let Some(first) = found.first() {
                    actions.push(Action::Launch(first.path.clone()));
                }
                grid_tiles(luma, ui, &found, actions);
                let corner = Align2::RIGHT_TOP
                    .anchor_size(rect.right_top() + vec2(-16.0, 16.0), vec2(100.0, 28.0));
                ui.scope_builder(UiBuilder::new().max_rect(corner), |ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        power_buttons(ui, actions);
                    });
                });
            });
        });
}

fn grid_tiles(luma: &mut Luma, ui: &mut egui::Ui, apps: &[App], actions: &mut Vec<Action>) {
    const TILE: egui::Vec2 = vec2(132.0, 122.0);
    let columns = ((ui.available_width() - 80.0) / TILE.x).clamp(1.0, 9.0) as usize;
    egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            let margin = (ui.available_width() - columns as f32 * TILE.x) / 2.0;
            ui.spacing_mut().item_spacing = vec2(0.0, 6.0);
            for row in apps.chunks(columns) {
                ui.horizontal(|ui| {
                    ui.add_space(margin);
                    for app in row {
                        let style = TileStyle {
                            size: TILE,
                            icon_side: 68.0,
                            on_wallpaper: true,
                        };
                        app_tile(luma, ui, &app.path, &app.name, style, actions);
                    }
                });
            }
        });
}
