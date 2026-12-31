//! Composes one frame: wallpaper, taskbar, desktop, windows, menu, notices.

use crate::app::{Action, DESKTOP, Luma};
use crate::{desktop, menu, overlay, paint, style, taskbar, wm};
use eframe::egui;
use luma_core::theme::{BarStyle, Position};
use std::time::Duration;

impl eframe::App for Luma {
    /// Lets the rounded corners of the overlay windows show what is behind.
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.tick(&ctx);

        let mut actions = Vec::new();
        self.pointer(&ctx, &mut actions);
        self.shortcuts(&ctx, &mut actions);

        let wallpaper = self.wallpaper(&ctx);
        paint::image_cover(
            ui.painter(),
            &wallpaper,
            ctx.content_rect(),
            egui::CornerRadius::ZERO,
        );
        if self.shell {
            self.reserve_bars(ui, &mut actions);
        } else {
            taskbar::show(self, ui, &mut actions);
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::new())
            .show(ui, |ui| {
                self.work = ui.max_rect();
                desktop::show(self, ui, &mut actions);
            });
        wm::show(self, &ctx, &mut actions);
        if self.shell {
            let mut outside = Vec::new();
            overlay::show(self, &ctx, &mut outside);
            actions.extend(self.bring_forward(outside));
            overlay::arrange();
        } else {
            menu::show(self, &ctx, &mut actions);
        }
        self.notice(&ctx);

        for action in actions {
            self.apply(&ctx, action);
            ctx.request_repaint();
        }
        // Keeps the clock and the running apps current while idle.
        ctx.request_repaint_after(Duration::from_secs(2));
    }
}

impl Luma {
    /// Keeps the desktop's content clear of the taskbar window.
    fn reserve_bars(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        if self.theme().taskbar.style == BarStyle::Dock {
            taskbar::menubar(self, ui, actions);
        }
        let panel = match self.taskbar_position() {
            Position::Top => egui::Panel::top("reserved"),
            Position::Bottom => egui::Panel::bottom("reserved"),
        };
        panel
            .exact_size(overlay::bar_height(self))
            .frame(egui::Frame::new())
            .show_separator_line(false)
            .show(ui, |_| {});
        self.bars.clear();
    }

    /// The desktop is behind other apps, so showing one of luma's windows from
    /// the taskbar or menu means hiding those apps first.
    fn bring_forward(&mut self, actions: Vec<Action>) -> Vec<Action> {
        let reveals = actions.iter().any(|a| {
            matches!(
                a,
                Action::OpenFolder(_)
                    | Action::Personalize
                    | Action::TaskbarClick(_)
                    | Action::ShowDesktop
            )
        });
        if reveals {
            luma_platform::hide_other_apps();
        }
        actions
            .into_iter()
            .map(|action| match action {
                // A window behind other apps is shown, never minimized.
                Action::TaskbarClick(id) => Action::Focus(id),
                other => other,
            })
            .collect()
    }

    /// A click decides which window is focused and whether the menu closes.
    fn pointer(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        let pressed = ctx.input(|i| {
            i.pointer
                .any_pressed()
                .then(|| i.pointer.interact_pos())
                .flatten()
        });
        let Some(pos) = pressed else { return };
        // Menus and popups sit above everything and handle themselves.
        let above = ctx.layer_id_at(pos).is_some_and(|layer| {
            matches!(layer.order, egui::Order::Foreground | egui::Order::Tooltip)
        });
        if above || self.bars.iter().any(|bar| bar.contains(pos)) {
            return;
        }
        if self.menu.is_some() {
            actions.push(Action::CloseMenu);
        }
        let hit = self
            .wins
            .iter()
            .rev()
            .find(|w| !w.minimized && w.placed(self.work).contains(pos))
            .map_or(DESKTOP, |w| w.id);
        self.apply(ctx, Action::Focus(hit));
    }

    /// The latest error or status, above the taskbar until clicked away.
    fn notice(&mut self, ctx: &egui::Context) {
        let Some(message) = self.message.clone() else {
            return;
        };
        let theme = self.theme().clone();
        let at = self.work.right_bottom() - egui::vec2(12.0, 12.0);
        egui::Area::new(egui::Id::unique("notice"))
            .order(egui::Order::Foreground)
            .pivot(egui::Align2::RIGHT_BOTTOM)
            .fixed_pos(at)
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style())
                    .inner_margin(12)
                    .show(ui, |ui| {
                        ui.set_max_width(360.0);
                        ui.horizontal(|ui| {
                            ui.colored_label(style::color(theme.colors.accent), "●");
                            ui.add(egui::Label::new(message).wrap());
                        });
                        if ui.button("Dismiss").clicked() {
                            self.message = None;
                        }
                    });
            });
    }
}
