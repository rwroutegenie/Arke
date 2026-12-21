//! CoreGraphics: drawing into a bitmap and reading the pixels back as a [`Thumbnail`].

use std::ffi::c_void;
use std::ptr;

use routgenie_core::thumbs::Thumbnail;

/// A `CGSize`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub(super) struct CGSize {
    pub(super) width: f64,
    pub(super) height: f64,
}

/// A `CGPoint`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub(super) struct CGPoint {
    pub(super) x: f64,
    pub(super) y: f64,
}

/// A `CGRect`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub(super) struct CGRect {
    pub(super) origin: CGPoint,
    pub(super) size: CGSize,
}

impl CGRect {
    pub(super) const fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            origin: CGPoint { x, y },
            size: CGSize { width, height },
        }
    }
}

/// `kCGImageAlphaPremultipliedLast`: bytes in the order R, G, B, A.
const PREMULTIPLIED_LAST: u32 = 1;

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGColorSpaceCreateDeviceRGB() -> *mut c_void;
    fn CGColorSpaceRelease(space: *mut c_void);
    fn CGBitmapContextCreate(
        data: *mut c_void,
        width: usize,
        height: usize,
        bits_per_component: usize,
        bytes_per_row: usize,
        space: *mut c_void,
        bitmap_info: u32,
    ) -> *mut c_void;
    fn CGContextRelease(context: *mut c_void);
    fn CGContextDrawImage(context: *mut c_void, rect: CGRect, image: *const c_void);
    pub(super) fn CGImageGetWidth(image: *const c_void) -> usize;
    pub(super) fn CGImageGetHeight(image: *const c_void) -> usize;
    pub(super) fn CGImageRelease(image: *const c_void);
}

/// Draws with `draw` into a `width` × `height` bitmap and returns it as RGBA with straight alpha.
/// `draw` gets the `CGContext`, whose origin is at the bottom left.
pub(super) fn render(
    width: usize,
    height: usize,
    draw: impl FnOnce(*mut c_void),
) -> Option<Thumbnail> {
    if width == 0 || height == 0 {
        return None;
    }
    let mut pixels = vec![0u8; width.checked_mul(height)?.checked_mul(4)?];
    // SAFETY: no arguments.
    let space = unsafe { CGColorSpaceCreateDeviceRGB() };
    if space.is_null() {
        return None;
    }
    // SAFETY: `pixels` is `width * height * 4` bytes, and outlives the context (released below).
    let context = unsafe {
        CGBitmapContextCreate(
            pixels.as_mut_ptr().cast(),
            width,
            height,
            8,
            width * 4,
            space,
            PREMULTIPLIED_LAST,
        )
    };
    // SAFETY: the context holds its own reference to the color space.
    unsafe { CGColorSpaceRelease(space) };
    if context.is_null() {
        return None;
    }
    draw(context);
    // SAFETY: made above, and `draw` kept no reference to it.
    unsafe { CGContextRelease(context) };
    for px in pixels.chunks_exact_mut(4) {
        let alpha = u32::from(px[3]);
        if alpha != 0 && alpha != 255 {
            for c in &mut px[..3] {
                *c = u8::try_from((u32::from(*c) * 255 / alpha).min(255)).unwrap_or(255);
            }
        }
    }
    Some(Thumbnail {
        width: u32::try_from(width).ok()?,
        height: u32::try_from(height).ok()?,
        rgba: pixels,
    })
}

/// `(width, height)` of a picture `w` × `h` fitted within `max` on each side, never below 1.
pub(super) fn fit(w: f64, h: f64, max: f64) -> (usize, usize) {
    if w <= 0.0 || h <= 0.0 || max < 1.0 {
        return (1, 1);
    }
    let scale = max / w.max(h);
    let size = |side: f64| (side * scale).round().max(1.0) as usize;
    (size(w), size(h))
}

/// The picture `image` (a `CGImageRef`, not released here) scaled to fit within `max_side`.
pub(super) fn image_to_thumbnail(image: *const c_void, max_side: u32) -> Option<Thumbnail> {
    if image.is_null() {
        return None;
    }
    // SAFETY: `image` is a live CGImage.
    let w = unsafe { CGImageGetWidth(image) };
    // SAFETY: as above.
    let h = unsafe { CGImageGetHeight(image) };
    let (tw, th) = fit(w as f64, h as f64, f64::from(max_side));
    render(tw, th, |context| {
        // SAFETY: `context` is live for this call and `image` is a live CGImage.
        unsafe {
            CGContextDrawImage(
                context,
                CGRect::new(0.0, 0.0, tw as f64, th as f64),
                image,
            );
        }
    })
}

pub(super) const fn null_ptr() -> *mut c_void {
    ptr::null_mut()
}
