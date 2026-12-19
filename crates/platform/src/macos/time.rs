//! Local time, from the C library: it reads the system's time zone, daylight saving time
//! included.

use std::ffi::c_char;

/// A moment as the local wall clock shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalTime {
    /// The year, in full.
    pub year: i32,
    /// 1 to 12.
    pub month: u32,
    /// 1 to 31.
    pub day: u32,
    /// 0 to 23.
    pub hour: u32,
    /// 0 to 59.
    pub minute: u32,
    /// 0 to 60 (a leap second).
    pub second: u32,
    /// Seconds east of UTC at that moment.
    pub utc_offset: i32,
}

/// `struct tm` as macOS has it.
#[repr(C)]
struct Tm {
    sec: i32,
    min: i32,
    hour: i32,
    mday: i32,
    mon: i32,
    year: i32,
    wday: i32,
    yday: i32,
    isdst: i32,
    gmtoff: i64,
    zone: *const c_char,
}

unsafe extern "C" {
    fn localtime_r(time: *const i64, out: *mut Tm) -> *mut Tm;
}

/// `unix_secs` (seconds since 1970 UTC) on the local clock; `None` when the C library can't
/// place it.
#[must_use]
pub fn local_time(unix_secs: i64) -> Option<LocalTime> {
    let mut tm = Tm {
        sec: 0,
        min: 0,
        hour: 0,
        mday: 0,
        mon: 0,
        year: 0,
        wday: 0,
        yday: 0,
        isdst: 0,
        gmtoff: 0,
        zone: std::ptr::null(),
    };
    // SAFETY: both pointers are valid for the call, and `localtime_r` writes only to `tm`.
    let filled = unsafe { localtime_r(&raw const unix_secs, &raw mut tm) };
    if filled.is_null() {
        return None;
    }
    let field = |value: i32| u32::try_from(value).ok();
    Some(LocalTime {
        year: tm.year.checked_add(1900)?,
        month: field(tm.mon)? + 1,
        day: field(tm.mday)?,
        hour: field(tm.hour)?,
        minute: field(tm.min)?,
        second: field(tm.sec)?,
        utc_offset: i32::try_from(tm.gmtoff).ok()?,
    })
}
