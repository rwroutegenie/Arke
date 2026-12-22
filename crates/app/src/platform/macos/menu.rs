//! "More options" on macOS: what Finder's context menu has that Routgenie Explorer's own doesn't: Open With
//! (the apps that can open the items), Get Info and, for a folder, Open in Terminal. Finder's
//! Services and Quick Actions need a window to draw in and aren't offered yet.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use parking_lot::Mutex;

use crate::shell::{ShellError, ShellMenu, ShellMenuEntry};

/// What an entry does.
#[derive(Clone, Debug)]
enum Action {
    /// Opens `files` with the app bundle `app`.
    OpenWith { app: PathBuf, files: Vec<PathBuf> },
    /// Shows Finder's information window for each item.
    GetInfo(Vec<PathBuf>),
    /// Opens a Terminal window in the folder.
    Terminal(PathBuf),
    /// Quick Look's preview window.
    QuickLook(Vec<PathBuf>),
    /// Copies each item beside itself, as Finder's Duplicate does.
    Duplicate(Vec<PathBuf>),
    /// Makes a Finder alias beside each item.
    Alias(Vec<PathBuf>),
}

/// The menus read and not yet used or released: their session and what their entries do, in the
/// order of the entries' numbers.
static SESSIONS: Mutex<Vec<(u64, Vec<Action>)>> = Mutex::new(Vec::new());
static NEXT_SESSION: AtomicU64 = AtomicU64::new(1);
/// How many menus are kept at once: a menu closed without a choice is released, but a missed
/// release must not pile up.
const KEPT: usize = 16;

fn item(
    id: usize,
    label: &str,
    icon: Option<routgenie_core::thumbs::Thumbnail>,
    default: bool,
) -> ShellMenuEntry {
    ShellMenuEntry::Item {
        id: u32::try_from(id).unwrap_or(u32::MAX),
        verb: None,
        label: label.to_owned(),
        access: None,
        enabled: true,
        checked: false,
        default,
        icon,
    }
}

/// Reads the menu for `paths`; with `background` that is one folder and its empty space.
pub(super) fn read(paths: &[PathBuf], background: bool) -> ShellMenu {
    let mut actions: Vec<Action> = Vec::new();
    let mut entries: Vec<ShellMenuEntry> = Vec::new();

    // Open With, Get Info (Properties) and Open in Terminal are in Routgenie Explorer's own menu; here are the
    // rest of what Finder's menu has.
    if !paths.is_empty() && !background {
        actions.push(Action::QuickLook(paths.to_vec()));
        entries.push(item(actions.len() - 1, "Quick Look", None, false));
        entries.push(ShellMenuEntry::Separator);
        actions.push(Action::Duplicate(paths.to_vec()));
        entries.push(item(actions.len() - 1, "Duplicate", None, false));
        actions.push(Action::Alias(paths.to_vec()));
        entries.push(item(actions.len() - 1, "Make Alias", None, false));
    }

    let session = NEXT_SESSION.fetch_add(1, Ordering::Relaxed);
    let mut kept = SESSIONS.lock();
    kept.push((session, actions));
    if kept.len() > KEPT {
        kept.remove(0);
    }
    drop(kept);
    ShellMenu {
        session,
        entries: crate::shell::tidy_separators(entries),
        partial: false,
        filling: Vec::new(),
    }
}

/// Forgets the menu `session`.
pub(super) fn release(session: u64) {
    SESSIONS.lock().retain(|(s, _)| *s != session);
}

fn finder_info_script(path: &Path) -> String {
    let mut quoted = String::from("\"");
    for c in path.to_string_lossy().chars() {
        if c == '\\' || c == '"' {
            quoted.push('\\');
        }
        quoted.push(c);
    }
    quoted.push('"');
    format!(
        "tell application \"Finder\"\nactivate\nopen information window of (POSIX file {quoted} as alias)\nend tell"
    )
}

/// Runs entry `id` of menu `session`, which is released.
pub(super) fn invoke(session: u64, id: u32) -> Result<(), ShellError> {
    let action = {
        let mut kept = SESSIONS.lock();
        let at = kept.iter().position(|(s, _)| *s == session);
        let (_, actions) = at.map(|i| kept.remove(i)).ok_or(ShellError::Unsupported)?;
        usize::try_from(id)
            .ok()
            .and_then(|i| actions.into_iter().nth(i))
            .ok_or(ShellError::Unsupported)?
    };
    match action {
        Action::OpenWith { app, files } => {
            Command::new("open")
                .arg("-a")
                .arg(app)
                .args(files)
                .spawn()?;
        }
        Action::GetInfo(files) => {
            for file in files {
                Command::new("osascript")
                    .arg("-e")
                    .arg(finder_info_script(&file))
                    .spawn()?;
            }
        }
        Action::QuickLook(files) => {
            Command::new("qlmanage")
                .arg("-p")
                .args(files)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()?;
        }
        Action::Duplicate(files) => {
            for file in files {
                duplicate(&file)?;
            }
        }
        Action::Alias(files) => {
            for file in files {
                make_alias(&file)?;
            }
        }
        Action::Terminal(folder) => {
            Command::new("open")
                .args(["-a", "Terminal"])
                .arg(folder)
                .spawn()?;
        }
    }
    Ok(())
}

/// Finder's name for a copy: "name copy.ext", then "name copy 2.ext".
fn copy_name(path: &Path) -> PathBuf {
    let dir = path.parent().unwrap_or_else(|| Path::new("."));
    let stem = path
        .file_stem()
        .map_or_else(String::new, |s| s.to_string_lossy().into_owned());
    let ext = path
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    let mut n = 1;
    loop {
        let name = if n == 1 {
            format!("{stem} copy{ext}")
        } else {
            format!("{stem} copy {n}{ext}")
        };
        let candidate = dir.join(name);
        if std::fs::symlink_metadata(&candidate).is_err() {
            return candidate;
        }
        n += 1;
    }
}

/// Copies `path` beside itself under a new name (`ditto` keeps what Finder's copy keeps).
pub(super) fn duplicate(path: &Path) -> Result<(), ShellError> {
    let to = copy_name(path);
    let status = Command::new("ditto").arg(path).arg(&to).status()?;
    if status.success() {
        Ok(())
    } else {
        Err(ShellError::Io(std::io::Error::other("ditto failed")))
    }
}

/// Makes a Finder alias to `path` in its folder.
pub(super) fn make_alias(path: &Path) -> Result<(), ShellError> {
    let script = format!(
        "tell application \"Finder\" to make new alias file to (POSIX file {q} as alias) at (POSIX file {d} as alias)",
        q = quote(path),
        d = quote(path.parent().unwrap_or_else(|| Path::new("/"))),
    );
    let output = Command::new("osascript").arg("-e").arg(script).output()?;
    if output.status.success() {
        Ok(())
    } else {
        Err(ShellError::Io(std::io::Error::other(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        )))
    }
}

fn quote(path: &Path) -> String {
    let mut out = String::from("\"");
    for c in path.to_string_lossy().chars() {
        if c == '\\' || c == '"' {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('"');
    out
}

/// Shows Finder's information window for each of `paths`.
pub(super) fn get_info(paths: &[PathBuf]) -> Result<(), ShellError> {
    for path in paths {
        Command::new("osascript")
            .arg("-e")
            .arg(finder_info_script(path))
            .spawn()?;
    }
    Ok(())
}
