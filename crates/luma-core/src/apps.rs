//! Discovery of installed applications.

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct App {
    pub name: String,
    pub path: PathBuf,
    pub category: Category,
}

/// Start menu groups, in the order they are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Internet,
    Office,
    Development,
    Multimedia,
    Games,
    Utilities,
    Other,
}

impl Category {
    pub const ALL: [Category; 7] = [
        Self::Internet,
        Self::Office,
        Self::Development,
        Self::Multimedia,
        Self::Games,
        Self::Utilities,
        Self::Other,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Internet => "Internet",
            Self::Office => "Office",
            Self::Development => "Development",
            Self::Multimedia => "Multimedia",
            Self::Games => "Games",
            Self::Utilities => "Utilities",
            Self::Other => "Other",
        }
    }
}

/// Reads the category the app declares in its `Info.plist`.
fn category(app: &Path) -> Category {
    let declared = plist::Value::from_file(app.join("Contents/Info.plist"))
        .ok()
        .and_then(|info| {
            info.as_dictionary()?
                .get("LSApplicationCategoryType")?
                .as_string()
                .map(str::to_owned)
        })
        .unwrap_or_default();
    let kind = declared.trim_start_matches("public.app-category.");
    match kind {
        "social-networking" | "news" | "travel" | "weather" => Category::Internet,
        "productivity" | "business" | "finance" | "education" | "reference" => Category::Office,
        "developer-tools" => Category::Development,
        "music" | "video" | "photography" | "graphics-design" | "entertainment" => {
            Category::Multimedia
        }
        "utilities" => Category::Utilities,
        k if k == "games" || k.ends_with("-games") => Category::Games,
        _ if app.parent().is_some_and(|p| p.ends_with("Utilities")) => Category::Utilities,
        _ => Category::Other,
    }
}

/// The folders macOS keeps applications in.
pub fn default_roots() -> Vec<PathBuf> {
    let mut roots = vec![
        PathBuf::from("/Applications"),
        PathBuf::from("/System/Applications"),
    ];
    roots.extend(dirs::home_dir().map(|home| home.join("Applications")));
    roots
}

/// Finds `.app` bundles in the roots and their subfolders, sorted by name.
pub fn discover(roots: &[PathBuf]) -> Vec<App> {
    let mut apps = Vec::new();
    for root in roots {
        scan(root, 2, &mut apps);
    }
    apps.sort_by_cached_key(|a| (a.name.to_lowercase(), a.path.clone()));
    apps
}

fn scan(dir: &Path, depth: u8, apps: &mut Vec<App>) {
    let Ok(items) = fs::read_dir(dir) else { return };
    for path in items.flatten().map(|item| item.path()) {
        if path.extension() == Some(OsStr::new("app")) {
            if let Some(name) = path.file_stem() {
                apps.push(App {
                    name: name.to_string_lossy().into_owned(),
                    category: category(&path),
                    path,
                });
            }
        } else if depth > 1 && path.is_dir() {
            scan(&path, depth - 1, apps);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_bundles_one_folder_down_but_not_inside_bundles() {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("Zed.app/Contents/Helper.app")).unwrap();
        fs::create_dir_all(tmp.path().join("Utilities/Console.app")).unwrap();

        let names: Vec<_> = discover(&[tmp.path().to_path_buf()])
            .into_iter()
            .map(|a| a.name)
            .collect();
        assert_eq!(names, ["Console", "Zed"]);
    }
}
