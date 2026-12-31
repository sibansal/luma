//! Themes are TOML files. Three are built in; users can add their own.

use serde::Deserialize;
use std::fs;
use std::path::Path;

const BUILTIN: [(&str, &str); 3] = [
    ("cinnamon", include_str!("../themes/cinnamon.toml")),
    ("windows", include_str!("../themes/windows.toml")),
    ("apple", include_str!("../themes/apple.toml")),
];

#[derive(Debug, Clone, Deserialize)]
pub struct Theme {
    /// File name without `.toml`; set by the loader.
    #[serde(skip)]
    pub id: String,
    pub name: String,
    pub dark: bool,
    pub colors: Colors,
    pub metrics: Metrics,
    pub taskbar: TaskbarStyle,
    /// Which start menu the theme uses.
    #[serde(default)]
    pub menu: MenuStyle,
    #[serde(default)]
    pub window_controls: Side,
    /// The built-in wallpaper. Derived from the colors when absent.
    pub wallpaper: Option<WallpaperStyle>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MenuStyle {
    /// Centered panel with pinned apps above the full list.
    #[default]
    Windows,
    /// Corner menu with favorites, categories and apps.
    Cinnamon,
    /// Full-screen grid.
    Grid,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Left,
    #[default]
    Right,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WallpaperStyle {
    pub pattern: Pattern,
    pub from: Rgb,
    pub to: Rgb,
    /// Colors of the shapes drawn over the gradient.
    pub shapes: Vec<Rgb>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Pattern {
    Bloom,
    Waves,
}

/// Colors as `#rrggbb`.
#[derive(Debug, Clone, Deserialize)]
pub struct Colors {
    pub background: Rgb,
    pub panel: Rgb,
    pub taskbar: Rgb,
    pub text: Rgb,
    pub accent: Rgb,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Metrics {
    pub corner_radius: u8,
    pub taskbar_height: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TaskbarStyle {
    #[serde(default)]
    pub style: BarStyle,
    pub position: Position,
    pub alignment: Alignment,
    pub menu_label: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BarStyle {
    /// Icons only, like a Windows taskbar.
    #[default]
    Icons,
    /// Launchers followed by titled window buttons.
    Labels,
    /// Floating dock with a separate menu bar on top.
    Dock,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Position {
    Top,
    Bottom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Alignment {
    Start,
    Center,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub struct Rgb(pub u8, pub u8, pub u8);

impl TryFrom<String> for Rgb {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        let bad = || format!("expected #rrggbb, got \"{text}\"");
        let hex = text
            .strip_prefix('#')
            .filter(|h| h.len() == 6)
            .ok_or_else(bad)?;
        let value = u32::from_str_radix(hex, 16).map_err(|_| bad())?;
        let [_, r, g, b] = value.to_be_bytes();
        Ok(Rgb(r, g, b))
    }
}

fn parse(id: &str, text: &str) -> Result<Theme, toml::de::Error> {
    let mut theme: Theme = toml::from_str(text)?;
    theme.id = id.to_owned();
    Ok(theme)
}

/// Built-in themes plus `*.toml` files in `user_dir`. A user file with a
/// built-in id replaces it. Returns the themes and any load errors.
pub fn load_all(user_dir: Option<&Path>) -> (Vec<Theme>, Vec<String>) {
    let mut themes: Vec<Theme> = BUILTIN
        .iter()
        .map(|(id, text)| parse(id, text).expect("built-in themes are valid"))
        .collect();
    let mut errors = Vec::new();
    let files = user_dir.and_then(|d| fs::read_dir(d).ok());
    for path in files.into_iter().flatten().flatten().map(|f| f.path()) {
        if path.extension().is_none_or(|e| e != "toml") {
            continue;
        }
        let id = path.file_stem().unwrap_or_default().to_string_lossy();
        let loaded = fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|text| parse(&id, &text).map_err(|e| e.to_string()));
        match loaded {
            Ok(theme) => match themes.iter_mut().find(|t| t.id == theme.id) {
                Some(slot) => *slot = theme,
                None => themes.push(theme),
            },
            Err(e) => errors.push(format!("{}: {e}", path.display())),
        }
    }
    (themes, errors)
}

/// Copies a theme into `user_dir` as a new file the user can edit.
pub fn duplicate(user_dir: &Path, id: &str) -> std::io::Result<std::path::PathBuf> {
    let source = match fs::read_to_string(user_dir.join(format!("{id}.toml"))) {
        Ok(text) => text,
        Err(_) => BUILTIN
            .iter()
            .find(|(builtin, _)| *builtin == id)
            .map(|(_, text)| (*text).to_owned())
            .ok_or_else(|| std::io::Error::other("theme file not found"))?,
    };
    fs::create_dir_all(user_dir)?;
    let (n, path) = (1..)
        .map(|n| (n, user_dir.join(format!("custom-{n}.toml"))))
        .find(|(_, path)| !path.exists())
        .expect("an unused name exists");
    let renamed: String = source
        .lines()
        .map(|line| {
            if line.starts_with("name =") {
                format!("name = \"Custom {n}\"\n")
            } else {
                format!("{line}\n")
            }
        })
        .collect();
    fs::write(&path, renamed)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_themes_load() {
        let (themes, errors) = load_all(None);
        assert_eq!(themes.len(), 3);
        assert!(errors.is_empty());
    }

    #[test]
    fn duplicate_makes_a_loadable_theme() {
        let tmp = tempfile::tempdir().unwrap();
        duplicate(tmp.path(), "apple").unwrap();
        duplicate(tmp.path(), "custom-1").unwrap();
        let (themes, errors) = load_all(Some(tmp.path()));
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(themes.len(), 5);
        assert!(themes.iter().any(|t| t.name == "Custom 2"));
    }

    #[test]
    fn bad_color_is_rejected() {
        assert!(Rgb::try_from("red".to_owned()).is_err());
        assert_eq!(Rgb::try_from("#010203".to_owned()), Ok(Rgb(1, 2, 3)));
    }
}
