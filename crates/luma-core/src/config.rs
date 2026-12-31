//! User settings, stored as TOML.

use crate::theme::Position;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub theme: String,
    /// Overrides the theme's taskbar position when set.
    pub taskbar_position: Option<Position>,
    pub show_hidden: bool,
    /// `theme`, `system` (the macOS wallpaper) or the path of an image.
    pub wallpaper: String,
    pub desktop_icons: bool,
    /// Keep the macOS Dock hidden while luma runs as the shell.
    pub hide_dock: bool,
    /// Paths of apps pinned to the taskbar, in order.
    pub pinned: Vec<PathBuf>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            theme: "cinnamon".into(),
            taskbar_position: None,
            show_hidden: false,
            wallpaper: "theme".into(),
            desktop_icons: true,
            hide_dock: false,
            pinned: [
                "/System/Applications/System Settings.app",
                "/System/Applications/Utilities/Terminal.app",
            ]
            .map(PathBuf::from)
            .into(),
        }
    }
}

/// `~/Library/Application Support/luma` on macOS.
pub fn config_dir() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("luma"))
}

/// Where the Dock's own settings are kept while luma has changed them.
pub fn dock_backup() -> Option<PathBuf> {
    config_dir().map(|d| d.join("dock-backup"))
}

impl Config {
    /// A missing file gives the defaults. A broken file is an error, so the
    /// caller can avoid overwriting what the user wrote.
    pub fn load(path: &Path) -> Result<Self, String> {
        match fs::read_to_string(path) {
            Ok(text) => toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display())),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(format!("{}: {e}", path.display())),
        }
    }

    /// Writes through a temporary file so a crash cannot truncate the config.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let text = toml::to_string_pretty(self).map_err(io::Error::other)?;
        let tmp = path.with_extension("toml.tmp");
        fs::write(&tmp, text)?;
        fs::rename(tmp, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_broken_file() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("luma/config.toml");
        assert_eq!(Config::load(&path).unwrap().theme, "cinnamon");

        let config = Config {
            theme: "apple".into(),
            taskbar_position: Some(Position::Top),
            ..Config::default()
        };
        config.save(&path).unwrap();
        let loaded = Config::load(&path).unwrap();
        assert_eq!(loaded.theme, "apple");
        assert_eq!(loaded.taskbar_position, Some(Position::Top));

        fs::write(&path, "theme = [").unwrap();
        assert!(Config::load(&path).is_err());
    }
}
