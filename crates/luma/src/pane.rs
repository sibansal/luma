//! The state of one folder view: a Files window, or the desktop.

use luma_core::entry::{self, Entry};
use std::io;
use std::path::{Path, PathBuf};

pub struct Rename {
    pub path: PathBuf,
    pub name: String,
    pub focus: bool,
}

#[derive(Default)]
pub struct Pane {
    pub dir: PathBuf,
    back: Vec<PathBuf>,
    forward: Vec<PathBuf>,
    pub entries: Vec<Entry>,
    pub selected: Option<PathBuf>,
    pub filter: String,
    pub rename: Option<Rename>,
}

impl Pane {
    pub fn new(dir: PathBuf) -> Self {
        Self {
            dir,
            ..Self::default()
        }
    }

    pub fn reload(&mut self, show_hidden: bool) -> io::Result<()> {
        let listed = entry::list_dir(&self.dir, show_hidden);
        let result = match listed {
            Ok(entries) => {
                self.entries = entries;
                Ok(())
            }
            Err(e) => {
                self.entries.clear();
                Err(io::Error::new(
                    e.kind(),
                    format!("{}: {e}", self.dir.display()),
                ))
            }
        };
        if let Some(selected) = &self.selected
            && !self.entries.iter().any(|e| &e.path == selected)
        {
            self.selected = None;
        }
        result
    }

    /// The selected item, only if it is a listed file or folder. Shortcuts that
    /// change files must use this.
    pub fn selected_entry(&self) -> Option<PathBuf> {
        let selected = self.selected.as_ref()?;
        self.entries
            .iter()
            .any(|e| &e.path == selected)
            .then(|| selected.clone())
    }

    fn show(&mut self, dir: PathBuf) {
        self.dir = dir;
        self.selected = None;
        self.rename = None;
        self.filter.clear();
    }

    pub fn go(&mut self, dir: PathBuf) {
        if dir != self.dir {
            self.back.push(self.dir.clone());
            self.forward.clear();
        }
        self.show(dir);
    }

    pub fn back(&mut self) {
        if let Some(dir) = self.back.pop() {
            self.forward.push(self.dir.clone());
            self.show(dir);
        }
    }

    pub fn forward(&mut self) {
        if let Some(dir) = self.forward.pop() {
            self.back.push(self.dir.clone());
            self.show(dir);
        }
    }

    pub fn up(&mut self) {
        if let Some(parent) = self.dir.parent().map(Path::to_owned) {
            self.go(parent);
        }
    }

    pub fn can_go_back(&self) -> bool {
        !self.back.is_empty()
    }

    pub fn can_go_forward(&self) -> bool {
        !self.forward.is_empty()
    }
}

/// The name a folder is shown under.
pub fn folder_title(dir: &Path) -> String {
    if std::env::home_dir().as_deref() == Some(dir) {
        return "Home".into();
    }
    dir.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Computer".into())
}
