//! The general pasteboard: files as file URLs (what Finder reads and writes), text and pictures.
//!
//! Finder has no cut, so which copy was a cut is Routgenie Explorer's own to remember (the app does, by the
//! change count).

use std::path::PathBuf;

use super::icons::{
    Object, array_of, class, count, file_url, object_at, pooled, send_fn, send0, send1, string,
    to_text,
};

const FILE_URL: &str = "public.file-url";
const TEXT: &str = "public.utf8-plain-text";
const PNG: &str = "public.png";

fn pasteboard() -> Object {
    send0(class(c"NSPasteboard"), c"generalPasteboard")
}

/// Whether a `BOOL` came back true (only its low byte is the answer).
fn yes(result: Object) -> bool {
    (result as usize) & 0xff != 0
}

/// How many times the pasteboard's contents have changed.
#[must_use]
pub fn change_count() -> u32 {
    pooled(|| {
        let pb = pasteboard();
        if pb.is_null() {
            return 0;
        }
        let f: unsafe extern "C" fn(Object, Object) -> isize = send_fn();
        // SAFETY: `pb` is the pasteboard, and `changeCount` has this signature.
        let n = unsafe { f(pb, super::icons::selector(c"changeCount")) };
        // The count wraps in 32 bits; Routgenie Explorer only compares for equality.
        n as u32
    })
}

/// Puts `paths` on the pasteboard as files; the change count after, or `None` if it refused.
#[must_use]
pub fn set_files(paths: &[PathBuf]) -> Option<u32> {
    let written = pooled(|| {
        let pb = pasteboard();
        let urls: Vec<Object> = paths.iter().map(|p| file_url(p)).collect();
        if pb.is_null() || urls.is_empty() || urls.iter().any(|u| u.is_null()) {
            return false;
        }
        send0(pb, c"clearContents");
        yes(send1(pb, c"writeObjects:", array_of(&urls)))
    });
    written.then(change_count)
}

/// The files on the pasteboard, as paths.
#[must_use]
pub fn files() -> Option<Vec<PathBuf>> {
    pooled(|| {
        let pb = pasteboard();
        if pb.is_null() {
            return None;
        }
        let items = send0(pb, c"pasteboardItems");
        if items.is_null() {
            return None;
        }
        let kind = string(FILE_URL);
        let mut out = Vec::new();
        for i in 0..count(items) {
            let text = send1(object_at(items, i), c"stringForType:", kind);
            if text.is_null() {
                continue;
            }
            let url = send1(class(c"NSURL"), c"URLWithString:", text);
            if url.is_null() {
                continue;
            }
            // A file reference URL (`/.file/id=`) turns into the path it stands for.
            let direct = send0(url, c"filePathURL");
            let url = if direct.is_null() { url } else { direct };
            if let Some(path) = to_text(send0(url, c"path")) {
                out.push(PathBuf::from(path));
            }
        }
        (!out.is_empty()).then_some(out)
    })
}

/// Whether the pasteboard offers any of `types`.
fn offers(types: &[&str]) -> bool {
    pooled(|| {
        let pb = pasteboard();
        if pb.is_null() {
            return false;
        }
        let list: Vec<Object> = types.iter().map(|t| string(t)).collect();
        !send1(pb, c"availableTypeFromArray:", array_of(&list)).is_null()
    })
}

/// Whether the pasteboard has files.
#[must_use]
pub fn has_files() -> bool {
    offers(&[FILE_URL])
}

/// Whether the pasteboard has a picture or text.
#[must_use]
pub fn has_data() -> bool {
    offers(&[PNG, TEXT])
}

/// Empties the pasteboard.
pub fn clear() {
    pooled(|| {
        let pb = pasteboard();
        if !pb.is_null() {
            send0(pb, c"clearContents");
        }
    });
}

/// The text on the pasteboard.
#[must_use]
pub fn text() -> Option<String> {
    pooled(|| {
        let pb = pasteboard();
        if pb.is_null() {
            return None;
        }
        to_text(send1(pb, c"stringForType:", string(TEXT)))
    })
}

/// The PNG picture on the pasteboard.
#[must_use]
pub fn png() -> Option<Vec<u8>> {
    pooled(|| {
        let pb = pasteboard();
        if pb.is_null() {
            return None;
        }
        let data = send1(pb, c"dataForType:", string(PNG));
        if data.is_null() {
            return None;
        }
        let len: unsafe extern "C" fn(Object, Object) -> usize = send_fn();
        // SAFETY: `data` is an NSData, and `length` has this signature.
        let len = unsafe { len(data, super::icons::selector(c"length")) };
        let bytes = send0(data, c"bytes").cast::<u8>().cast_const();
        if bytes.is_null() || len == 0 {
            return None;
        }
        // SAFETY: `bytes` points at `len` bytes that live as long as `data` (the pool).
        Some(unsafe { std::slice::from_raw_parts(bytes, len) }.to_vec())
    })
}
