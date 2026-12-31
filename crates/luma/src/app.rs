//! Application state and the actions every view shares.

use crate::menu::Menu;
use crate::pane::{Pane, Rename};
use crate::style;
use crate::wm::{Kind, Win};
use eframe::egui::{self, Rect, pos2, vec2};
use luma_core::apps::{self, App};
use luma_core::config::{self, Config};
use luma_core::ops;
use luma_core::theme::{self, Position, Theme};
use luma_core::wallpaper;
use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};

/// The pane and focus id of the desktop. Windows count up from 1.
pub const DESKTOP: u64 = 0;
const ICON_PIXELS: usize = 128;
/// Icons are read on the UI thread, so only a few are loaded per frame.
const ICONS_PER_FRAME: usize = 6;
/// Bounds texture memory; the cache is simply rebuilt once it fills up.
const ICON_CACHE_LIMIT: usize = 1000;

/// Something a view asks for. Applied after drawing, so views never change
/// what they are iterating. `u64` values name a pane or window.
#[derive(Clone)]
pub enum Action {
    Go(u64, PathBuf),
    Back(u64),
    Forward(u64),
    Up(u64),
    Refresh,
    Open(u64, PathBuf),
    OpenFolder(PathBuf),
    Launch(PathBuf),
    Copy(PathBuf),
    Cut(PathBuf),
    Paste(u64),
    Trash(PathBuf),
    NewFolder(u64),
    StartRename(u64, PathBuf),
    CommitRename(u64),
    CancelRename(u64),
    ToggleHidden,
    ToggleMenu,
    CloseMenu,
    TogglePin(PathBuf),
    Personalize,
    SetTheme(String),
    DuplicateTheme,
    ReloadThemes,
    SetWallpaper(String),
    SetTaskbarPosition(Option<Position>),
    ToggleDesktopIcons,
    ToggleHideDock,
    Focus(u64),
    Close(u64),
    Minimize(u64),
    ToggleMaximize(u64),
    TaskbarClick(u64),
    ShowDesktop,
    Sleep,
    Quit,
}

pub struct Luma {
    /// True when luma is the shell rather than a window.
    pub shell: bool,
    pub config: Config,
    config_path: Option<PathBuf>,
    /// False when the config file could not be read, to protect it.
    may_save: bool,
    themes_dir: Option<PathBuf>,
    pub themes: Vec<Theme>,

    pub desktop: Pane,
    /// Open windows, bottom of the stack first.
    pub wins: Vec<Win>,
    next_id: u64,
    pub focus: u64,
    pub menu: Option<Menu>,
    /// The screen area the taskbar leaves free, and the bars themselves.
    pub work: Rect,
    pub bars: Vec<Rect>,

    /// Item waiting to be pasted; `true` means move rather than copy.
    pub clipboard: Option<(PathBuf, bool)>,
    job: Option<Receiver<io::Result<PathBuf>>>,
    pub apps: Vec<App>,
    pub running: Vec<PathBuf>,
    polled: f64,
    /// Set once the helper that restores the Dock is running.
    dock_guarded: bool,

    icons: HashMap<PathBuf, Option<egui::TextureHandle>>,
    icon_budget: usize,
    wallpaper: Option<(String, egui::TextureHandle)>,
    previews: HashMap<String, egui::TextureHandle>,

    pub message: Option<String>,
}

fn texture(ctx: &egui::Context, name: &str, size: [usize; 2], rgba: &[u8]) -> egui::TextureHandle {
    let image = egui::ColorImage::from_rgba_premultiplied(size, rgba);
    ctx.load_texture(name, image, egui::TextureOptions::LINEAR)
}

impl Luma {
    pub fn new(cc: &eframe::CreationContext<'_>, shell: bool) -> Self {
        let config_dir = config::config_dir();
        let config_path = config_dir.as_ref().map(|d| d.join("config.toml"));
        let (config, mut message, may_save) = match config_path.as_deref().map(Config::load) {
            Some(Ok(config)) => (config, None, true),
            Some(Err(e)) => (Config::default(), Some(e), false),
            None => (Config::default(), None, false),
        };
        let themes_dir = config_dir.map(|d| d.join("themes"));
        let (themes, errors) = theme::load_all(themes_dir.as_deref());
        if let Some(e) = errors.first() {
            message = Some(e.clone());
        }
        let home = std::env::home_dir().unwrap_or_else(|| "/".into());

        let mut luma = Self {
            shell,
            config,
            config_path,
            may_save,
            themes_dir,
            themes,
            desktop: Pane::new(home.join("Desktop")),
            wins: Vec::new(),
            next_id: 1,
            focus: DESKTOP,
            menu: None,
            work: cc.egui_ctx.content_rect(),
            bars: Vec::new(),
            clipboard: None,
            job: None,
            apps: apps::discover(&apps::default_roots()),
            running: luma_platform::running_apps(),
            polled: 0.0,
            dock_guarded: false,
            icons: HashMap::new(),
            icon_budget: ICONS_PER_FRAME,
            wallpaper: None,
            previews: HashMap::new(),
            message,
        };
        luma.reload_all();
        if luma.config.hide_dock {
            luma.apply_dock();
        }
        style::install_fonts(&cc.egui_ctx);
        style::apply(&cc.egui_ctx, luma.theme());
        luma
    }

    pub fn theme(&self) -> &Theme {
        self.themes
            .iter()
            .find(|t| t.id == self.config.theme)
            .unwrap_or(&self.themes[0])
    }

    pub fn taskbar_position(&self) -> Position {
        self.config
            .taskbar_position
            .unwrap_or(self.theme().taskbar.position)
    }

    pub fn busy(&self) -> bool {
        self.job.is_some()
    }

    /// Per-frame housekeeping.
    pub fn tick(&mut self, ctx: &egui::Context) {
        self.icon_budget = ICONS_PER_FRAME;
        if let Some(result) = self.job.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.job = None;
            self.finish(result);
        }
        let now = ctx.input(|i| i.time);
        if now - self.polled > 2.0 {
            self.polled = now;
            self.running = luma_platform::running_apps();
        }
    }

    /// The icon for `path`, or `None` while it is not loaded yet.
    pub fn icon(&mut self, ctx: &egui::Context, path: &Path) -> Option<egui::TextureHandle> {
        if let Some(icon) = self.icons.get(path) {
            return icon.clone();
        }
        if self.icon_budget == 0 {
            ctx.request_repaint();
            return None;
        }
        self.icon_budget -= 1;
        let loaded = luma_platform::icon_rgba(path, ICON_PIXELS)
            .map(|rgba| texture(ctx, &path.to_string_lossy(), [ICON_PIXELS; 2], &rgba));
        if self.icons.len() >= ICON_CACHE_LIMIT {
            self.icons.clear();
        }
        self.icons.insert(path.to_owned(), loaded.clone());
        loaded
    }

    pub fn window_icon(&self, win: &Win) -> PathBuf {
        match &win.kind {
            Kind::Files(pane) => pane.dir.clone(),
            Kind::Personalize => "/System/Applications/System Settings.app".into(),
        }
    }

    /// The desktop picture, rebuilt only when the choice or theme changes.
    pub fn wallpaper(&mut self, ctx: &egui::Context) -> egui::TextureHandle {
        let key = format!("{}|{}", self.config.wallpaper, self.theme().id);
        if let Some((cached, handle)) = &self.wallpaper
            && *cached == key
        {
            return handle.clone();
        }
        let file = match self.config.wallpaper.as_str() {
            "theme" => None,
            "system" => luma_platform::system_wallpaper(),
            path => Some(PathBuf::from(path)),
        };
        let screen = ctx.content_rect().size() * ctx.pixels_per_point();
        let width = (screen.x as usize).clamp(640, 2560);
        let height = (width as f32 * screen.y / screen.x.max(1.0)).max(400.0) as usize;
        let picture = file.as_deref().and_then(|path| {
            let rgba = luma_platform::image_rgba(path, width, height)?;
            Some(texture(ctx, "wallpaper", [width, height], &rgba))
        });
        if picture.is_none() && self.config.wallpaper != "theme" {
            self.message = Some("Could not read that wallpaper; showing the theme's".into());
        }
        let handle = picture.unwrap_or_else(|| {
            let style = wallpaper::style_of(self.theme());
            let rgba = wallpaper::render(&style, 1280, 800);
            texture(ctx, "wallpaper", [1280, 800], &rgba)
        });
        self.wallpaper = Some((key, handle.clone()));
        handle
    }

    /// A small rendering of a theme's wallpaper for the Personalize window.
    pub fn preview(&mut self, ctx: &egui::Context, theme: &Theme) -> egui::TextureHandle {
        self.previews
            .entry(theme.id.clone())
            .or_insert_with(|| {
                let rgba = wallpaper::render(&wallpaper::style_of(theme), 360, 224);
                texture(ctx, &theme.id, [360, 224], &rgba)
            })
            .clone()
    }

    fn pane_mut(&mut self, id: u64) -> Option<&mut Pane> {
        if id == DESKTOP {
            return Some(&mut self.desktop);
        }
        match &mut self.wins.iter_mut().find(|w| w.id == id)?.kind {
            Kind::Files(pane) => Some(pane),
            Kind::Personalize => None,
        }
    }

    /// Lists every folder again, since a change may show in several places.
    fn reload_all(&mut self) {
        let hidden = self.config.show_hidden;
        let mut failed = None;
        let panes = self.wins.iter_mut().filter_map(|w| match &mut w.kind {
            Kind::Files(pane) => Some(pane),
            Kind::Personalize => None,
        });
        for pane in std::iter::once(&mut self.desktop).chain(panes) {
            if let Err(e) = pane.reload(hidden) {
                failed = Some(e.to_string());
            }
        }
        if failed.is_some() {
            self.message = failed;
        }
    }

    fn navigate(&mut self, id: u64, change: impl FnOnce(&mut Pane)) {
        let hidden = self.config.show_hidden;
        if let Some(pane) = self.pane_mut(id) {
            change(pane);
            self.message = pane.reload(hidden).err().map(|e| e.to_string());
        }
    }

    fn open_window(&mut self, kind: Kind) {
        // Each new window is offset from the last so both stay visible.
        let step = (self.next_id % 6) as f32 * 28.0;
        let size = vec2(860.0, 540.0).min(self.work.size() * 0.9);
        let origin = self.work.center() - size / 2.0 + vec2(step - 60.0, step - 60.0);
        let id = self.next_id;
        self.next_id += 1;
        self.wins.push(Win {
            id,
            kind,
            rect: Rect::from_min_size(pos2(origin.x, origin.y), size),
            minimized: false,
            maximized: false,
        });
        self.focus = id;
        self.reload_all();
    }

    fn focus_window(&mut self, id: u64) {
        self.focus = id;
        if let Some(i) = self.wins.iter().position(|w| w.id == id) {
            let mut win = self.wins.remove(i);
            win.minimized = false;
            self.wins.push(win);
        }
    }

    /// Focus moves to the topmost visible window, else the desktop.
    fn focus_top(&mut self) {
        self.focus = self
            .wins
            .iter()
            .rev()
            .find(|w| !w.minimized)
            .map_or(DESKTOP, |w| w.id);
    }

    fn save_config(&mut self) {
        if let (true, Some(path)) = (self.may_save, &self.config_path)
            && let Err(e) = self.config.save(path)
        {
            self.message = Some(format!("Could not save settings: {e}"));
        }
    }

    /// Refreshes after a file operation so every view matches the disk.
    fn finish(&mut self, result: io::Result<PathBuf>) {
        self.message = result.err().map(|e| e.to_string());
        self.reload_all();
    }

    fn paste(&mut self, ctx: &egui::Context, id: u64) {
        if self.busy() {
            self.message = Some("Another file operation is still running".into());
            return;
        }
        let Some(dest) = self.pane_mut(id).map(|p| p.dir.clone()) else {
            return;
        };
        let Some((source, is_move)) = self.clipboard.clone() else {
            return;
        };
        if is_move {
            self.clipboard = None;
        }
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        // Large copies must not freeze the window.
        std::thread::spawn(move || {
            let result = if is_move {
                ops::move_into(&source, &dest)
            } else {
                ops::copy_into(&source, &dest)
            };
            // The receiver is gone only if luma is quitting.
            let _ = tx.send(result);
            ctx.request_repaint();
        });
        self.job = Some(rx);
    }

    /// Makes the Dock match the setting. Only the shell touches it.
    fn apply_dock(&mut self) {
        let (true, Some(backup)) = (self.shell, config::dock_backup()) else {
            return;
        };
        let result = if self.config.hide_dock {
            // The helper starts first, so the Dock is never left unguarded.
            let guard = if self.dock_guarded {
                Ok(())
            } else {
                luma_platform::dock::restore_on_exit()
            };
            guard.and_then(|()| {
                self.dock_guarded = true;
                luma_platform::dock::hide(&backup)
            })
        } else {
            luma_platform::dock::restore(&backup)
        };
        if let Err(e) = result {
            self.message = Some(format!("Could not change the Dock: {e}"));
        }
    }

    fn set_theme(&mut self, ctx: &egui::Context, id: String) {
        self.config.theme = id;
        style::apply(ctx, self.theme());
        self.save_config();
    }

    fn reload_themes(&mut self, ctx: &egui::Context) {
        let (themes, errors) = theme::load_all(self.themes_dir.as_deref());
        self.themes = themes;
        self.message = errors.first().cloned();
        self.previews.clear();
        self.wallpaper = None;
        style::apply(ctx, self.theme());
    }

    pub fn apply(&mut self, ctx: &egui::Context, action: Action) {
        match action {
            Action::Go(id, dir) => self.navigate(id, |p| p.go(dir)),
            Action::Back(id) => self.navigate(id, Pane::back),
            Action::Forward(id) => self.navigate(id, Pane::forward),
            Action::Up(id) => self.navigate(id, Pane::up),
            Action::Refresh => {
                self.apps = apps::discover(&apps::default_roots());
                self.icons.clear();
                self.reload_all();
            }
            Action::Open(id, path) => {
                let is_app = path.extension().is_some_and(|e| e == "app");
                if path.is_dir() && !is_app {
                    // A folder on the desktop opens in a new window.
                    if id == DESKTOP {
                        self.apply(ctx, Action::OpenFolder(path));
                    } else {
                        self.apply(ctx, Action::Go(id, path));
                    }
                } else {
                    self.apply(ctx, Action::Launch(path));
                }
            }
            Action::OpenFolder(dir) => {
                self.menu = None;
                self.open_window(Kind::Files(Pane::new(dir)));
            }
            Action::Launch(path) => {
                self.menu = None;
                if let Err(e) = luma_platform::open(&path) {
                    self.message = Some(e.to_string());
                }
            }
            Action::Copy(path) => self.put_on_clipboard(ctx, path, false),
            Action::Cut(path) => self.put_on_clipboard(ctx, path, true),
            Action::Paste(id) => self.paste(ctx, id),
            Action::Trash(path) => {
                let result = luma_platform::trash(&path).map(|()| path);
                self.finish(result);
            }
            Action::NewFolder(id) => {
                let Some(dir) = self.pane_mut(id).map(|p| {
                    p.filter.clear();
                    p.dir.clone()
                }) else {
                    return;
                };
                let result = ops::create_folder(&dir);
                let created = result.as_ref().ok().cloned();
                self.finish(result);
                if let Some(path) = created {
                    self.apply(ctx, Action::StartRename(id, path));
                }
            }
            Action::StartRename(id, path) => {
                let name = path.file_name().map(|n| n.to_string_lossy().into_owned());
                if let (Some(name), Some(pane)) = (name, self.pane_mut(id)) {
                    pane.selected = Some(path.clone());
                    pane.rename = Some(Rename {
                        path,
                        name,
                        focus: true,
                    });
                }
            }
            Action::CommitRename(id) => {
                if let Some(rename) = self.pane_mut(id).and_then(|p| p.rename.take()) {
                    let result = ops::rename(&rename.path, &rename.name);
                    let renamed = result.as_ref().ok().cloned();
                    self.finish(result);
                    if let Some(pane) = self.pane_mut(id) {
                        pane.selected = renamed;
                    }
                }
            }
            Action::CancelRename(id) => {
                if let Some(pane) = self.pane_mut(id) {
                    pane.rename = None;
                }
            }
            Action::ToggleHidden => {
                self.config.show_hidden = !self.config.show_hidden;
                self.save_config();
                self.reload_all();
            }
            Action::ToggleMenu => {
                self.menu = match self.menu {
                    Some(_) => None,
                    None => Some(Menu::default()),
                };
            }
            Action::CloseMenu => self.menu = None,
            Action::TogglePin(path) => {
                match self.config.pinned.iter().position(|p| *p == path) {
                    Some(i) => {
                        self.config.pinned.remove(i);
                    }
                    None => self.config.pinned.push(path),
                }
                self.save_config();
            }
            Action::Personalize => {
                self.menu = None;
                let open = self
                    .wins
                    .iter()
                    .find(|w| matches!(w.kind, Kind::Personalize))
                    .map(|w| w.id);
                match open {
                    Some(id) => self.focus_window(id),
                    None => self.open_window(Kind::Personalize),
                }
            }
            Action::SetTheme(id) => self.set_theme(ctx, id),
            Action::DuplicateTheme => {
                let Some(dir) = self.themes_dir.clone() else {
                    return;
                };
                match theme::duplicate(&dir, &self.theme().id) {
                    Ok(path) => {
                        self.reload_themes(ctx);
                        if let Some(id) = path.file_stem() {
                            self.set_theme(ctx, id.to_string_lossy().into_owned());
                        }
                        // Show the file so it can be edited.
                        self.open_window(Kind::Files(Pane::new(dir)));
                    }
                    Err(e) => self.message = Some(e.to_string()),
                }
            }
            Action::ReloadThemes => self.reload_themes(ctx),
            Action::SetWallpaper(choice) => {
                self.config.wallpaper = choice;
                self.save_config();
            }
            Action::SetTaskbarPosition(position) => {
                self.config.taskbar_position = position;
                self.save_config();
            }
            Action::ToggleDesktopIcons => {
                self.config.desktop_icons = !self.config.desktop_icons;
                self.save_config();
            }
            Action::ToggleHideDock => {
                self.config.hide_dock = !self.config.hide_dock;
                self.save_config();
                self.apply_dock();
            }
            Action::Focus(id) => self.focus_window(id),
            Action::Close(id) => {
                self.wins.retain(|w| w.id != id);
                self.focus_top();
            }
            Action::Minimize(id) => {
                if let Some(win) = self.wins.iter_mut().find(|w| w.id == id) {
                    win.minimized = true;
                }
                self.focus_top();
            }
            Action::ToggleMaximize(id) => {
                if let Some(win) = self.wins.iter_mut().find(|w| w.id == id) {
                    win.maximized = !win.maximized;
                }
            }
            Action::TaskbarClick(id) => {
                self.menu = None;
                let showing = self.wins.iter().any(|w| w.id == id && !w.minimized);
                if showing && self.focus == id {
                    self.apply(ctx, Action::Minimize(id));
                } else {
                    self.focus_window(id);
                }
            }
            Action::ShowDesktop => {
                self.menu = None;
                for win in &mut self.wins {
                    win.minimized = true;
                }
                self.focus = DESKTOP;
            }
            Action::Sleep => {
                self.menu = None;
                if let Err(e) = luma_platform::sleep() {
                    self.message = Some(e.to_string());
                }
            }
            Action::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
        }
    }

    fn put_on_clipboard(&mut self, ctx: &egui::Context, path: PathBuf, is_move: bool) {
        // egui only reports Cmd+V when the system clipboard holds text, so the
        // path goes there too.
        ctx.copy_text(path.to_string_lossy().into_owned());
        self.clipboard = Some((path, is_move));
    }

    /// Keyboard shortcuts, acting on the focused window or the desktop.
    pub fn shortcuts(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        use egui::{Event, Key, Modifiers};

        let command = |key| ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, key));
        if command(Key::K) {
            actions.push(Action::ToggleMenu);
        }
        if self.menu.is_some() {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                actions.push(Action::CloseMenu);
            }
            return;
        }
        if ctx.egui_wants_keyboard_input() {
            return;
        }

        let id = self.focus;
        if id != DESKTOP && command(Key::W) {
            actions.push(Action::Close(id));
        }
        // Shift first: a plain Cmd shortcut would also match with Shift held.
        let shifted =
            |key| ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, key));
        if shifted(Key::N) {
            actions.push(Action::NewFolder(id));
        }
        // After the shifted form, which a plain Cmd+N would also match.
        if command(Key::N) {
            let home = std::env::home_dir().unwrap_or_else(|| "/".into());
            actions.push(Action::OpenFolder(home));
        }
        if shifted(Key::Period) {
            actions.push(Action::ToggleHidden);
        }
        if command(Key::R) {
            actions.push(Action::Refresh);
        }
        let Some(pane) = self.pane_mut(id) else {
            return;
        };
        let selected = pane.selected.clone();
        // Changes to files only ever target an item listed in this folder.
        let entry = pane.selected_entry();
        if id != DESKTOP {
            if command(Key::ArrowUp) {
                actions.push(Action::Up(id));
            }
            if command(Key::OpenBracket) {
                actions.push(Action::Back(id));
            }
            if command(Key::CloseBracket) {
                actions.push(Action::Forward(id));
            }
        }
        if command(Key::ArrowDown)
            && let Some(path) = &selected
        {
            actions.push(Action::Open(id, path.clone()));
        }
        if command(Key::Backspace)
            && let Some(path) = &entry
        {
            actions.push(Action::Trash(path.clone()));
        }
        // As in Finder, Return renames.
        if ctx.input(|i| i.key_pressed(Key::Enter))
            && let Some(path) = &entry
        {
            actions.push(Action::StartRename(id, path.clone()));
        }
        for event in ctx.input(|i| i.events.clone()) {
            match (event, &entry) {
                (Event::Copy, Some(path)) => actions.push(Action::Copy(path.clone())),
                (Event::Cut, Some(path)) => actions.push(Action::Cut(path.clone())),
                (Event::Paste(_), _) => actions.push(Action::Paste(id)),
                _ => {}
            }
        }
    }
}
