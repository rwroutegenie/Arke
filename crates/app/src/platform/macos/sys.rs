//! System queries on macOS: what is ported so far, over the stand-ins of `unported/sys.rs`, which
//! this module passes on under the same names.

pub(crate) use super::super::unported::sys::*;

// The whole-computer search's change journal is FSEvents, read in this process: there is no
// service to install, and it needs no administrator rights.
pub(crate) use arke_platform::macos::fsevents::{
    FsEventsJournal as SearchServiceJournal, installed as search_service_installed,
};

/// The journal is the system's own, so it is as new as Arke is.
pub(crate) fn search_service_version() -> Option<String> {
    Some(crate::build_info::VERSION.to_owned())
}

/// The current time and the local time zone's offset, for date filters in global search.
pub(crate) fn clock() -> arke_core::index_query::Clock {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX));
    let utc_offset = arke_platform::macos::time::local_time(now).map_or(0, |t| t.utc_offset);
    arke_core::index_query::Clock {
        now,
        utc_offset: i64::from(utc_offset),
    }
}

/// The fonts the interface uses. Arke asks for Windows' by default, which a Mac doesn't have and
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
