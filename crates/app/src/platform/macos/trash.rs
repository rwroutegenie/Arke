//! The Trash page: what is in ~/.Trash, listed, put back, moved out or deleted for good.
//!
//! macOS keeps the Trash behind a privacy permission (Full Disk Access): without it the folder
//! can't be read, so the list then comes from Finder, which can, and items are put back by Finder
//! too ("Put Back" knows where they came from).

use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::Ordering;

use crate::shell::{OpOutcome, OpProgress, RecycledItem, ShellError};

fn io_error(message: String) -> ShellError {
    ShellError::Io(io::Error::other(message))
}

fn trash_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".Trash"))
}

fn read_directly() -> io::Result<Vec<PathBuf>> {
    let dir = trash_dir().ok_or_else(|| io::Error::other("no home folder"))?;
    let mut paths = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.file_name().is_some_and(|n| n != ".DS_Store") {
            paths.push(path);
        }
    }
    Ok(paths)
}

fn read_from_finder() -> Result<Vec<PathBuf>, ShellError> {
    let script = "tell application \"Finder\"\nset out to {}\nrepeat with i in (get every item of trash)\nset end of out to POSIX path of (i as alias)\nend repeat\nend tell\nset AppleScript's text item delimiters to linefeed\nreturn out as text";
    let output = Command::new("osascript").arg("-e").arg(script).output()?;
    if !output.status.success() {
        return Err(io_error(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| PathBuf::from(l.trim_end_matches('/')))
        .collect())
}

fn size_of(path: &Path) -> u64 {
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return 0;
    };
    if !meta.is_dir() {
        return meta.len();
    }
    std::fs::read_dir(path).map_or(0, |entries| {
        entries.flatten().map(|e| size_of(&e.path())).sum()
    })
}

fn item_of(path: PathBuf) -> Option<RecycledItem> {
    let name = path.file_name()?.to_string_lossy().into_owned();
    let meta = std::fs::symlink_metadata(&path).ok();
    let from = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    Some(RecycledItem {
        now: path.to_string_lossy().into_owned(),
        name,
        from,
        deleted: meta.as_ref().and_then(|m| m.modified().ok()),
        size: size_of(&path),
        is_dir: meta.is_some_and(|m| m.is_dir()),
    })
}

/// Everything in the Trash, a few items at a time.
pub(super) fn list(found: &mut dyn FnMut(Vec<RecycledItem>) -> bool) -> Result<(), ShellError> {
    let paths = match read_directly() {
        Ok(paths) => paths,
        Err(_) => read_from_finder()?,
    };
    let items: Vec<RecycledItem> = paths.into_iter().filter_map(item_of).collect();
    for chunk in items.chunks(100) {
        if !found(chunk.to_vec()) {
            break;
        }
    }
    Ok(())
}

/// Finder's Put Back.
pub(super) fn put_back(items: &[RecycledItem]) -> Result<OpOutcome, ShellError> {
    for item in items {
        let mut quoted = String::from("\"");
        for c in item.now.chars() {
            if c == '\\' || c == '"' {
                quoted.push('\\');
            }
            quoted.push(c);
        }
        quoted.push('"');
        let script = format!(
            "tell application \"Finder\" to put away (POSIX file {quoted} as alias)"
        );
        let output = Command::new("osascript").arg("-e").arg(script).output()?;
        if !output.status.success() {
            return Err(io_error(
                String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            ));
        }
    }
    Ok(OpOutcome::Done)
}

/// Moves the items out of the Trash into `dest`, each under its own name.
pub(super) fn move_to(items: &[RecycledItem], dest: &Path) -> Result<OpOutcome, ShellError> {
    for item in items {
        let from = Path::new(&item.now);
        let to = dest.join(&item.name);
        if std::fs::rename(from, &to).is_err() {
            let status = Command::new("ditto").arg(from).arg(&to).status()?;
            if !status.success() {
                return Err(io_error(format!("could not move {}", item.name)));
            }
            if from.is_dir() {
                std::fs::remove_dir_all(from)?;
            } else {
                std::fs::remove_file(from)?;
            }
        }
    }
    Ok(OpOutcome::Done)
}

/// Deletes the items for good. Without the permission to touch the Trash, a whole emptying goes
/// through Finder.
pub(super) fn purge(
    items: &[RecycledItem],
    progress: &OpProgress,
) -> Result<OpOutcome, ShellError> {
    let mut denied = false;
    for item in items {
        if progress.cancel.load(Ordering::Relaxed) {
            return Ok(OpOutcome::Cancelled);
        }
        let path = Path::new(&item.now);
        let result = if path.is_dir() {
            std::fs::remove_dir_all(path)
        } else {
            std::fs::remove_file(path)
        };
        if let Err(e) = result {
            if e.kind() == io::ErrorKind::PermissionDenied {
                denied = true;
                break;
            }
            return Err(ShellError::Io(e));
        }
    }
    if denied {
        let output = Command::new("osascript")
            .arg("-e")
            .arg("tell application \"Finder\" to empty trash")
            .output()?;
        if !output.status.success() {
            return Err(io_error(
                String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            ));
        }
    }
    Ok(OpOutcome::Done)
}
