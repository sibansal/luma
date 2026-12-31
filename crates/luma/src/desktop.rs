//! The desktop: icons for `~/Desktop` on top of the wallpaper.

use crate::app::{Action, DESKTOP, Luma};
use crate::files;
use crate::paint::Tile;
use crate::pane::Pane;
use eframe::egui::{self, Rect, Sense, pos2, vec2};
use std::path::PathBuf;

const CELL: egui::Vec2 = vec2(96.0, 100.0);

pub fn show(luma: &mut Luma, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
    // Taken out so drawing can borrow the rest of the state.
    let mut pane = std::mem::take(&mut luma.desktop);
    icons(luma, ui, &mut pane, actions);
    luma.desktop = pane;
}

fn icons(luma: &mut Luma, ui: &mut egui::Ui, pane: &mut Pane, actions: &mut Vec<Action>) {
    let area = luma.work.shrink(12.0);
    let background = ui.interact(luma.work, egui::Id::unique("desktop"), Sense::click());
    if background.clicked() {
        pane.selected = None;
    }
    background.context_menu(|ui| files::folder_menu(luma, ui, DESKTOP, actions));
    if !luma.config.desktop_icons {
        return;
    }

    let rows = ((area.height() / CELL.y) as usize).max(1);
    let slot = |i: usize| {
        let at = pos2((i / rows) as f32 * CELL.x, (i % rows) as f32 * CELL.y);
        Rect::from_min_size(area.min + at.to_vec2(), CELL).shrink(3.0)
    };

    // Two fixed shortcuts come before the folder's own items.
    let home = std::env::home_dir().unwrap_or_else(|| "/".into());
    let fixed = [("Home", home), ("Computer", PathBuf::from("/"))];
    let count = fixed.len();
    for (i, (label, path)) in fixed.into_iter().enumerate() {
        let rect = slot(i);
        let response = ui.interact(rect, egui::Id::unique(("fixed", i)), Sense::click());
        let icon = luma.icon(ui.ctx(), &path);
        Tile {
            icon: icon.as_ref(),
            label,
            icon_side: 48.0,
            selected: pane.selected.as_ref() == Some(&path),
            on_wallpaper: true,
        }
        .show(ui, rect, &response);
        if response.clicked() || response.secondary_clicked() {
            pane.selected = Some(path.clone());
        }
        if response.double_clicked() {
            actions.push(Action::OpenFolder(path.clone()));
        }
        response.context_menu(|ui| {
            if ui.button("Open").clicked() {
                actions.push(Action::OpenFolder(path.clone()));
            }
        });
    }

    for index in 0..pane.entries.len() {
        let rect = slot(index + count);
        if rect.right() > area.right() {
            break;
        }
        let entry = pane.entries[index].clone();
        let response = ui.interact(rect, egui::Id::unique(&entry.path), Sense::click());
        let renaming = pane.rename.as_ref().is_some_and(|r| r.path == entry.path);
        let icon = luma.icon(ui.ctx(), &entry.path);
        let label = if entry.is_app() {
            entry.name.trim_end_matches(".app")
        } else {
            &entry.name
        };
        Tile {
            icon: icon.as_ref(),
            label: if renaming { "" } else { label },
            icon_side: 48.0,
            selected: pane.selected.as_ref() == Some(&entry.path),
            on_wallpaper: true,
        }
        .show(ui, rect, &response);
        if renaming {
            let field = Rect::from_min_size(
                pos2(rect.left(), rect.top() + 60.0),
                vec2(rect.width(), 24.0),
            );
            files::rename_field(ui, DESKTOP, pane, field, actions);
            continue;
        }
        if response.clicked() || response.secondary_clicked() {
            pane.selected = Some(entry.path.clone());
        }
        if response.double_clicked() {
            actions.push(Action::Open(DESKTOP, entry.path.clone()));
        }
        response.context_menu(|ui| files::item_menu(luma, ui, DESKTOP, &entry, actions));
    }
}
