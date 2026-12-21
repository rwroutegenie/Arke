//! System queries on macOS: what is ported so far, over the stand-ins of `unported/sys.rs`, which
//! this module passes on under the same names.

pub(crate) use super::super::unported::sys::*;

// The whole-computer search's change journal is FSEvents, read in this process: there is no
// service to install, and it needs no administrator rights.
pub(crate) use routgenie_platform::macos::fsevents::{
    FsEventsJournal as SearchServiceJournal, installed as search_service_installed,
};

/// The journal is the system's own, so it is as new as Routgenie Explorer is.
pub(crate) fn search_service_version() -> Option<String> {
    Some(crate::build_info::VERSION.to_owned())
}

/// The current time and the local time zone's offset, for date filters in global search.
pub(crate) fn clock() -> routgenie_core::index_query::Clock {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX));
    let utc_offset = routgenie_platform::macos::time::local_time(now).map_or(0, |t| t.utc_offset);
    routgenie_core::index_query::Clock {
        now,
        utc_offset: i64::from(utc_offset),
    }
}

/// The fonts the interface uses. Routgenie Explorer asks for Windows' by default, which a Mac doesn't have and
/// its text system doesn't replace (nothing would be drawn), so the Mac's own are named here:
/// Helvetica Neue for the interface and Menlo for monospace text, both on every Mac.
pub(crate) fn refresh_ui_settings() {
    let _ = crate::theme::set_system_fonts(Some("Helvetica Neue"), Some("Menlo"));
}

/// [`refresh_ui_settings`], and the animation setting applied to GPUI.
pub(crate) fn sync_ui_settings(cx: &mut gpui::App) {
    refresh_ui_settings();
    cx.set_reduce_motion(!crate::motion::enabled());
}

/// The mounted file systems as `mount` lists them: where, and of what kind. Read again at most
/// every two seconds, since this is asked on the UI thread.
fn mounts() -> std::sync::Arc<Vec<(std::path::PathBuf, String)>> {
    use std::sync::Arc;
    static CACHE: parking_lot::Mutex<
        Option<(std::time::Instant, Arc<Vec<(std::path::PathBuf, String)>>)>,
    > = parking_lot::Mutex::new(None);
    let mut cache = CACHE.lock();
    if let Some((at, list)) = cache.as_ref()
        && at.elapsed() < std::time::Duration::from_secs(2)
    {
        return Arc::clone(list);
    }
    let mut list: Vec<(std::path::PathBuf, String)> = std::process::Command::new("mount")
        .output()
        .map(|out| {
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .filter_map(|line| {
                    let (_, rest) = line.split_once(" on ")?;
                    let (point, info) = rest.rsplit_once(" (")?;
                    let kind = info.split(',').next()?.trim().to_owned();
                    Some((std::path::PathBuf::from(point), kind))
                })
                .collect()
        })
        .unwrap_or_default();
    if list.iter().all(|(p, _)| p != std::path::Path::new("/")) {
        list.push((std::path::PathBuf::from("/"), "apfs".to_owned()));
    }
    let list = Arc::new(list);
    *cache = Some((std::time::Instant::now(), Arc::clone(&list)));
    list
}

/// Where file systems are mounted: the volumes thumbnails and drags go by.
pub(crate) fn mount_points() -> Vec<std::path::PathBuf> {
    mounts().iter().map(|(point, _)| point.clone()).collect()
}

/// The mount point `path` is on.
pub(crate) fn mount_point_of(path: &std::path::Path) -> Option<std::path::PathBuf> {
    crate::media::mount_root(&mount_points(), path)
}

/// Whether `path` is on a network share (SMB, NFS, AFP or WebDAV).
pub(crate) fn is_network_path(path: &std::path::Path) -> bool {
    mounts().iter().any(|(point, kind)| {
        matches!(kind.as_str(), "smbfs" | "nfs" | "afpfs" | "webdav" | "cifs")
            && path.starts_with(point)
    })
}
