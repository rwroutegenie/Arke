//! "More options" on macOS: what Finder's context menu has that Arke's own doesn't: Open With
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
}

/// The menus read and not yet used or released: their session and what their entries do, in the
/// order of the entries' numbers.
static SESSIONS: Mutex<Vec<(u64, Vec<Action>)>> = Mutex::new(Vec::new());
static NEXT_SESSION: AtomicU64 = AtomicU64::new(1);
/// How many menus are kept at once: a menu closed without a choice is released, but a missed
/// release must not pile up.
const KEPT: usize = 16;

fn item(id: usize, label: &str, icon: Option<arke_core::thumbs::Thumbnail>, default: bool) -> ShellMenuEntry {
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

    let all_files = !paths.is_empty() && paths.iter().all(|p| !p.is_dir());
    if all_files && !background {
        let apps = arke_platform::macos::apps::apps_for(&paths[0]);
        let children: Vec<ShellMenuEntry> = apps
            .iter()
            .map(|app| {
                actions.push(Action::OpenWith {
                    app: app.path.clone(),
                    files: paths.to_vec(),
                });
                let label = if app.default {
                    format!("{} (default)", app.name)
                } else {
                    app.name.clone()
                };
                item(
                    actions.len() - 1,
                    &label,
                    arke_platform::macos::icons::file_icon(&app.path, 32),
                    app.default,
                )
            })
            .collect();
        if !children.is_empty() {
            entries.push(ShellMenuEntry::Submenu {
                label: "Open With".to_owned(),
                access: None,
                enabled: true,
                icon: None,
                children,
                lazy: None,
            });
        }
    }
    if !paths.is_empty() {
        actions.push(Action::GetInfo(paths.to_vec()));
        entries.push(item(actions.len() - 1, "Get Info", None, false));
    }
    if let [folder] = paths
        && (background || folder.is_dir())
    {
        actions.push(Action::Terminal(folder.clone()));
        entries.push(item(actions.len() - 1, "Open in Terminal", None, false));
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
        Action::Terminal(folder) => {
            Command::new("open")
                .args(["-a", "Terminal"])
                .arg(folder)
                .spawn()?;
        }
    }
    Ok(())
}
