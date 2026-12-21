//! Copy, move and undo on macOS. Name conflicts are settled with the user before
//! (`explorer/conflicts.rs`) and the progress center draws the progress, so nothing here shows a
//! window. Copies go through `ditto`, which keeps extended attributes, resource forks and
//! permissions; a move is a rename, and across volumes a copy followed by removing the source.

use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use crate::shell::{
    FileOp, Landing, OpOutcome, OpProgress, Placed, PutBack, SettledOp, ShellError, Undo,
};

/// `EXDEV`: a rename across volumes.
const CROSS_VOLUME: i32 = 18;

fn copy_item(from: &Path, to: &Path) -> io::Result<()> {
    let output = Command::new("ditto").arg(from).arg(to).output()?;
    if output.status.success() {
        return Ok(());
    }
    let text = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    Err(io::Error::other(if text.is_empty() {
        "ditto failed".to_owned()
    } else {
        text
    }))
}

fn remove(path: &Path) -> io::Result<()> {
    if std::fs::symlink_metadata(path)?.is_dir() {
        std::fs::remove_dir_all(path)
    } else {
        std::fs::remove_file(path)
    }
}

/// The name Finder gives a copy beside its source: "a copy.txt", then "a copy 2.txt".
fn duplicate_target(folder: &Path, source: &Path) -> Option<PathBuf> {
    let name = source.file_name()?.to_string_lossy().into_owned();
    let (stem, ext) = match name.rfind('.') {
        Some(dot) if dot > 0 => (&name[..dot], &name[dot..]),
        _ => (name.as_str(), ""),
    };
    let first = folder.join(format!("{stem} copy{ext}"));
    if std::fs::symlink_metadata(&first).is_err() {
        return Some(first);
    }
    (2..10_000)
        .map(|n| folder.join(format!("{stem} copy {n}{ext}")))
        .find(|path| std::fs::symlink_metadata(path).is_err())
}

/// Where `item` lands.
fn target_of(item: &Placed) -> Option<PathBuf> {
    match &item.landing {
        Landing::Duplicate => duplicate_target(&item.folder, &item.source),
        _ => item.target(),
    }
}

/// Runs `op`: a copy or move whose conflicts were settled, or one of the plain operations.
/// Background thread.
pub(super) fn run_settled(
    shell: &impl crate::shell::Shell,
    op: &SettledOp,
    progress: &Arc<OpProgress>,
) -> (Result<OpOutcome, ShellError>, Option<Undo>) {
    debug_assert!(
        !routgenie_core::fs::is_ui_thread(),
        "file operations must not run on the UI thread"
    );
    let moving = match &op.op {
        FileOp::Copy { .. } => false,
        FileOp::Move { .. } => true,
        plain => return run_plain(shell, plain),
    };

    let mut put_back = Vec::new();
    let mut created = Vec::new();
    let mut outcome = Ok(OpOutcome::Done);
    for item in &op.items {
        if progress.cancel.load(Ordering::Relaxed) {
            outcome = Ok(OpOutcome::Cancelled);
            break;
        }
        let Some(target) = target_of(item) else {
            outcome = Err(ShellError::Io(io::Error::other("no name for the copy")));
            break;
        };
        if target == item.source && item.landing != Landing::Duplicate {
            continue;
        }
        let done = (|| -> io::Result<()> {
            if item.landing == Landing::Replaces && std::fs::symlink_metadata(&target).is_ok() {
                remove(&target)?;
            }
            if moving {
                match std::fs::rename(&item.source, &target) {
                    Err(e) if e.raw_os_error() == Some(CROSS_VOLUME) => {
                        copy_item(&item.source, &target)?;
                        remove(&item.source)?;
                    }
                    other => other?,
                }
            } else {
                copy_item(&item.source, &target)?;
            }
            Ok(())
        })();
        match done {
            Ok(()) => {
                progress.done.fetch_add(1, Ordering::Relaxed);
                if moving {
                    if let (Some(parent), Some(name)) =
                        (item.source.parent(), item.source.file_name())
                    {
                        put_back.push(PutBack {
                            now: target.to_string_lossy().into_owned(),
                            parent: parent.to_path_buf(),
                            name: name.to_string_lossy().into_owned(),
                        });
                    }
                } else {
                    created.push(target);
                }
            }
            Err(error) => {
                outcome = Err(ShellError::Io(error));
                break;
            }
        }
    }
    if moving && !matches!(outcome, Err(_)) {
        // Folders whose items were moved one by one into folders of the same name: removed once
        // empty, deepest first.
        for folder in &op.emptied {
            let _ = std::fs::remove_dir(folder);
        }
    }
    let undo = if moving {
        (!put_back.is_empty()).then(|| Undo::PutBack(put_back))
    } else {
        (!created.is_empty()).then(|| Undo::Remove(created))
    };
    (outcome, undo)
}

/// A delete, rename, or new folder or file, with what undoes it where that is known.
fn run_plain(
    shell: &impl crate::shell::Shell,
    op: &FileOp,
) -> (Result<OpOutcome, ShellError>, Option<Undo>) {
    let result = shell.file_op(op, None);
    if result.is_err() {
        return (result, None);
    }
    let undo = match op {
        FileOp::Rename { path, new_name } => {
            let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
                return (result, None);
            };
            Some(Undo::PutBack(vec![PutBack {
                now: parent.join(new_name).to_string_lossy().into_owned(),
                parent: parent.to_path_buf(),
                name: name.to_string_lossy().into_owned(),
            }]))
        }
        FileOp::NewFolder { parent, name } | FileOp::NewFile { parent, name } => {
            Some(Undo::Remove(vec![parent.join(name)]))
        }
        _ => None,
    };
    (result, undo)
}

/// Undoes an operation: puts items back, or takes away the items it made (to the Trash, so
/// they are still recoverable). Background thread.
pub(super) fn undo(
    shell: &impl crate::shell::Shell,
    undo: &Undo,
    progress: &Arc<OpProgress>,
) -> Result<OpOutcome, ShellError> {
    debug_assert!(
        !routgenie_core::fs::is_ui_thread(),
        "undo must not run on the UI thread"
    );
    match undo {
        Undo::PutBack(items) => {
            for item in items {
                if progress.cancel.load(Ordering::Relaxed) {
                    return Ok(OpOutcome::Cancelled);
                }
                std::fs::rename(&item.now, item.parent.join(&item.name))?;
                progress.done.fetch_add(1, Ordering::Relaxed);
            }
        }
        Undo::Remove(paths) => {
            return shell.file_op(
                &FileOp::Delete {
                    paths: paths.clone(),
                    recycle: true,
                },
                None,
            );
        }
    }
    Ok(OpOutcome::Done)
}
