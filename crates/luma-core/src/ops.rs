//! File operations. None of them ever overwrites an existing item.

use std::ffi::OsStr;
use std::fs;
use std::io::{self, Error, ErrorKind};
use std::os::unix::fs::{MetadataExt, symlink};
use std::path::{Path, PathBuf};

fn exists(path: &Path) -> bool {
    // `symlink_metadata` also sees broken symlinks, which `Path::exists` misses.
    fs::symlink_metadata(path).is_ok()
}

fn already_exists(path: &Path) -> Error {
    Error::new(
        ErrorKind::AlreadyExists,
        format!("\"{}\" already exists", path.display()),
    )
}

/// Returns `dir/name`, or `dir/name copy`, `dir/name copy 2`, ... if taken.
pub fn unique_destination(dir: &Path, name: &OsStr) -> PathBuf {
    let first = dir.join(name);
    if !exists(&first) {
        return first;
    }
    let as_path = Path::new(name);
    let stem = as_path.file_stem().unwrap_or(name).to_string_lossy();
    let ext = as_path
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    (1..)
        .map(|n| match n {
            1 => dir.join(format!("{stem} copy{ext}")),
            n => dir.join(format!("{stem} copy {n}{ext}")),
        })
        .find(|p| !exists(p))
        .expect("an unused name exists")
}

/// Creates a new folder in `parent` without clashing with existing names.
pub fn create_folder(parent: &Path) -> io::Result<PathBuf> {
    let path = unique_destination(parent, OsStr::new("untitled folder"));
    fs::create_dir(&path)?;
    Ok(path)
}

/// Renames an item in place.
pub fn rename(path: &Path, new_name: &str) -> io::Result<PathBuf> {
    if new_name.is_empty() || new_name.contains('/') || new_name == "." || new_name == ".." {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            "that name is not allowed",
        ));
    }
    let target = path.with_file_name(new_name);
    if let Ok(found) = fs::symlink_metadata(&target) {
        // On a case-insensitive volume `a` -> `A` finds the source itself.
        let source = fs::symlink_metadata(path)?;
        let same_item = (found.dev(), found.ino()) == (source.dev(), source.ino());
        if !same_item {
            return Err(already_exists(&target));
        }
    }
    fs::rename(path, &target)?;
    Ok(target)
}

/// Copies `source` into the folder `dest_dir` and returns the new path.
pub fn copy_into(source: &Path, dest_dir: &Path) -> io::Result<PathBuf> {
    let name = file_name(source)?;
    guard_not_inside_itself(source, dest_dir)?;
    let target = unique_destination(dest_dir, name);
    copy_tree(source, &target)?;
    Ok(target)
}

/// Moves `source` into the folder `dest_dir`. Fails if the name is taken.
pub fn move_into(source: &Path, dest_dir: &Path) -> io::Result<PathBuf> {
    let target = dest_dir.join(file_name(source)?);
    if source == target {
        return Ok(target);
    }
    guard_not_inside_itself(source, dest_dir)?;
    if exists(&target) {
        return Err(already_exists(&target));
    }
    match fs::rename(source, &target) {
        Ok(()) => Ok(target),
        // Another volume: copy first, delete the original only after success.
        Err(e) if e.kind() == ErrorKind::CrossesDevices => {
            copy_tree(source, &target)?;
            if fs::symlink_metadata(source)?.is_dir() {
                fs::remove_dir_all(source)?;
            } else {
                fs::remove_file(source)?;
            }
            Ok(target)
        }
        Err(e) => Err(e),
    }
}

fn file_name(path: &Path) -> io::Result<&OsStr> {
    path.file_name()
        .ok_or_else(|| Error::new(ErrorKind::InvalidInput, "item has no name"))
}

fn guard_not_inside_itself(source: &Path, dest_dir: &Path) -> io::Result<()> {
    if fs::symlink_metadata(source)?.is_dir()
        && dest_dir.canonicalize()?.starts_with(source.canonicalize()?)
    {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            "a folder cannot be placed inside itself",
        ));
    }
    Ok(())
}

/// Copies to a path that does not exist yet, removing partial output on failure.
fn copy_tree(source: &Path, target: &Path) -> io::Result<()> {
    let meta = fs::symlink_metadata(source)?;
    if meta.is_symlink() {
        symlink(fs::read_link(source)?, target)
    } else if meta.is_dir() {
        // `create_dir` fails if `target` appeared meanwhile, so cleanup below
        // only ever removes a folder this call created.
        fs::create_dir(target)?;
        let copied = (|| {
            for item in fs::read_dir(source)? {
                let item = item?;
                copy_tree(&item.path(), &target.join(item.file_name()))?;
            }
            fs::set_permissions(target, meta.permissions())
        })();
        if copied.is_err() {
            let _ = fs::remove_dir_all(target);
        }
        copied
    } else {
        if exists(target) {
            return Err(already_exists(target));
        }
        fs::copy(source, target).map(drop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_keeps_both_items() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("a.txt");
        fs::write(&file, "one").unwrap();

        let copy = copy_into(&file, tmp.path()).unwrap();
        assert_eq!(copy, tmp.path().join("a copy.txt"));
        assert_eq!(fs::read_to_string(copy).unwrap(), "one");
    }

    #[test]
    fn move_refuses_to_overwrite() {
        let tmp = tempfile::tempdir().unwrap();
        let sub = tmp.path().join("sub");
        fs::create_dir(&sub).unwrap();
        fs::write(tmp.path().join("a"), "new").unwrap();
        fs::write(sub.join("a"), "old").unwrap();

        let err = move_into(&tmp.path().join("a"), &sub).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::AlreadyExists);
        assert_eq!(fs::read_to_string(sub.join("a")).unwrap(), "old");
    }

    #[test]
    fn folder_cannot_go_inside_itself() {
        let tmp = tempfile::tempdir().unwrap();
        let outer = tmp.path().join("outer");
        let inner = outer.join("inner");
        fs::create_dir_all(&inner).unwrap();

        assert!(copy_into(&outer, &inner).is_err());
        assert!(move_into(&outer, &inner).is_err());
    }

    #[test]
    fn rename_validates_and_allows_case_change() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("a");
        fs::write(&file, "x").unwrap();
        fs::write(tmp.path().join("b"), "y").unwrap();

        assert!(rename(&file, "b").is_err());
        assert!(rename(&file, "x/y").is_err());
        assert!(rename(&file, "A").is_ok());
    }
}
