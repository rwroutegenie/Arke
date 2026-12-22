//! [`Shell`] on macOS, first slice: places (home folders and volumes), opening and revealing in
//! Finder, the Trash, and the plain file operations. What isn't here yet (copy and move with
//! conflict handling, the system context menu, Quick Look, icons, the file clipboard) answers as
//! in `unported/shell.rs`: unsupported or nothing found.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use rust_i18n::t;

use crate::shell::{
    ClipboardFiles, FileOp, KnownFolder, OpOutcome, OpProgress, Place, PlaceKind, SettledOp, Shell,
    ShellError, ShellMenu, Undo, WallClock, WindowRef, short_time_text,
};

/// The clipboard's change count after Routgenie Explorer's last cut, if what it holds is that cut.
static CUT_AT: parking_lot::Mutex<Option<u32>> = parking_lot::Mutex::new(None);

/// `time` on the local clock; `None` before 1970 or out of the C library's range.
fn local(time: SystemTime) -> Option<routgenie_platform::macos::time::LocalTime> {
    let secs = time.duration_since(UNIX_EPOCH).ok()?.as_secs();
    routgenie_platform::macos::time::local_time(i64::try_from(secs).ok()?)
}

const fn wall(t: routgenie_platform::macos::time::LocalTime) -> WallClock {
    WallClock {
        year: t.year as i64,
        month: t.month,
        day: t.day,
        hour: t.hour,
        minute: t.minute,
    }
}

/// The operating system's shell.
#[derive(Default)]
pub(crate) struct SystemShell;

fn io_error(message: String) -> ShellError {
    ShellError::Io(std::io::Error::other(message))
}

/// Runs `program`, and fails with its error text when it exits unsuccessfully.
fn run(program: &str, args: &[&std::ffi::OsStr]) -> Result<(), ShellError> {
    let output = Command::new(program).args(args).output()?;
    if output.status.success() {
        return Ok(());
    }
    let text = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    Err(io_error(if text.is_empty() {
        format!("{program} failed")
    } else {
        text
    }))
}

/// `text` as an AppleScript string literal.
fn applescript_string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The programs that have something open on the volume at `root`.
fn holders(root: &Path) -> Vec<String> {
    let Ok(out) = Command::new("lsof")
        .arg("-w")
        .arg("-Fc")
        .arg("--")
        .arg(root)
        .output()
    else {
        return Vec::new();
    };
    let mut names: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| l.strip_prefix('c').map(str::to_owned))
        .collect();
    names.sort();
    names.dedup();
    names
}

/// Unmounts the volume at `root`. A volume that is busy is tried again for a moment, as Routgenie Explorer's own
/// watchers and readers let go of it; if only Routgenie Explorer is left holding it, it is unmounted anyway, and
/// if another program is, that one is named.
fn unmount(root: &Path) -> Result<(), ShellError> {
    let mut last = None;
    for attempt in 0..3 {
        if attempt > 0 {
            std::thread::sleep(std::time::Duration::from_millis(700));
        }
        match run("diskutil", &["unmount".as_ref(), root.as_os_str()])
            .or_else(|_| run("umount", &[root.as_os_str()]))
        {
            Ok(()) => return Ok(()),
            Err(e) => last = Some(e),
        }
    }
    let others: Vec<String> = holders(root)
        .into_iter()
        .filter(|name| !name.eq_ignore_ascii_case("routgenie"))
        .collect();
    if others.is_empty() {
        return run(
            "diskutil",
            &["unmount".as_ref(), "force".as_ref(), root.as_os_str()],
        );
    }
    let _ = last;
    Err(io_error(format!(
        "{} is in use by {}",
        root.display(),
        others.join(", ")
    )))
}

/// `text` for a POSIX shell, in single quotes.
fn sh_quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

/// Moves `paths` to the Trash through Finder, which keeps "Put Back" working there; Routgenie Explorer notes
/// where each item came from for its own Trash page.
fn move_to_trash(paths: &[PathBuf]) -> Result<(), ShellError> {
    for path in paths {
        let script = format!(
            "tell application \"Finder\"\nset gone to delete (POSIX file {} as alias)\nreturn POSIX path of (gone as alias)\nend tell",
            applescript_string(&path.to_string_lossy())
        );
        let output = Command::new("osascript").arg("-e").arg(script).output()?;
        if !output.status.success() {
            return Err(io_error(
                String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            ));
        }
        let trashed = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        if !trashed.is_empty() {
            super::trash::record(trashed.trim_end_matches('/'), path);
        }
    }
    Ok(())
}

fn delete_for_good(path: &Path) -> std::io::Result<()> {
    if std::fs::symlink_metadata(path)?.is_dir() {
        std::fs::remove_dir_all(path)
    } else {
        std::fs::remove_file(path)
    }
}

fn folder_places(home: &Path) -> Vec<Place> {
    let label = home.file_name().map_or_else(
        || t!("place.profile").into_owned(),
        |n| n.to_string_lossy().into_owned(),
    );
    let mut places = vec![Place {
        label,
        path: home.to_path_buf(),
        kind: PlaceKind::Folder(KnownFolder::Profile),
    }];
    let folders = [
        ("Desktop", "place.desktop", KnownFolder::Desktop),
        ("Downloads", "place.downloads", KnownFolder::Downloads),
        ("Documents", "place.documents", KnownFolder::Documents),
        ("Pictures", "place.pictures", KnownFolder::Pictures),
        ("Music", "place.music", KnownFolder::Music),
        ("Movies", "place.videos", KnownFolder::Videos),
    ];
    for (dir, label, known) in folders {
        let path = home.join(dir);
        if path.is_dir() {
            places.push(Place {
                label: t!(label).into_owned(),
                path,
                kind: PlaceKind::Folder(known),
            });
        }
    }
    places
}

/// Where network shares (SMB, NFS, AFP, WebDAV) are mounted, as `mount` lists them; read again
/// after a few seconds, since the list is asked for often.
fn network_mounts() -> Vec<PathBuf> {
    static CACHE: parking_lot::Mutex<Option<(std::time::Instant, Vec<PathBuf>)>> =
        parking_lot::Mutex::new(None);
    let mut cache = CACHE.lock();
    if let Some((at, mounts)) = cache.as_ref()
        && at.elapsed() < std::time::Duration::from_secs(3)
    {
        return mounts.clone();
    }
    let mounts: Vec<PathBuf> = Command::new("mount")
        .output()
        .map(|out| {
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .filter_map(|line| {
                    let (_, rest) = line.split_once(" on ")?;
                    let (point, info) = rest.rsplit_once(" (")?;
                    let kind = info.split(',').next()?.trim();
                    matches!(kind, "smbfs" | "nfs" | "afpfs" | "webdav" | "cifs")
                        .then(|| PathBuf::from(point))
                })
                .collect()
        })
        .unwrap_or_default();
    *cache = Some((std::time::Instant::now(), mounts.clone()));
    mounts
}

fn is_network_path(path: &Path) -> bool {
    network_mounts().iter().any(|m| path.starts_with(m))
}

/// The startup volume and what is mounted under `/Volumes`.
/// The folders the sync clients keep: OneDrive, Dropbox, Google Drive and the like live under
/// `~/Library/CloudStorage` (a link to the one in the home folder, if any, is the same place).
fn cloud_places() -> Vec<Place> {
    let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
        return Vec::new();
    };
    let mut roots: Vec<PathBuf> = std::fs::read_dir(home.join("Library/CloudStorage"))
        .map(|read| read.filter_map(Result::ok).map(|e| e.path()).collect())
        .unwrap_or_default();
    roots.sort();
    for legacy in ["Dropbox", "OneDrive"] {
        roots.push(home.join(legacy));
    }
    let mut places: Vec<Place> = Vec::new();
    for root in roots {
        let Ok(real) = std::fs::canonicalize(&root) else {
            continue;
        };
        if !real.is_dir() || places.iter().any(|p| p.path == real) {
            continue;
        }
        let name = real
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        places.push(Place {
            label: name.replacen('-', " - ", 1),
            path: real,
            kind: PlaceKind::Cloud,
        });
    }
    places
}

fn drive_places() -> Vec<Place> {
    let mut places = vec![Place {
        label: "Macintosh HD".to_owned(),
        path: PathBuf::from("/"),
        kind: PlaceKind::Drive {
            remote: false,
            space: None,
        },
    }];
    if let Ok(read) = std::fs::read_dir("/Volumes") {
        let mut volumes: Vec<PathBuf> = read.filter_map(Result::ok).map(|e| e.path()).collect();
        volumes.sort();
        for path in volumes {
            // The startup volume is listed there as a link to `/`.
            if std::fs::canonicalize(&path).is_ok_and(|real| real == Path::new("/"))
                || !path.is_dir()
            {
                continue;
            }
            let label = path
                .file_name()
                .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
            let remote = is_network_path(&path);
            places.push(Place {
                label,
                path,
                kind: PlaceKind::Drive {
                    remote,
                    space: None,
                },
            });
        }
    }
    places
}

/// The login item: a launch agent that starts the app in the background at every login, so the
/// ⌥E key is there even before the app was opened.
fn launch_agent_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from)?;
    Some(
        home.join("Library/LaunchAgents")
            .join("io.github.rwroutegenie.Routgenie.plist"),
    )
}

fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

impl Shell for SystemShell {
    fn set_autostart(&self, on: bool) -> Result<(), ShellError> {
        let Some(path) = launch_agent_path() else {
            return Ok(());
        };
        if !on {
            return match std::fs::remove_file(&path) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
                _ => Ok(()),
            };
        }
        let exe = std::env::current_exe()?;
        let plist = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
             <plist version=\"1.0\">\n<dict>\n\
             \t<key>Label</key>\n\t<string>io.github.rwroutegenie.Routgenie</string>\n\
             \t<key>ProgramArguments</key>\n\t<array>\n\t\t<string>{}</string>\n\t\t<string>--background</string>\n\t</array>\n\
             \t<key>RunAtLoad</key>\n\t<true/>\n\
             </dict>\n</plist>\n",
            xml_escape(&exe.to_string_lossy())
        );
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(&path, plist)?;
        Ok(())
    }

    fn load_places(&self) -> Vec<Place> {
        let mut places = std::env::var_os("HOME")
            .map(PathBuf::from)
            .map(|home| folder_places(&home))
            .unwrap_or_default();
        places.extend(cloud_places());
        places.extend(drive_places());
        places
    }

    /// Opens with the default app, as double-clicking in Finder does.
    fn open(&self, path: &Path, _sort: Option<routgenie_core::SortSpec>) -> Result<(), ShellError> {
        run("open", &[path.as_os_str()])
    }

    /// Environment variables aren't expanded here: the text stays as written.
    fn expand_env(&self, input: &str) -> String {
        input.to_owned()
    }

    fn format_time(&self, time: SystemTime) -> String {
        local(time).map_or_default(|t| {
            format!(
                "{:04}-{:02}-{:02} {:02}:{:02}",
                t.year, t.month, t.day, t.hour, t.minute
            )
        })
    }

    fn format_time_short(&self, time: SystemTime) -> String {
        let (Some(then), Some(now)) = (local(time), local(SystemTime::now())) else {
            return String::new();
        };
        short_time_text(wall(then), wall(now), |_| None)
    }

    fn local_parts(&self, time: SystemTime) -> Option<[u16; 6]> {
        let t = local(time)?;
        Some([
            u16::try_from(t.year).ok()?,
            u16::try_from(t.month).ok()?,
            u16::try_from(t.day).ok()?,
            u16::try_from(t.hour).ok()?,
            u16::try_from(t.minute).ok()?,
            u16::try_from(t.second).ok()?,
        ])
    }

    fn file_op(&self, op: &FileOp, _owner: Option<WindowRef>) -> Result<OpOutcome, ShellError> {
        match op {
            FileOp::Delete {
                paths,
                recycle: true,
            } => move_to_trash(paths)?,
            FileOp::Delete {
                paths,
                recycle: false,
            } => {
                for path in paths {
                    delete_for_good(path)?;
                }
            }
            FileOp::Rename { path, new_name } => {
                std::fs::rename(path, path.with_file_name(new_name))?;
            }
            FileOp::RenameMany { items } => {
                for (path, new_name) in items {
                    std::fs::rename(path, path.with_file_name(new_name))?;
                }
            }
            FileOp::NewFolder { parent, name } => std::fs::create_dir(parent.join(name))?,
            FileOp::NewFile { parent, name } => {
                std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(parent.join(name))?;
            }
            // Copy and move go through `file_op_settled`.
            FileOp::Copy { .. } | FileOp::Move { .. } => return Err(ShellError::Unsupported),
        }
        Ok(OpOutcome::Done)
    }

    fn file_op_settled(
        &self,
        op: &SettledOp,
        _owner: Option<WindowRef>,
        progress: &Arc<OpProgress>,
    ) -> (Result<OpOutcome, ShellError>, Option<Undo>) {
        super::file_ops::run_settled(self, op, progress)
    }

    fn undo(&self, undo: &Undo, _owner: Option<WindowRef>) -> Result<OpOutcome, ShellError> {
        super::file_ops::undo(self, undo, &Arc::new(OpProgress::default()))
    }

    fn undo_tracked(
        &self,
        undo: &Undo,
        _owner: Option<WindowRef>,
        progress: &Arc<OpProgress>,
    ) -> Result<OpOutcome, ShellError> {
        super::file_ops::undo(self, undo, progress)
    }

    fn set_clipboard_files(&self, files: &ClipboardFiles) -> Result<u32, ShellError> {
        let seq = routgenie_platform::macos::clipboard::set_files(&files.paths)
            .ok_or_else(|| io_error("the clipboard would not take the files".to_owned()))?;
        // Finder has no cut: the copy that was a cut is told apart by its change count.
        *CUT_AT.lock() = files.cut.then_some(seq);
        Ok(seq)
    }

    fn clipboard_files(&self) -> Result<Option<(ClipboardFiles, u32)>, ShellError> {
        let Some(paths) = routgenie_platform::macos::clipboard::files() else {
            return Ok(None);
        };
        let seq = routgenie_platform::macos::clipboard::change_count();
        let cut = *CUT_AT.lock() == Some(seq);
        Ok(Some((ClipboardFiles { paths, cut }, seq)))
    }

    fn clear_clipboard_if(&self, seq: u32) {
        if routgenie_platform::macos::clipboard::change_count() == seq {
            routgenie_platform::macos::clipboard::clear();
        }
    }

    fn clipboard_seq(&self) -> u32 {
        routgenie_platform::macos::clipboard::change_count()
    }

    fn clipboard_has_files(&self) -> bool {
        routgenie_platform::macos::clipboard::has_files()
    }

    fn clipboard_has_data(&self) -> bool {
        routgenie_platform::macos::clipboard::has_data()
    }

    fn clipboard_data(&self) -> Result<Option<crate::shell::ClipboardData>, ShellError> {
        use crate::shell::ClipboardData;
        let clipboard = routgenie_platform::macos::clipboard::png();
        if let Some(png) = clipboard {
            return Ok(Some(ClipboardData::Png(png)));
        }
        Ok(routgenie_platform::macos::clipboard::text().map(ClipboardData::Text))
    }

    /// Everything outside `/Volumes` is on the startup disk; volumes could be shares, so they
    /// aren't counted until their file system is read.
    fn is_local_disk(&self, path: &Path) -> bool {
        !path.starts_with("/Volumes") || !is_network_path(path)
    }

    fn is_fixed_disk(&self, path: &Path) -> bool {
        !path.starts_with("/Volumes")
    }

    /// The icon Finder shows for the file or folder.
    fn file_icon(&self, path: &Path, size: u32) -> Option<routgenie_core::thumbs::Thumbnail> {
        routgenie_platform::macos::icons::file_icon(path, size)
    }

    /// The icon Finder shows for the type, from no file.
    fn type_icon(&self, ext: &str, px: u32) -> Option<routgenie_core::thumbs::Thumbnail> {
        routgenie_platform::macos::icons::type_icon(ext, px)
    }

    /// Quick Look's thumbnail: a video's frame, and what it makes for documents, fonts and more.
    fn video_thumbnail(
        &self,
        path: &Path,
        max_side: u32,
    ) -> Result<Option<routgenie_core::thumbs::Thumbnail>, ShellError> {
        debug_assert!(!routgenie_core::fs::is_ui_thread());
        Ok(routgenie_platform::macos::quicklook::thumbnail(
            path, max_side,
        ))
    }

    /// A PDF page, drawn by CoreGraphics.
    fn render_pdf(
        &self,
        path: &Path,
        page: u32,
        max: (u32, u32),
    ) -> Result<crate::shell::PdfRender, ShellError> {
        debug_assert!(!routgenie_core::fs::is_ui_thread());
        routgenie_platform::macos::quicklook::render_pdf(path, page, max)
            .ok_or_else(|| io_error("the PDF could not be drawn".to_owned()))
    }

    /// Open With, Get Info and Open in Terminal (`menu.rs`).
    fn shell_menu(
        &self,
        paths: &[PathBuf],
        background: bool,
        _extended: bool,
    ) -> Result<ShellMenu, ShellError> {
        debug_assert!(!routgenie_core::fs::is_ui_thread());
        Ok(super::menu::read(paths, background))
    }

    fn invoke_shell_menu(
        &self,
        session: u64,
        id: u32,
        _client_point: (i32, i32),
        _owner: Option<WindowRef>,
    ) -> Result<(), ShellError> {
        super::menu::invoke(session, id)
    }

    fn release_shell_menu(&self, session: u64) {
        super::menu::release(session);
    }

    fn recycle_bin(
        &self,
        found: &mut dyn FnMut(Vec<crate::shell::RecycledItem>) -> bool,
    ) -> Result<(), ShellError> {
        super::trash::list(found)
    }

    fn recycle_restore(
        &self,
        items: &[crate::shell::RecycledItem],
        _owner: Option<WindowRef>,
    ) -> Result<OpOutcome, ShellError> {
        super::trash::put_back(items)
    }

    fn recycle_restore_to(
        &self,
        items: &[crate::shell::RecycledItem],
        dest: &Path,
        _owner: Option<WindowRef>,
    ) -> Result<OpOutcome, ShellError> {
        super::trash::move_to(items, dest)
    }

    fn recycle_purge(
        &self,
        items: &[crate::shell::RecycledItem],
        progress: &OpProgress,
    ) -> Result<OpOutcome, ShellError> {
        super::trash::purge(items, progress)
    }

    fn open_terminal(&self, dir: &Path) -> Result<(), ShellError> {
        run(
            "open",
            &["-a".as_ref(), "Terminal".as_ref(), dir.as_os_str()],
        )
    }

    /// A command typed in the path bar: run in a Terminal window, in `dir`.
    fn run_in(&self, command_line: &str, dir: &Path) -> Result<(), ShellError> {
        let line = format!(
            "cd {} && {}",
            sh_quote(&dir.to_string_lossy()),
            command_line
        );
        let script = format!(
            "tell application \"Terminal\"\nactivate\ndo script {}\nend tell",
            applescript_string(&line)
        );
        run("osascript", &["-e".as_ref(), script.as_ref()])
    }

    fn run_with_files(&self, program: &Path, files: &[PathBuf]) -> Result<(), ShellError> {
        Command::new("open")
            .arg("-a")
            .arg(program)
            .args(files)
            .spawn()?;
        Ok(())
    }

    /// "Open with" › Other…: Finder's own application chooser.
    fn choose_app(&self, path: &Path, _owner: Option<WindowRef>) -> Result<(), ShellError> {
        let output = Command::new("osascript")
            .arg("-e")
            .arg("POSIX path of (choose application with prompt \"Open with:\" as alias)")
            .output()?;
        if !output.status.success() {
            // Cancelled.
            return Ok(());
        }
        let app = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        if app.is_empty() {
            return Ok(());
        }
        Command::new("open").arg("-a").arg(app).arg(path).spawn()?;
        Ok(())
    }

    /// "Change default app": Finder's application chooser; the pick becomes the app that opens
    /// this type of file, through Launch Services.
    fn set_default_app(&self, path: &Path, _owner: Option<WindowRef>) -> Result<(), ShellError> {
        let output = Command::new("osascript")
            .arg("-e")
            .arg("POSIX path of (choose application with prompt \"Open files of this type with:\" as alias)")
            .output()?;
        if !output.status.success() {
            // Cancelled.
            return Ok(());
        }
        let app = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        if app.is_empty() {
            return Ok(());
        }
        let read = |name: &str, target: &str| -> String {
            Command::new("mdls")
                .args(["-raw", "-name", name, target])
                .output()
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
                .unwrap_or_default()
        };
        let uti = read("kMDItemContentType", &path.to_string_lossy());
        let bundle = read("kMDItemCFBundleIdentifier", &app);
        let missing = |s: &str| s.is_empty() || s == "(null)";
        if missing(&uti) || missing(&bundle) {
            return Err(std::io::Error::other(
                "the type of this file or the app could not be read",
            )
            .into());
        }
        let script = format!(
            "ObjC.import('CoreServices'); $.LSSetDefaultRoleHandlerForContentType($('{}'), 0xFFFFFFFF, $('{}'))",
            uti.replace('\'', ""),
            bundle.replace('\'', "")
        );
        let done = Command::new("osascript")
            .args(["-l", "JavaScript", "-e", &script])
            .output()?;
        if !done.status.success() {
            return Err(std::io::Error::other(
                String::from_utf8_lossy(&done.stderr).trim().to_owned(),
            )
            .into());
        }
        Ok(())
    }

    fn type_apps(&self, path: &Path, icon_px: u32) -> Vec<crate::shell::TypeApp> {
        routgenie_platform::macos::apps::apps_for(path)
            .into_iter()
            .map(|app| crate::shell::TypeApp {
                id: app.path.to_string_lossy().into_owned(),
                name: if app.default {
                    format!("{} (default)", app.name)
                } else {
                    app.name.clone()
                },
                icon: routgenie_platform::macos::icons::file_icon(&app.path, icon_px),
            })
            .collect()
    }

    fn open_with_type_app(&self, path: &Path, id: &str) -> Result<bool, ShellError> {
        if !Path::new(id).exists() {
            return Ok(false);
        }
        Command::new("open").arg("-a").arg(id).arg(path).spawn()?;
        Ok(true)
    }

    fn create_shortcuts(
        &self,
        sources: &[PathBuf],
        dest: &Path,
    ) -> Result<Vec<PathBuf>, ShellError> {
        let mut made = Vec::new();
        for source in sources {
            let script = format!(
                "tell application \"Finder\" to make new alias file to (POSIX file {} as alias) at (POSIX file {} as alias)\nPOSIX path of (result as alias)",
                applescript_string(&source.to_string_lossy()),
                applescript_string(&dest.to_string_lossy()),
            );
            let output = Command::new("osascript").arg("-e").arg(script).output()?;
            if !output.status.success() {
                return Err(io_error(
                    String::from_utf8_lossy(&output.stderr).trim().to_owned(),
                ));
            }
            let text = String::from_utf8_lossy(&output.stdout).trim().to_owned();
            made.push(PathBuf::from(text.trim_end_matches('/')));
        }
        Ok(made)
    }

    /// Where a symbolic link points.
    fn shortcut_target(&self, path: &Path) -> Option<(PathBuf, bool)> {
        let target = std::fs::canonicalize(path).ok()?;
        let dir = target.is_dir();
        Some((target, dir))
    }

    fn eject_drive(&self, root: &Path) -> Result<(), ShellError> {
        if is_network_path(root) {
            return unmount(root);
        }
        run("diskutil", &["eject".as_ref(), root.as_os_str()])
            .or_else(|_| run("diskutil", &["unmount".as_ref(), root.as_os_str()]))
            .or_else(|_| unmount(root))
    }

    /// Disconnects a share.
    fn net_disconnect(&self, drive: &Path) -> Result<(), ShellError> {
        unmount(drive)
    }

    fn ejects_with_windows(&self) -> bool {
        false
    }

    /// A volume under /Volumes other than the startup disk.
    fn is_ejectable(&self, root: &Path) -> bool {
        root.starts_with("/Volumes")
            && std::fs::canonicalize(root).is_ok_and(|p| p != Path::new("/"))
    }

    /// Erasing a disk is Disk Utility's.
    fn format_drive(&self, _root: &Path, _owner: Option<WindowRef>) -> Result<(), ShellError> {
        run("open", &["-a".as_ref(), "Disk Utility".as_ref()])
    }

    /// Mounts an SMB share the way Finder's Connect to Server does; it appears in /Volumes.
    fn net_connect(&self, request: &crate::shell::NetConnect) -> Result<Option<u32>, ShellError> {
        let text = request.share.to_string_lossy().replace('\\', "/");
        let address = format!("smb://{}", text.trim_start_matches('/'));
        let mut script = format!("mount volume {}", applescript_string(&address));
        if let Some((user, password)) = &request.credentials {
            script.push_str(&format!(
                " as user name {} with password {}",
                applescript_string(user),
                applescript_string(password)
            ));
        }
        // The script goes in on stdin, so a password is never on a command line.
        let mut child = Command::new("osascript")
            .arg("-")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(script.as_bytes())?;
        }
        let output = child.wait_with_output()?;
        if output.status.success() {
            Ok(None)
        } else {
            let text = String::from_utf8_lossy(&output.stderr);
            // "execution error: ... (-1)": the part before the code.
            let reason = text
                .split("execution error:")
                .nth(1)
                .unwrap_or(&text)
                .trim()
                .to_owned();
            Err(io_error(reason))
        }
    }

    fn disk_spaces(&self, roots: &[PathBuf]) -> Vec<(PathBuf, (u64, u64))> {
        roots
            .iter()
            .filter_map(|root| {
                let out = Command::new("df").arg("-k").arg(root).output().ok()?;
                let text = String::from_utf8_lossy(&out.stdout);
                let line = text.lines().nth(1)?;
                let cols: Vec<&str> = line.split_whitespace().collect();
                let total: u64 = cols.get(1)?.parse().ok()?;
                let free: u64 = cols.get(3)?.parse().ok()?;
                Some((root.clone(), (free * 1024, total * 1024)))
            })
            .collect()
    }

    /// What "New" in a folder offers: Finder has no such menu, so the usual document types.
    fn new_file_types(&self) -> crate::shell::NewTypes {
        use crate::shell::{NewFill, NewType};
        let make = |ext: &str, label: &str, name: &str, fill: NewFill| NewType {
            ext: ext.to_owned(),
            label: label.to_owned(),
            item_name: Some(name.to_owned()),
            fill,
            rename: true,
            icon: None,
        };
        crate::shell::NewTypes {
            types: vec![
                make(".html", "HTML Document", "untitled", NewFill::Data(b"<!DOCTYPE html>\n<html>\n<head><meta charset=\"utf-8\"><title></title></head>\n<body>\n</body>\n</html>\n".to_vec())),
                make(".json", "JSON File", "untitled", NewFill::Data(b"{}\n".to_vec())),
                make(".md", "Markdown Document", "untitled", NewFill::Empty),
                make(".rtf", "Rich Text Document", "untitled", NewFill::Data(b"{\\rtf1\\ansi\\deff0 {\\fonttbl{\\f0 Helvetica;}}\\f0\\fs24 }".to_vec())),
                make(".txt", "Plain Text Document", "untitled", NewFill::Empty),
            ],
            shortcut: None,
        }
    }

    fn fill_new_file(&self, path: &Path, fill: &crate::shell::NewFill) -> Result<(), ShellError> {
        match fill {
            crate::shell::NewFill::Data(bytes) => std::fs::write(path, bytes)?,
            crate::shell::NewFill::Template(template) => {
                std::fs::copy(template, path)?;
            }
            crate::shell::NewFill::Empty | crate::shell::NewFill::Command(_) => {}
        }
        Ok(())
    }

    /// "More options" holds what Finder's menu has beyond Routgenie Explorer's own: for items, not a folder's
    /// empty space.
    fn has_shell_menu(&self, items: &[(PathBuf, bool)], background: bool) -> bool {
        !background && !items.is_empty()
    }

    fn set_clipboard_text(&self, text: &str) -> Result<(), ShellError> {
        let mut child = Command::new("pbcopy").stdin(Stdio::piped()).spawn()?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(text.as_bytes())?;
        }
        child.wait()?;
        Ok(())
    }

    /// Shows the item in a Finder window (`select`), or opens its folder.
    fn reveal_in_explorer(&self, path: &Path, select: bool) -> Result<(), ShellError> {
        if select {
            run("open", &["-R".as_ref(), path.as_os_str()])
        } else {
            run("open", &[path.as_os_str()])
        }
    }

    /// No ANSI code page here: the bytes are read as UTF-8.
    fn decode_ansi(&self, bytes: &[u8]) -> String {
        String::from_utf8_lossy(bytes).into_owned()
    }
}
