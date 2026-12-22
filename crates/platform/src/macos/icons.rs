//! System icons from AppKit's `NSWorkspace`, through the Objective-C runtime.
//!
//! `NSWorkspace` hands out the icon Finder shows for a file or a type; it is safe to ask from a
//! background thread. The calls go through `objc_msgSend` declared by hand, so no crate is added.

use std::ffi::{CString, c_char, c_void};

use routgenie_core::thumbs::Thumbnail;

use super::cg::{self, CGRect, CGSize};

#[link(name = "objc")]
#[link(name = "AppKit", kind = "framework")]
#[link(name = "Foundation", kind = "framework")]
unsafe extern "C" {
    fn objc_getClass(name: *const c_char) -> *mut c_void;
    fn sel_registerName(name: *const c_char) -> *mut c_void;
    fn objc_msgSend();
    fn objc_autoreleasePoolPush() -> *mut c_void;
    fn objc_autoreleasePoolPop(pool: *mut c_void);
}

pub(super) type Object = *mut c_void;

pub(super) fn class(name: &std::ffi::CStr) -> Object {
    // SAFETY: a NUL-terminated name; the answer is null for an unknown class.
    unsafe { objc_getClass(name.as_ptr()) }
}

pub(super) fn selector(name: &std::ffi::CStr) -> Object {
    // SAFETY: a NUL-terminated name.
    unsafe { sel_registerName(name.as_ptr()) }
}

/// `[object selector]`.
pub(super) fn send0(object: Object, sel: &std::ffi::CStr) -> Object {
    // SAFETY: `objc_msgSend` takes the receiver and selector first; this is its signature for a
    // method with no arguments that returns an object.
    let f: unsafe extern "C" fn(Object, Object) -> Object =
        unsafe { std::mem::transmute(objc_msgSend as unsafe extern "C" fn()) };
    // SAFETY: the receiver is an object or class, and the method has that signature.
    unsafe { f(object, selector(sel)) }
}

/// `[object selector:arg]` with an object argument.
pub(super) fn send1(object: Object, sel: &std::ffi::CStr, arg: Object) -> Object {
    // SAFETY: the signature of a method with one object argument that returns an object.
    let f: unsafe extern "C" fn(Object, Object, Object) -> Object =
        unsafe { std::mem::transmute(objc_msgSend as unsafe extern "C" fn()) };
    // SAFETY: the receiver is an object or class, and the method has that signature.
    unsafe { f(object, selector(sel), arg) }
}

/// An autoreleased `NSString` with `text`; null if it has a NUL.
pub(super) fn string(text: &str) -> Object {
    let Ok(c) = CString::new(text) else {
        return std::ptr::null_mut();
    };
    let f: unsafe extern "C" fn(Object, Object, *const c_char) -> Object =
        // SAFETY: the signature of `stringWithUTF8String:`.
        unsafe { std::mem::transmute(objc_msgSend as unsafe extern "C" fn()) };
    // SAFETY: `NSString` is a class, and the argument is a NUL-terminated string.
    unsafe {
        f(
            class(c"NSString"),
            selector(c"stringWithUTF8String:"),
            c.as_ptr(),
        )
    }
}

/// The picture of an `NSImage`, drawn at `px` × `px`.
fn picture(image: Object, px: u32) -> Option<Thumbnail> {
    if image.is_null() {
        return None;
    }
    let side = f64::from(px.max(1));
    let set_size: unsafe extern "C" fn(Object, Object, CGSize) =
        // SAFETY: the signature of `setSize:` (an `NSSize` is a `CGSize`).
        unsafe { std::mem::transmute(objc_msgSend as unsafe extern "C" fn()) };
    // SAFETY: `image` is a live NSImage.
    unsafe {
        set_size(
            image,
            selector(c"setSize:"),
            CGSize {
                width: side,
                height: side,
            },
        );
    }
    let mut rect = CGRect::new(0.0, 0.0, side, side);
    let cg_image: unsafe extern "C" fn(Object, Object, *mut CGRect, Object, Object) -> *const c_void =
        // SAFETY: the signature of `CGImageForProposedRect:context:hints:`.
        unsafe { std::mem::transmute(objc_msgSend as unsafe extern "C" fn()) };
    // SAFETY: `image` is live and `rect` is valid for the call; the CGImage it returns belongs
    // to the image (and the autorelease pool), so it isn't released here.
    let found = unsafe {
        cg_image(
            image,
            selector(c"CGImageForProposedRect:context:hints:"),
            &raw mut rect,
            cg::null_ptr(),
            cg::null_ptr(),
        )
    };
    cg::image_to_thumbnail(found, px.max(1))
}

/// Runs `work` inside an autorelease pool.
pub(super) fn pooled<T>(work: impl FnOnce() -> T) -> T {
    // SAFETY: no arguments; popped below.
    let pool = unsafe { objc_autoreleasePoolPush() };
    let out = work();
    // SAFETY: the pool pushed above, on this thread.
    unsafe { objc_autoreleasePoolPop(pool) };
    out
}

/// The icon Finder shows for the file or folder at `path`, `px` pixels square.
#[must_use]
pub fn file_icon(path: &std::path::Path, px: u32) -> Option<Thumbnail> {
    pooled(|| {
        let workspace = send0(class(c"NSWorkspace"), c"sharedWorkspace");
        let name = string(path.to_str()?);
        if workspace.is_null() || name.is_null() {
            return None;
        }
        picture(send1(workspace, c"iconForFile:", name), px)
    })
}

/// The icon for files of type `ext` (no dot), `px` pixels square, without reading any file.
#[must_use]
pub fn type_icon(ext: &str, px: u32) -> Option<Thumbnail> {
    pooled(|| {
        let workspace = send0(class(c"NSWorkspace"), c"sharedWorkspace");
        let name = string(ext);
        if workspace.is_null() || name.is_null() {
            return None;
        }
        picture(send1(workspace, c"iconForFileType:", name), px)
    })
}

/// `objc_msgSend` as a function of type `F`, which must be the signature of the method called.
pub(super) fn send_fn<F: Copy>() -> F {
    const { assert!(std::mem::size_of::<F>() == std::mem::size_of::<unsafe extern "C" fn()>()) };
    let msg = objc_msgSend as unsafe extern "C" fn();
    // SAFETY: both are function pointers of the same size (checked above); the caller gives `F`
    // the signature of the method it calls, as `objc_msgSend` requires.
    unsafe { std::mem::transmute_copy(&msg) }
}

/// The text of an `NSString`.
pub(super) fn to_text(string: Object) -> Option<String> {
    if string.is_null() {
        return None;
    }
    let utf8 = send0(string, c"UTF8String").cast::<c_char>().cast_const();
    if utf8.is_null() {
        return None;
    }
    // SAFETY: a NUL-terminated string that lives as long as `string` (the pool).
    unsafe { std::ffi::CStr::from_ptr(utf8) }
        .to_str()
        .ok()
        .map(str::to_owned)
}

/// `[array count]`.
pub(super) fn count(array: Object) -> usize {
    let f: unsafe extern "C" fn(Object, Object) -> usize = send_fn();
    // SAFETY: `array` is an NSArray, and `count` has this signature.
    unsafe { f(array, selector(c"count")) }
}

/// `[array objectAtIndex:index]`.
pub(super) fn object_at(array: Object, index: usize) -> Object {
    let f: unsafe extern "C" fn(Object, Object, usize) -> Object = send_fn();
    // SAFETY: `array` is an NSArray and `index` is below its count.
    unsafe { f(array, selector(c"objectAtIndex:"), index) }
}

/// `[NSArray arrayWithObjects:count:]` of `items`.
pub(super) fn array_of(items: &[Object]) -> Object {
    let f: unsafe extern "C" fn(Object, Object, *const Object, usize) -> Object = send_fn();
    // SAFETY: `items` holds `len` objects.
    unsafe {
        f(
            class(c"NSArray"),
            selector(c"arrayWithObjects:count:"),
            items.as_ptr(),
            items.len(),
        )
    }
}

/// `[NSURL fileURLWithPath:path]`.
pub(super) fn file_url(path: &std::path::Path) -> Object {
    let Some(text) = path.to_str() else {
        return std::ptr::null_mut();
    };
    send1(class(c"NSURL"), c"fileURLWithPath:", string(text))
}
