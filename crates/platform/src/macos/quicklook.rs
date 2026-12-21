//! Quick Look's thumbnails of files Routgenie Explorer can't decode itself (videos, Office documents, fonts,
//! 3D models...) and PDF pages from CoreGraphics.
//!
//! The thumbnail call is `QLThumbnailImageCreate`, which Apple deprecated but still ships. It is
//! looked up when first needed rather than linked, so a system without it only gives no
//! thumbnails instead of stopping Routgenie Explorer from starting. It makes none for a type that has no
//! preview (where Finder would show the type's icon), which is what Routgenie Explorer wants.

use std::ffi::{CString, c_char, c_void};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::sync::OnceLock;

use routgenie_core::thumbs::Thumbnail;

use super::cg::{self, CGImageRelease, CGRect, CGSize};
use crate::types::PdfRender;

type CFTypeRef = *const c_void;

#[repr(C)]
#[derive(Clone, Copy)]
struct AffineTransform {
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    tx: f64,
    ty: f64,
}

type ThumbnailCreate = unsafe extern "C" fn(CFTypeRef, CFTypeRef, CGSize, CFTypeRef) -> CFTypeRef;

#[link(name = "CoreFoundation", kind = "framework")]
#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn dlopen(path: *const c_char, mode: i32) -> *mut c_void;
    fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;

    fn CFURLCreateFromFileSystemRepresentation(
        alloc: CFTypeRef,
        bytes: *const u8,
        len: isize,
        is_directory: u8,
    ) -> CFTypeRef;
    fn CFRelease(value: CFTypeRef);

    fn CGPDFDocumentCreateWithURL(url: CFTypeRef) -> *mut c_void;
    fn CGPDFDocumentRelease(document: *mut c_void);
    fn CGPDFDocumentIsUnlocked(document: *mut c_void) -> u8;
    fn CGPDFDocumentUnlockWithPassword(document: *mut c_void, password: *const c_char) -> u8;
    fn CGPDFDocumentGetNumberOfPages(document: *mut c_void) -> usize;
    fn CGPDFDocumentGetPage(document: *mut c_void, number: usize) -> *mut c_void;
    fn CGPDFPageGetBoxRect(page: *mut c_void, kind: i32) -> CGRect;
    fn CGPDFPageGetRotationAngle(page: *mut c_void) -> i32;
    fn CGPDFPageGetDrawingTransform(
        page: *mut c_void,
        kind: i32,
        rect: CGRect,
        rotate: i32,
        preserve_aspect: u8,
    ) -> AffineTransform;
    fn CGContextSetRGBFillColor(context: *mut c_void, r: f64, g: f64, b: f64, a: f64);
    fn CGContextFillRect(context: *mut c_void, rect: CGRect);
    fn CGContextConcatCTM(context: *mut c_void, transform: AffineTransform);
    fn CGContextDrawPDFPage(context: *mut c_void, page: *mut c_void);
}

/// `kCGPDFCropBox`.
const CROP_BOX: i32 = 1;
/// `RTLD_LAZY`.
const LAZY: i32 = 1;
/// `RTLD_DEFAULT`: every image already loaded.
const DEFAULT_HANDLE: isize = -2;

/// A `CFURL` for `path`, to release; null if it can't be made.
fn url_of(path: &Path) -> CFTypeRef {
    let bytes = path.as_os_str().as_bytes();
    let Ok(len) = isize::try_from(bytes.len()) else {
        return std::ptr::null();
    };
    // SAFETY: `bytes` is valid for `len` bytes.
    unsafe { CFURLCreateFromFileSystemRepresentation(std::ptr::null(), bytes.as_ptr(), len, 0) }
}

fn thumbnail_function() -> Option<ThumbnailCreate> {
    static FUNCTION: OnceLock<Option<usize>> = OnceLock::new();
    let address = (*FUNCTION.get_or_init(|| {
        let framework = CString::new("/System/Library/Frameworks/QuickLook.framework/QuickLook")
            .ok()?;
        // SAFETY: a NUL-terminated path; null if there is no such framework.
        let handle = unsafe { dlopen(framework.as_ptr(), LAZY) };
        let handle = if handle.is_null() {
            DEFAULT_HANDLE as *mut c_void
        } else {
            handle
        };
        // SAFETY: a NUL-terminated name; null if the system doesn't have the function.
        let found = unsafe { dlsym(handle, c"QLThumbnailImageCreate".as_ptr()) };
        (!found.is_null()).then_some(found as usize)
    }))?;
    // SAFETY: the address is `QLThumbnailImageCreate`, whose signature `ThumbnailCreate` has.
    Some(unsafe { std::mem::transmute::<usize, ThumbnailCreate>(address) })
}

/// Quick Look's thumbnail of the file at `path`, fitted within `max_side`. `None` when it has
/// none. Background threads only; may take seconds.
#[must_use]
pub fn thumbnail(path: &Path, max_side: u32) -> Option<Thumbnail> {
    let create = thumbnail_function()?;
    let url = url_of(path);
    if url.is_null() {
        return None;
    }
    let side = f64::from(max_side.max(1));
    // SAFETY: `url` is a live CFURL; no options.
    let image = unsafe {
        create(
            std::ptr::null(),
            url,
            CGSize {
                width: side,
                height: side,
            },
            std::ptr::null(),
        )
    };
    // SAFETY: made above, released once.
    unsafe { CFRelease(url) };
    let picture = cg::image_to_thumbnail(image, max_side.max(1));
    if !image.is_null() {
        // SAFETY: a "Create" result, ours to release once.
        unsafe { CGImageRelease(image) };
    }
    picture
}

/// Page `page` (0-based) of the PDF at `path`, drawn on white to fit within `max`.
#[must_use]
pub fn render_pdf(path: &Path, page: u32, max: (u32, u32)) -> Option<PdfRender> {
    let url = url_of(path);
    if url.is_null() {
        return None;
    }
    // SAFETY: `url` is a live CFURL.
    let document = unsafe { CGPDFDocumentCreateWithURL(url) };
    // SAFETY: made above, released once.
    unsafe { CFRelease(url) };
    if document.is_null() {
        return None;
    }
    let rendered = render_page(document, page, max);
    // SAFETY: made above, released once; nothing uses it after.
    unsafe { CGPDFDocumentRelease(document) };
    rendered
}

fn render_page(document: *mut c_void, page: u32, max: (u32, u32)) -> Option<PdfRender> {
    // SAFETY: `document` is live.
    let unlocked = unsafe { CGPDFDocumentIsUnlocked(document) } != 0
        // SAFETY: as above; a NUL-terminated empty password.
        || unsafe { CGPDFDocumentUnlockWithPassword(document, c"".as_ptr()) } != 0;
    if !unlocked {
        return None;
    }
    // SAFETY: `document` is live.
    let pages = unsafe { CGPDFDocumentGetNumberOfPages(document) };
    if pages == 0 {
        return None;
    }
    let number = usize::try_from(page).ok()?.min(pages - 1) + 1;
    // SAFETY: `document` is live; the page belongs to it (not released here).
    let pdf_page = unsafe { CGPDFDocumentGetPage(document, number) };
    if pdf_page.is_null() {
        return None;
    }
    // SAFETY: `pdf_page` is live.
    let crop = unsafe { CGPDFPageGetBoxRect(pdf_page, CROP_BOX) };
    // SAFETY: as above.
    let angle = unsafe { CGPDFPageGetRotationAngle(pdf_page) };
    let (mut w, mut h) = (crop.size.width, crop.size.height);
    if angle.rem_euclid(180) == 90 {
        std::mem::swap(&mut w, &mut h);
    }
    let (tw, th) = cg::fit(w, h, f64::from(max.0.min(max.1).max(1)));
    let area = CGRect::new(0.0, 0.0, tw as f64, th as f64);
    let image = cg::render(tw, th, |context| {
        // SAFETY: `context` is live for this call.
        unsafe { CGContextSetRGBFillColor(context, 1.0, 1.0, 1.0, 1.0) };
        // SAFETY: as above.
        unsafe { CGContextFillRect(context, area) };
        // SAFETY: `pdf_page` is live.
        let transform = unsafe { CGPDFPageGetDrawingTransform(pdf_page, CROP_BOX, area, 0, 1) };
        // SAFETY: `context` is live.
        unsafe { CGContextConcatCTM(context, transform) };
        // SAFETY: `context` and `pdf_page` are live.
        unsafe { CGContextDrawPDFPage(context, pdf_page) };
    })?;
    Some(PdfRender {
        pages: u32::try_from(pages).unwrap_or(u32::MAX),
        image,
    })
}
