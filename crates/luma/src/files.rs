//! The contents of a Files window, and the context menus shared with the desktop.

use crate::app::{Action, DESKTOP, Luma};
use crate::paint::{self, Glyph};
use crate::pane::{Pane, folder_title};
use crate::style;
use eframe::egui::{self, Align, Layout, Rect, Sense, UiBuilder, pos2, vec2};
use luma_core::entry::Entry;
use luma_core::search;
use std::path::{Path, PathBuf};

const ROW_HEIGHT: f32 = 30.0;
const TOOLBAR_HEIGHT: f32 = 46.0;
const STATUS_HEIGHT: f32 = 26.0;
const SIDEBAR_WIDTH: f32 = 176.0;
const DATE_WIDTH: f32 = 150.0;
const SIZE_WIDTH: f32 = 90.0;

pub fn show(
    luma: &mut Luma,
    ui: &mut egui::Ui,
    id: u64,
    pane: &mut Pane,
    actions: &mut Vec<Action>,
) {
    let body = ui.max_rect();
    let theme = luma.theme().clone();
    let toolbar_rect = Rect::from_min_size(body.min, vec2(body.width(), TOOLBAR_HEIGHT));
    let status = Rect::from_min_max(pos2(body.left(), body.bottom() - STATUS_HEIGHT), body.max);
    let side = if body.width() > 560.0 {
        SIDEBAR_WIDTH
    } else {
        0.0
    };
    let sidebar_rect = Rect::from_min_max(
        toolbar_rect.left_bottom(),
        pos2(body.left() + side, status.top()),
    );
    let content = Rect::from_min_max(
        pos2(sidebar_rect.right(), toolbar_rect.bottom()),
        pos2(body.right(), status.top()),
    );

    let shown = search::rank(&pane.filter, pane.entries.iter().map(|e| e.name.as_str()));
    // A shortcut must never act on an item the filter has hidden.
    if let Some(selected) = &pane.selected
        && !shown.iter().any(|&i| &pane.entries[i].path == selected)
    {
        pane.selected = None;
    }

    ui.scope_builder(
        UiBuilder::new().max_rect(toolbar_rect.shrink2(vec2(8.0, 9.0))),
        |ui| toolbar(ui, id, pane, actions),
    );
    if side > 0.0 {
        ui.painter()
            .rect_filled(sidebar_rect, 0.0, style::color(theme.colors.panel));
        ui.scope_builder(UiBuilder::new().max_rect(sidebar_rect.shrink(8.0)), |ui| {
            sidebar(luma, ui, id, &pane.dir, actions)
        });
    }
    ui.scope_builder(
        UiBuilder::new().max_rect(content.shrink2(vec2(8.0, 0.0))),
        |ui| {
            ui.set_clip_rect(content);
            list(luma, ui, id, pane, &shown, actions)
        },
    );

    ui.painter().hline(
        body.x_range(),
        toolbar_rect.bottom() - 0.5,
        style::hairline(&theme),
    );
    ui.painter()
        .hline(body.x_range(), status.top() + 0.5, style::hairline(&theme));
    let summary = match shown.len() {
        1 => "1 item".to_owned(),
        n => format!("{n} items"),
    };
    let summary = if luma.busy() {
        format!("{summary}  ·  Working…")
    } else {
        summary
    };
    ui.painter().text(
        status.left_center() + vec2(12.0, 0.0),
        egui::Align2::LEFT_CENTER,
        summary,
        egui::FontId::proportional(12.0),
        ui.visuals().weak_text_color(),
    );
}

fn toolbar(ui: &mut egui::Ui, id: u64, pane: &mut Pane, actions: &mut Vec<Action>) {
    ui.horizontal_centered(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        if paint::glyph_button(ui, Glyph::Back, pane.can_go_back(), "Back (⌘[)").clicked() {
            actions.push(Action::Back(id));
        }
        if paint::glyph_button(ui, Glyph::Forward, pane.can_go_forward(), "Forward (⌘])").clicked()
        {
            actions.push(Action::Forward(id));
        }
        let has_parent = pane.dir.parent().is_some();
        if paint::glyph_button(ui, Glyph::Up, has_parent, "Enclosing folder (⌘↑)").clicked() {
            actions.push(Action::Up(id));
        }
        ui.add_space(8.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let width = (ui.available_width() * 0.3).clamp(90.0, 200.0);
            ui.add(
                egui::TextEdit::singleline(&mut pane.filter)
                    .hint_text("Search this folder")
                    .margin(vec2(8.0, 5.0))
                    .desired_width(width),
            );
            ui.add_space(8.0);
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.set_clip_rect(ui.max_rect().intersect(ui.clip_rect()));
                breadcrumbs(ui, id, &pane.dir, actions);
            });
        });
    });
}

fn breadcrumbs(ui: &mut egui::Ui, id: u64, dir: &Path, actions: &mut Vec<Action>) {
    let mut parts: Vec<&Path> = dir.ancestors().collect();
    parts.reverse();
    // Deep paths keep only their last few folders.
    let skip = parts.len().saturating_sub(3);
    for (i, part) in parts.into_iter().skip(skip).enumerate() {
        if i > 0 {
            ui.weak("›");
        } else if skip > 0 {
            ui.weak("…  ›");
        }
        if ui
            .add(egui::Button::new(folder_title(part)).frame_when_inactive(false))
            .clicked()
        {
            actions.push(Action::Go(id, part.to_owned()));
        }
    }
}

fn places() -> Vec<(&'static str, PathBuf)> {
    let home = std::env::home_dir().unwrap_or_else(|| "/".into());
    let mut places = vec![("Home", home.clone())];
    for name in [
        "Desktop",
        "Documents",
        "Downloads",
        "Pictures",
        "Music",
        "Movies",
    ] {
        places.push((name, home.join(name)));
    }
    places.push(("Applications", PathBuf::from("/Applications")));
    places.push(("Computer", PathBuf::from("/")));
    places.push(("Volumes", PathBuf::from("/Volumes")));
    places
}

fn sidebar(luma: &mut Luma, ui: &mut egui::Ui, id: u64, dir: &Path, actions: &mut Vec<Action>) {
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        for (label, path) in places() {
            if !path.is_dir() {
                continue;
            }
            let (rect, response) =
                ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::click());
            highlight(ui, rect, &response, path == dir);
            if let Some(icon) = luma.icon(ui.ctx(), &path) {
                let at =
                    Rect::from_center_size(rect.left_center() + vec2(17.0, 0.0), vec2(18.0, 18.0));
                paint::image(ui.painter(), &icon, at);
            }
            paint::line(
                ui.painter(),
                rect.left_center() + vec2(34.0, 0.0),
                rect.width() - 40.0,
                label,
                13.5,
                ui.visuals().text_color(),
            );
            if response.clicked() {
                actions.push(Action::Go(id, path));
            }
        }
    });
}

fn highlight(ui: &egui::Ui, rect: Rect, response: &egui::Response, selected: bool) {
    let visuals = ui.visuals();
    let radius = visuals.widgets.inactive.corner_radius;
    if selected {
        ui.painter()
            .rect_filled(rect, radius, visuals.selection.bg_fill);
    } else if response.hovered() {
        ui.painter()
            .rect_filled(rect, radius, visuals.widgets.hovered.weak_bg_fill);
    }
}

fn list(
    luma: &mut Luma,
    ui: &mut egui::Ui,
    id: u64,
    pane: &mut Pane,
    shown: &[usize],
    actions: &mut Vec<Action>,
) {
    // Empty space: click clears the selection, right click acts on the folder.
    let background = ui.interact(
        ui.max_rect(),
        egui::Id::unique(("list", id)),
        Sense::click(),
    );
    if background.clicked() {
        pane.selected = None;
    }
    background.context_menu(|ui| folder_menu(luma, ui, id, actions));

    let wide = ui.available_width() > 420.0;
    let (header, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
    let weak = ui.visuals().weak_text_color();
    let columns = [
        ("Name", header.left() + 36.0, true),
        (
            "Date modified",
            header.right() - SIZE_WIDTH - DATE_WIDTH,
            wide,
        ),
        ("Size", header.right() - SIZE_WIDTH, wide),
    ];
    for (label, x, visible) in columns {
        if visible {
            paint::line(
                ui.painter(),
                pos2(x, header.center().y),
                140.0,
                label,
                12.0,
                weak,
            );
        }
    }
    if shown.is_empty() {
        ui.vertical_centered(|ui| {
            ui.add_space(24.0);
            ui.weak("Nothing to show");
        });
    }
    ui.spacing_mut().item_spacing.y = 0.0;
    // Only visible rows are drawn, so large folders stay fast.
    egui::ScrollArea::vertical()
        .id_salt(("rows", id))
        .auto_shrink(false)
        .show_rows(ui, ROW_HEIGHT, shown.len(), |ui, rows| {
            for &index in &shown[rows] {
                let entry = pane.entries[index].clone();
                row(luma, ui, id, pane, &entry, wide, actions);
            }
        });
}

fn row(
    luma: &mut Luma,
    ui: &mut egui::Ui,
    id: u64,
    pane: &mut Pane,
    entry: &Entry,
    wide: bool,
    actions: &mut Vec<Action>,
) {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::click());
    highlight(
        ui,
        rect,
        &response,
        pane.selected.as_ref() == Some(&entry.path),
    );

    if let Some(icon) = luma.icon(ui.ctx(), &entry.path) {
        let at = Rect::from_center_size(rect.left_center() + vec2(18.0, 0.0), vec2(20.0, 20.0));
        paint::image(ui.painter(), &icon, at);
    }

    let meta = if wide { SIZE_WIDTH + DATE_WIDTH } else { 0.0 };
    let name_rect = Rect::from_min_max(
        pos2(rect.left() + 36.0, rect.top()),
        pos2(rect.right() - meta - 8.0, rect.bottom()),
    );
    if pane.rename.as_ref().is_some_and(|r| r.path == entry.path) {
        rename_field(ui, id, pane, name_rect.shrink2(vec2(0.0, 3.0)), actions);
        return;
    }
    let text = ui.visuals().text_color();
    paint::line(
        ui.painter(),
        name_rect.left_center(),
        name_rect.width(),
        &entry.name,
        13.5,
        text,
    );
    if wide {
        let weak = ui.visuals().weak_text_color();
        let size = if entry.is_dir {
            "—".to_owned()
        } else {
            human_size(entry.size)
        };
        for (value, x) in [
            (modified(entry), rect.right() - SIZE_WIDTH - DATE_WIDTH),
            (size, rect.right() - SIZE_WIDTH),
        ] {
            paint::line(
                ui.painter(),
                pos2(x, rect.center().y),
                140.0,
                &value,
                12.5,
                weak,
            );
        }
    }

    if response.clicked() || response.secondary_clicked() {
        pane.selected = Some(entry.path.clone());
    }
    if response.double_clicked() {
        actions.push(Action::Open(id, entry.path.clone()));
    }
    response.context_menu(|ui| item_menu(luma, ui, id, entry, actions));
}

/// The inline name editor used by rows and desktop icons.
pub fn rename_field(
    ui: &mut egui::Ui,
    id: u64,
    pane: &mut Pane,
    rect: Rect,
    actions: &mut Vec<Action>,
) {
    let Some(rename) = pane.rename.as_mut() else {
        return;
    };
    let edit = ui.put(
        rect,
        egui::TextEdit::singleline(&mut rename.name).desired_width(rect.width()),
    );
    if rename.focus {
        edit.request_focus();
        select_stem(ui.ctx(), edit.id, &rename.path, &rename.name);
        rename.focus = false;
    } else if edit.lost_focus() {
        // Return or clicking away commits; Escape cancels.
        let cancel = ui.input(|i| i.key_pressed(egui::Key::Escape));
        actions.push(if cancel {
            Action::CancelRename(id)
        } else {
            Action::CommitRename(id)
        });
    }
}

/// Selects the name without its extension, so typing replaces only that.
fn select_stem(ctx: &egui::Context, id: egui::Id, path: &Path, name: &str) {
    use egui::text::{CCursor, CCursorRange};

    let stem = match name.rfind('.') {
        Some(dot) if dot > 0 && !path.is_dir() => &name[..dot],
        _ => name,
    };
    let mut state = egui::TextEdit::load_state(ctx, id).unwrap_or_default();
    state.cursor.set_char_range(Some(CCursorRange::two(
        CCursor::new(0),
        CCursor::new(stem.chars().count()),
    )));
    state.store(ctx, id);
}

pub fn folder_menu(luma: &Luma, ui: &mut egui::Ui, id: u64, actions: &mut Vec<Action>) {
    ui.set_min_width(180.0);
    if ui.button("New Folder").clicked() {
        actions.push(Action::NewFolder(id));
    }
    if ui
        .add_enabled(luma.clipboard.is_some(), egui::Button::new("Paste"))
        .clicked()
    {
        actions.push(Action::Paste(id));
    }
    if ui.button("Refresh").clicked() {
        actions.push(Action::Refresh);
    }
    let hidden = if luma.config.show_hidden {
        "Hide Hidden Files"
    } else {
        "Show Hidden Files"
    };
    if ui.button(hidden).clicked() {
        actions.push(Action::ToggleHidden);
    }
    if id == DESKTOP {
        ui.separator();
        if ui.button("Personalize…").clicked() {
            actions.push(Action::Personalize);
        }
    }
}

pub fn item_menu(
    luma: &Luma,
    ui: &mut egui::Ui,
    id: u64,
    entry: &Entry,
    actions: &mut Vec<Action>,
) {
    ui.set_min_width(180.0);
    let path = || entry.path.clone();
    if ui.button("Open").clicked() {
        actions.push(Action::Open(id, path()));
    }
    if entry.is_app() {
        if ui.button("Show Package Contents").clicked() {
            actions.push(Action::OpenFolder(path()));
        }
        let pinned = luma.config.pinned.contains(&entry.path);
        let label = if pinned {
            "Unpin from Taskbar"
        } else {
            "Pin to Taskbar"
        };
        if ui.button(label).clicked() {
            actions.push(Action::TogglePin(path()));
        }
    }
    if is_image(&entry.path) && ui.button("Set as Wallpaper").clicked() {
        actions.push(Action::SetWallpaper(path().to_string_lossy().into_owned()));
    }
    ui.separator();
    if ui.button("Copy").clicked() {
        actions.push(Action::Copy(path()));
    }
    if ui.button("Cut").clicked() {
        actions.push(Action::Cut(path()));
    }
    if ui.button("Rename").clicked() {
        actions.push(Action::StartRename(id, path()));
    }
    ui.separator();
    if ui.button("Move to Trash").clicked() {
        actions.push(Action::Trash(path()));
    }
}

fn is_image(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
        [
            "jpg", "jpeg", "png", "heic", "tif", "tiff", "gif", "webp", "bmp",
        ]
        .contains(&e.to_ascii_lowercase().as_str())
    })
}

fn modified(entry: &Entry) -> String {
    entry
        .modified
        .and_then(|t| jiff::Timestamp::try_from(t).ok())
        .map(|t| {
            t.to_zoned_datetime(jiff::tz::TimeZone::system())
                .strftime("%d %b %Y, %H:%M")
                .to_string()
        })
        .unwrap_or_default()
}

fn human_size(bytes: u64) -> String {
    // Decimal units, as Finder shows them.
    let mut value = bytes as f64;
    for unit in ["B", "KB", "MB", "GB"] {
        if value < 1000.0 {
            return if unit == "B" {
                format!("{bytes} B")
            } else {
                format!("{value:.1} {unit}")
            };
        }
        value /= 1000.0;
    }
    format!("{value:.1} TB")
}
