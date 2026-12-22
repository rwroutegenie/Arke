//! "Open folders in Routgenie Explorer" on a Mac: Routgenie Explorer becomes the app that opens folders (`public.folder`)
//! for `open` and for programs that open one, and gives the role back to Finder when the setting
//! goes off. Finder itself keeps showing its own windows, and "Reveal in Finder" in other
//! programs still asks Finder: macOS has no hook to take those over.
//!
//! Everything else is the stand-in of `unported.rs`.

use std::ffi::{CString, c_char, c_void};

use gpui::{App, Entity};

use crate::settings::SettingsStore;

pub(crate) use crate::platform::unported::takeover::*;

const FINDER: &str = "com.apple.finder";
const ROUTGENIE: &str = "io.github.rwroutegenie.Routgenie";
/// `kLSRolesAll`.
const ROLES_ALL: u32 = 0xFFFF_FFFF;
/// `kCFStringEncodingUTF8`.
const UTF8: u32 = 0x0800_0100;

#[link(name = "CoreServices", kind = "framework")]
unsafe extern "C" {
    fn LSSetDefaultRoleHandlerForContentType(
        content_type: *const c_void,
        roles: u32,
        handler: *const c_void,
    ) -> i32;
    fn LSCopyDefaultRoleHandlerForContentType(
        content_type: *const c_void,
        roles: u32,
    ) -> *const c_void;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFStringCreateWithCString(
        allocator: *const c_void,
        text: *const c_char,
        encoding: u32,
    ) -> *const c_void;
    fn CFStringGetCString(
        string: *const c_void,
        buffer: *mut c_char,
        size: isize,
        encoding: u32,
    ) -> bool;
    fn CFRelease(object: *const c_void);
}

/// A Core Foundation string of `text`, to be released.
fn cf(text: &str) -> *const c_void {
    let Ok(text) = CString::new(text) else {
        return std::ptr::null();
    };
    // SAFETY: `text` is a valid NUL-terminated string for the call.
    unsafe { CFStringCreateWithCString(std::ptr::null(), text.as_ptr(), UTF8) }
}

/// The bundle id that opens folders now.
fn current() -> Option<String> {
    let kind = cf("public.folder");
    // SAFETY: `kind` is a live string; the result (if any) is owned by us.
    let handler = unsafe { LSCopyDefaultRoleHandlerForContentType(kind, ROLES_ALL) };
    // SAFETY: made above, released once.
    unsafe { CFRelease(kind) };
    if handler.is_null() {
        return None;
    }
    let mut buffer = [0 as c_char; 256];
    // SAFETY: `buffer` has the size passed; `handler` is a live string.
    let ok = unsafe { CFStringGetCString(handler, buffer.as_mut_ptr(), 256, UTF8) };
    // SAFETY: owned by us (a "copy" function), released once.
    unsafe { CFRelease(handler) };
    ok.then(|| {
        // SAFETY: NUL-terminated by `CFStringGetCString`.
        unsafe { std::ffi::CStr::from_ptr(buffer.as_ptr()) }
            .to_string_lossy()
            .into_owned()
    })
}

/// Makes `bundle` the app that opens folders.
fn set_handler(bundle: &str) -> Result<(), i32> {
    let (kind, handler) = (cf("public.folder"), cf(bundle));
    // SAFETY: both are live strings for the call.
    let status = unsafe { LSSetDefaultRoleHandlerForContentType(kind, ROLES_ALL, handler) };
    // SAFETY: made above, released once.
    unsafe {
        CFRelease(kind);
        CFRelease(handler);
    }
    if status == 0 { Ok(()) } else { Err(status) }
}

/// Whether this process may change how folders open: not a portable copy.
pub(crate) fn registration_allowed() -> bool {
    !crate::paths::is_portable()
}

/// Who opens folders now, for a bug report.
pub(crate) fn describe_registration() -> Vec<String> {
    vec![format!(
        "folder handler: {}",
        current().unwrap_or_else(|| "none".to_owned())
    )]
}

/// `routgenie --restore-explorer`: Finder opens folders again.
pub(crate) fn restore_cli() -> bool {
    set_handler(FINDER).is_ok()
}

/// Keeps the folder handler in step with the setting.
pub(crate) fn follow_registration(store: &Entity<SettingsStore>, _resident: bool, cx: &mut App) {
    if !registration_allowed() {
        return;
    }
    let mut applied: Option<bool> = None;
    let mut follow = move |store: &SettingsStore| {
        // Before settings load the values are defaults.
        if !store.loaded {
            return;
        }
        let wanted = store.settings.open_folders_in_routgenie;
        if applied.replace(wanted) == Some(wanted) {
            return;
        }
        // Nothing to give back when Routgenie Explorer never took it.
        if !wanted && current().as_deref() != Some(ROUTGENIE) {
            return;
        }
        match set_handler(if wanted { ROUTGENIE } else { FINDER }) {
            Ok(()) => log::info!(
                "folder handler: {}",
                if wanted {
                    "Routgenie Explorer"
                } else {
                    "Finder"
                }
            ),
            Err(status) => log::warn!("folder handler: the system refused (error {status})"),
        }
    };
    follow(store.read(cx));
    cx.observe(store, move |store, cx| follow(store.read(cx)))
        .detach();
}
