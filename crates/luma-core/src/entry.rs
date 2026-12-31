//! Directory listing.

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Debug, Clone)]
pub struct Entry {
    pub name: String,
    pub path: PathBuf,
    /// True for folders, including symlinks that point to folders.
    pub is_dir: bool,
    pub size: u64,
    pub modified: Option<SystemTime>,
}

impl Entry {
    pub fn is_hidden(&self) -> bool {
        self.name.starts_with('.')
    }

    /// An `.app` bundle is a folder on disk but behaves as one launchable item.
    pub fn is_app(&self) -> bool {
        self.is_dir && self.path.extension() == Some(OsStr::new("app"))
    }
}

/// Lists a folder: folders first, then files, each sorted by name ignoring case.
pub fn list_dir(dir: &Path, show_hidden: bool) -> io::Result<Vec<Entry>> {
    let mut entries = Vec::new();
    for item in fs::read_dir(dir)? {
        // One unreadable item must not hide the rest of the folder.
        let Ok(item) = item else { continue };
        let path = item.path();
        let Ok(meta) = fs::metadata(&path).or_else(|_| fs::symlink_metadata(&path)) else {
            continue;
        };
        let entry = Entry {
            name: item.file_name().to_string_lossy().into_owned(),
            path,
            is_dir: meta.is_dir(),
            size: meta.len(),
            modified: meta.modified().ok(),
        };
        if show_hidden || !entry.is_hidden() {
            entries.push(entry);
        }
    }
    entries.sort_by_cached_key(|e| (!e.is_dir || e.is_app(), e.name.to_lowercase()));
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_first_and_hidden_filtered() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("b.txt"), "x").unwrap();
        fs::write(tmp.path().join(".secret"), "x").unwrap();
        fs::create_dir(tmp.path().join("Zeta")).unwrap();

        let names = |hidden| -> Vec<String> {
            list_dir(tmp.path(), hidden)
                .unwrap()
                .into_iter()
                .map(|e| e.name)
                .collect()
        };
        assert_eq!(names(false), ["Zeta", "b.txt"]);
        assert_eq!(names(true), ["Zeta", ".secret", "b.txt"]);
    }
}
