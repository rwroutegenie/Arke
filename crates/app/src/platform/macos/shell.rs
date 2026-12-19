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

/// The clipboard's change count after Arke's last cut, if what it holds is that cut.
static CUT_AT: parking_lot::Mutex<Option<u32>> = parking_lot::Mutex::new(None);

/// `time` on the local clock; `None` before 1970 or out of the C library's range.
fn local(time: SystemTime) -> Option<arke_platform::macos::time::LocalTime> {
    let secs = time.duration_since(UNIX_EPOCH).ok()?.as_secs();
    arke_platform::macos::time::local_time(i64::try_from(secs).ok()?)
}

const fn wall(t: arke_platform::macos::time::LocalTime) -> WallClock {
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

/// Moves `paths` to the Trash through Finder, which keeps "Put Back" working.
fn move_to_trash(paths: &[PathBuf]) -> Result<(), ShellError> {
    for path in paths {
        let script = format!(
            "tell application \"Finder\" to delete (POSIX file {} as alias)",
            applescript_string(&path.to_string_lossy())
        );
        run("osascript", &["-e".as_ref(), script.as_ref()])?;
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

/// The startup volume and what is mounted under `/Volumes`.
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
            places.push(Place {
                label,
                path,
                kind: PlaceKind::Drive {
                    remote: false,
                    space: None,
                },
            });
        }
    }
    places
}

impl Shell for SystemShell {
    fn load_places(&self) -> Vec<Place> {
        let mut places = std::env::var_os("HOME")
            .map(PathBuf::from)
            .map(|home| folder_places(&home))
            .unwrap_or_default();
        places.extend(drive_places());
        places
    }

    /// Opens with the default app, as double-clicking in Finder does.
    fn open(&self, path: &Path, _sort: Option<arke_core::SortSpec>) -> Result<(), ShellError> {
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
        let seq = arke_platform::macos::clipboard::set_files(&files.paths)
            .ok_or_else(|| io_error("the clipboard would not take the files".to_owned()))?;
        // Finder has no cut: the copy that was a cut is told apart by its change count.
        *CUT_AT.lock() = files.cut.then_some(seq);
        Ok(seq)
    }

    fn clipboard_files(&self) -> Result<Option<(ClipboardFiles, u32)>, ShellError> {
        let Some(paths) = arke_platform::macos::clipboard::files() else {
            return Ok(None);
        };
        let seq = arke_platform::macos::clipboard::change_count();
        let cut = *CUT_AT.lock() == Some(seq);
        Ok(Some((ClipboardFiles { paths, cut }, seq)))
    }

    fn clear_clipboard_if(&self, seq: u32) {
        if arke_platform::macos::clipboard::change_count() == seq {
            arke_platform::macos::clipboard::clear();
        }
    }

    fn clipboard_seq(&self) -> u32 {
        arke_platform::macos::clipboard::change_count()
    }

    fn clipboard_has_files(&self) -> bool {
        arke_platform::macos::clipboard::has_files()
    }

    fn clipboard_has_data(&self) -> bool {
        arke_platform::macos::clipboard::has_data()
    }

    fn clipboard_data(&self) -> Result<Option<crate::shell::ClipboardData>, ShellError> {
        use crate::shell::ClipboardData;
        let clipboard = arke_platform::macos::clipboard::png();
        if let Some(png) = clipboard {
            return Ok(Some(ClipboardData::Png(png)));
        }
        Ok(arke_platform::macos::clipboard::text().map(ClipboardData::Text))
    }

    /// Everything outside `/Volumes` is on the startup disk; volumes could be shares, so they
    /// aren't counted until their file system is read.
    fn is_local_disk(&self, path: &Path) -> bool {
        !path.starts_with("/Volumes")
    }

    fn is_fixed_disk(&self, path: &Path) -> bool {
        !path.starts_with("/Volumes")
    }

    /// The icon Finder shows for the file or folder.
    fn file_icon(&self, path: &Path, size: u32) -> Option<arke_core::thumbs::Thumbnail> {
        arke_platform::macos::icons::file_icon(path, size)
    }

    /// The icon Finder shows for the type, from no file.
    fn type_icon(&self, ext: &str, px: u32) -> Option<arke_core::thumbs::Thumbnail> {
        arke_platform::macos::icons::type_icon(ext, px)
    }

    /// Quick Look's thumbnail: a video's frame, and what it makes for documents, fonts and more.
    fn video_thumbnail(
        &self,
        path: &Path,
        max_side: u32,
    ) -> Result<Option<arke_core::thumbs::Thumbnail>, ShellError> {
        debug_assert!(!arke_core::fs::is_ui_thread());
        Ok(arke_platform::macos::quicklook::thumbnail(path, max_side))
    }

    /// A PDF page, drawn by CoreGraphics.
    fn render_pdf(
        &self,
        path: &Path,
        page: u32,
        max: (u32, u32),
    ) -> Result<crate::shell::PdfRender, ShellError> {
        debug_assert!(!arke_core::fs::is_ui_thread());
        arke_platform::macos::quicklook::render_pdf(path, page, max)
            .ok_or_else(|| io_error("the PDF could not be drawn".to_owned()))
    }

    /// Open With, Get Info and Open in Terminal (`menu.rs`).
    fn shell_menu(
        &self,
        paths: &[PathBuf],
        background: bool,
        _extended: bool,
    ) -> Result<ShellMenu, ShellError> {
        debug_assert!(!arke_core::fs::is_ui_thread());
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
