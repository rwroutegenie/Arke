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

/// Where Routgenie Explorer keeps what it trashed and from where: Finder's own record of that (for Put Back) can't
/// be asked for, so the Trash page puts items back by this one. One `trashed<TAB>original` a line.
fn origins_file() -> Option<PathBuf> {
    let dir = PathBuf::from(std::env::var_os("HOME")?)
        .join("Library/Application Support/Routgenie Explorer");
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir.join("trash-origins.txt"))
}

fn read_origins() -> Vec<(String, String)> {
    let Some(file) = origins_file() else {
        return Vec::new();
    };
    std::fs::read_to_string(file)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .map(|(a, b)| (a.to_owned(), b.to_owned()))
        .collect()
}

fn write_origins(list: &[(String, String)]) {
    if let Some(file) = origins_file() {
        let text: String = list.iter().map(|(a, b)| format!("{a}\t{b}\n")).collect();
        let _ = std::fs::write(file, text);
    }
}

/// Notes that `original` is now in the Trash as `trashed`.
pub(super) fn record(trashed: &str, original: &Path) {
    let original = original.to_string_lossy();
    if trashed.contains(['\t', '\n']) || original.contains(['\t', '\n']) {
        return;
    }
    let mut list = read_origins();
    list.retain(|(t, _)| t != trashed);
    list.push((trashed.to_owned(), original.into_owned()));
    // Only what is likely still there matters: the latest few thousand.
    let skip = list.len().saturating_sub(5000);
    write_origins(&list[skip..]);
}

fn origin_of(trashed: &str) -> Option<PathBuf> {
    let trashed = trashed.trim_end_matches('/');
    read_origins()
        .into_iter()
        .rev()
        .find(|(t, _)| t.trim_end_matches('/') == trashed)
        .map(|(_, o)| PathBuf::from(o))
}

fn forget(trashed: &str) {
    let mut list = read_origins();
    list.retain(|(t, _)| t != trashed);
    write_origins(&list);
}

/// Finder moves `from` into folder `to` (it may read the Trash where Routgenie Explorer may not).
fn finder_move(from: &Path, to: &Path) -> Result<(), ShellError> {
    let q = |p: &Path| {
        let mut out = String::from("\"");
        for c in p.to_string_lossy().chars() {
            if c == '\\' || c == '"' {
                out.push('\\');
            }
            out.push(c);
        }
        out.push('"');
        out
    };
    let script = format!(
        "tell application \"Finder\" to move (POSIX file {} as alias) to (POSIX file {} as alias)",
        q(from),
        q(to)
    );
    let output = Command::new("osascript").arg("-e").arg(script).output()?;
    if output.status.success() {
        Ok(())
    } else {
        Err(io_error(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ))
    }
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
    let from = origin_of(&path.to_string_lossy())
        .and_then(|o| o.parent().map(Path::to_path_buf))
        .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
        .unwrap_or_default();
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

/// Moves `item` out of the Trash into folder `dest` under `name`.
fn move_out(item: &RecycledItem, dest: &Path, name: &str) -> Result<(), ShellError> {
    let from = Path::new(&item.now);
    let target = dest.join(name);
    if std::fs::symlink_metadata(&target).is_ok() {
        return Err(io_error(format!(
            "“{name}” already exists in {}",
            dest.display()
        )));
    }
    std::fs::create_dir_all(dest)?;
    if std::fs::rename(from, &target).is_ok() {
        return Ok(());
    }
    // Not allowed to touch the Trash directly: Finder is.
    finder_move(from, dest)?;
    let landed = dest.join(&item.name);
    if landed != target && std::fs::symlink_metadata(&landed).is_ok() {
        std::fs::rename(landed, target)?;
    }
    Ok(())
}

/// Puts the items back where they were trashed from; those Routgenie Explorer didn't trash, whose place is
/// unknown, go to the Desktop.
pub(super) fn put_back(items: &[RecycledItem]) -> Result<OpOutcome, ShellError> {
    let desktop = std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Desktop"));
    for item in items {
        let (dest, name) = match origin_of(&item.now) {
            Some(original) => (
                original.parent().map(Path::to_path_buf),
                original
                    .file_name()
                    .map_or_else(|| item.name.clone(), |n| n.to_string_lossy().into_owned()),
            ),
            None => (desktop.clone(), item.name.clone()),
        };
        let dest = dest.ok_or_else(|| io_error("no place to put it back".to_owned()))?;
        move_out(item, &dest, &name)?;
        forget(&item.now);
    }
    Ok(OpOutcome::Done)
}

/// Moves the items out of the Trash into `dest`, each under its own name.
pub(super) fn move_to(items: &[RecycledItem], dest: &Path) -> Result<OpOutcome, ShellError> {
    for item in items {
        move_out(item, dest, &item.name)?;
        forget(&item.now);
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
