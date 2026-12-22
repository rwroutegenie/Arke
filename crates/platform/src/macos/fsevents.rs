//! The change journal on macOS, from FSEvents.
//!
//! FSEvents is the kernel's own record of changes, kept per volume even while Routgenie Explorer is closed: a
//! stream can start from an event ID it gave earlier and replay everything since (up to the
//! point its history reaches). That is what the NTFS USN journal is on Windows, so it fills the
//! same [`Journal`]: the position is the volume's event database ID and the last event ID seen.
//! Nothing runs as a service or needs administrator rights; what the user can't read (folders
//! without Full Disk Access) isn't reported.
//!
//! Routgenie Explorer walks the disks itself, so [`Journal::list`] is left to its default (unsupported).

use std::ffi::{c_char, c_void};
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::ptr;

use routgenie_core::journal::{Change, Cursor, Journal, JournalCallback, JournalEvent};

type CFTypeRef = *const c_void;
type CFIndex = isize;
type FSEventStreamRef = *mut c_void;
type DispatchQueue = *mut c_void;

const UTF8: u32 = 0x0800_0100;

const CREATE_NO_DEFER: u32 = 0x0000_0002;
const CREATE_WATCH_ROOT: u32 = 0x0000_0004;
const CREATE_FILE_EVENTS: u32 = 0x0000_0010;

const MUST_SCAN_SUB_DIRS: u32 = 0x0000_0001;
const USER_DROPPED: u32 = 0x0000_0002;
const KERNEL_DROPPED: u32 = 0x0000_0004;
const EVENT_IDS_WRAPPED: u32 = 0x0000_0008;
const HISTORY_DONE: u32 = 0x0000_0010;
const ROOT_CHANGED: u32 = 0x0000_0020;
const ITEM_RENAMED: u32 = 0x0000_0800;
const ITEM_IS_DIR: u32 = 0x0002_0000;

/// How long FSEvents may gather events into one batch, in seconds.
const LATENCY: f64 = 0.5;

#[repr(C)]
struct StreamContext {
    version: CFIndex,
    info: *mut c_void,
    retain: Option<extern "C" fn(*const c_void) -> *const c_void>,
    release: Option<extern "C" fn(*const c_void)>,
    copy_description: Option<extern "C" fn(*const c_void) -> CFTypeRef>,
}

#[repr(C)]
struct ArrayCallBacks {
    _private: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct UuidBytes([u8; 16]);

type StreamCallback = extern "C" fn(
    stream: *const c_void,
    info: *mut c_void,
    count: usize,
    paths: *mut c_void,
    flags: *const u32,
    ids: *const u64,
);

#[link(name = "CoreServices", kind = "framework")]
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    static kCFTypeArrayCallBacks: ArrayCallBacks;

    fn CFStringCreateWithBytes(
        alloc: CFTypeRef,
        bytes: *const u8,
        len: CFIndex,
        encoding: u32,
        is_external: u8,
    ) -> CFTypeRef;
    fn CFArrayCreate(
        alloc: CFTypeRef,
        values: *const CFTypeRef,
        count: CFIndex,
        callbacks: *const ArrayCallBacks,
    ) -> CFTypeRef;
    fn CFRelease(value: CFTypeRef);
    fn CFUUIDGetUUIDBytes(uuid: CFTypeRef) -> UuidBytes;

    fn FSEventsGetCurrentEventId() -> u64;
    fn FSEventsCopyUUIDForDevice(device: i32) -> CFTypeRef;
    fn FSEventStreamCreate(
        alloc: CFTypeRef,
        callback: StreamCallback,
        context: *mut StreamContext,
        paths: CFTypeRef,
        since: u64,
        latency: f64,
        flags: u32,
    ) -> FSEventStreamRef;
    fn FSEventStreamSetDispatchQueue(stream: FSEventStreamRef, queue: DispatchQueue);
    fn FSEventStreamStart(stream: FSEventStreamRef) -> u8;
    fn FSEventStreamStop(stream: FSEventStreamRef);
    fn FSEventStreamInvalidate(stream: FSEventStreamRef);
    fn FSEventStreamRelease(stream: FSEventStreamRef);

    fn dispatch_queue_create(label: *const c_char, attr: *const c_void) -> DispatchQueue;
    fn dispatch_sync_f(
        queue: DispatchQueue,
        context: *mut c_void,
        work: extern "C" fn(*mut c_void),
    );
    fn dispatch_release(object: DispatchQueue);
}

/// Whether the journal is there: always, it is part of the system.
#[must_use]
pub const fn installed() -> bool {
    true
}

/// The ID of the volume's event database at `root`, which changes when the system starts it
/// over (an old position is then no use), folded into 64 bits.
fn journal_id(root: &Path) -> Option<u64> {
    let device = std::fs::metadata(root).ok()?.dev();
    // SAFETY: any device number is fine to ask about; the answer is null for an unknown one.
    let uuid = unsafe { FSEventsCopyUUIDForDevice(device as i32) };
    if uuid.is_null() {
        return None;
    }
    // SAFETY: `uuid` is a live CFUUID, copied above.
    let bytes = unsafe { CFUUIDGetUUIDBytes(uuid) }.0;
    // SAFETY: `uuid` came from a "Copy" function, so it is ours to release, once.
    unsafe { CFRelease(uuid) };
    let (low, high) = bytes.split_at(8);
    let fold = |half: &[u8]| half.iter().fold(0u64, |acc, b| (acc << 8) | u64::from(*b));
    Some(fold(low) ^ fold(high).rotate_left(1))
}

/// FSEvents' journal of the volumes' changes, read in this process.
#[derive(Clone, Copy, Debug, Default)]
pub struct FsEventsJournal;

impl FsEventsJournal {
    /// The system's journal.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Alike the service journals of other systems; nothing is listed here, so nothing slows.
    #[must_use]
    pub const fn background(self, _on: bool) -> Self {
        self
    }
}

impl Journal for FsEventsJournal {
    fn cursor(&self, root: &Path) -> Option<Cursor> {
        let journal = journal_id(root)?;
        // SAFETY: no arguments.
        let id = unsafe { FSEventsGetCurrentEventId() };
        Some(Cursor {
            journal,
            usn: i64::try_from(id).ok()?,
        })
    }

    fn follow(
        &self,
        root: &Path,
        from: Cursor,
        on_event: JournalCallback,
    ) -> io::Result<Box<dyn Send>> {
        // A different database: the position means nothing now.
        if journal_id(root) != Some(from.journal) {
            on_event(JournalEvent::Lost);
            return Ok(Box::new(()));
        }
        let since = u64::try_from(from.usn).map_err(|_| io::ErrorKind::InvalidInput)?;
        Stream::start(root, since, from.journal, on_event).map(|s| Box::new(s) as Box<dyn Send>)
    }
}

/// What the stream's callback needs.
struct Shared {
    journal: u64,
    on_event: JournalCallback,
}

/// A running FSEvents stream; dropping it stops it.
struct Stream {
    stream: FSEventStreamRef,
    queue: DispatchQueue,
    shared: *mut Shared,
}

// SAFETY: the stream and queue are only touched to stop them, which is allowed from any thread;
// `shared` is read by the queue's callbacks, which are done before it is freed (see `drop`).
unsafe impl Send for Stream {}

extern "C" fn nothing(_: *mut c_void) {}

impl Stream {
    fn start(root: &Path, since: u64, journal: u64, on_event: JournalCallback) -> io::Result<Self> {
        let bytes = root.as_os_str().as_bytes();
        let len = CFIndex::try_from(bytes.len()).map_err(|_| io::ErrorKind::InvalidInput)?;
        // SAFETY: `bytes` is valid for `len` bytes; the result is checked and released below.
        let path = unsafe { CFStringCreateWithBytes(ptr::null(), bytes.as_ptr(), len, UTF8, 0) };
        if path.is_null() {
            return Err(io::Error::other("the path is not text"));
        }
        let values = [path];
        // SAFETY: `values` holds one live CFString, and the callbacks are the standard ones.
        let array = unsafe {
            CFArrayCreate(
                ptr::null(),
                values.as_ptr(),
                1,
                &raw const kCFTypeArrayCallBacks,
            )
        };
        // SAFETY: the array holds its own reference now; this drops ours, once.
        unsafe { CFRelease(path) };
        if array.is_null() {
            return Err(io::Error::other("no memory for the path list"));
        }
        let shared = Box::into_raw(Box::new(Shared { journal, on_event }));
        let mut context = StreamContext {
            version: 0,
            info: shared.cast(),
            retain: None,
            release: None,
            copy_description: None,
        };
        // SAFETY: `context` and `array` are live; FSEvents copies the context, and `shared`
        // outlives the stream (freed in `drop` after the queue has drained).
        let stream = unsafe {
            FSEventStreamCreate(
                ptr::null(),
                callback,
                &raw mut context,
                array,
                since,
                LATENCY,
                CREATE_FILE_EVENTS | CREATE_NO_DEFER | CREATE_WATCH_ROOT,
            )
        };
        // SAFETY: the stream keeps its own copy of the paths; this drops ours, once.
        unsafe { CFRelease(array) };
        if stream.is_null() {
            // SAFETY: made by `Box::into_raw` above and never shared.
            drop(unsafe { Box::from_raw(shared) });
            return Err(io::Error::other("FSEvents could not watch the volume"));
        }
        // SAFETY: a NUL-terminated label; a null attribute is a serial queue.
        let queue = unsafe { dispatch_queue_create(c"routgenie-fsevents".as_ptr(), ptr::null()) };
        // SAFETY: `stream` and `queue` are live.
        unsafe { FSEventStreamSetDispatchQueue(stream, queue) };
        // SAFETY: `stream` is live and has its queue.
        let started = unsafe { FSEventStreamStart(stream) } != 0;
        let this = Self {
            stream,
            queue,
            shared,
        };
        if started {
            Ok(this)
        } else {
            // Dropping stops and frees everything.
            drop(this);
            Err(io::Error::other("FSEvents would not start"))
        }
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        // SAFETY: `stream` is live: stopped, then no more events are delivered.
        unsafe { FSEventStreamStop(self.stream) };
        // SAFETY: `stream` is live; it is taken off its queue.
        unsafe { FSEventStreamInvalidate(self.stream) };
        // SAFETY: the last use of `stream`; this frees it, once.
        unsafe { FSEventStreamRelease(self.stream) };
        // SAFETY: runs an empty job on the queue, which returns once the callbacks queued
        // before it have finished: after it, nothing reads `shared`.
        unsafe { dispatch_sync_f(self.queue, ptr::null_mut(), nothing) };
        // SAFETY: the queue is ours (made in `start`), and idle now.
        unsafe { dispatch_release(self.queue) };
        // SAFETY: made by `Box::into_raw` in `start`; nothing reads it any more.
        drop(unsafe { Box::from_raw(self.shared) });
    }
}

extern "C" fn callback(
    _stream: *const c_void,
    info: *mut c_void,
    count: usize,
    paths: *mut c_void,
    flags: *const u32,
    ids: *const u64,
) {
    // SAFETY: `info` is the `Shared` the stream was made with, alive until the stream is dropped.
    let shared = unsafe { &*info.cast::<Shared>() };
    // SAFETY: without the "use CF types" flag `paths` is an array of `count` C strings.
    let paths = unsafe { std::slice::from_raw_parts(paths.cast::<*const c_char>(), count) };
    // SAFETY: `flags` holds `count` values.
    let flags = unsafe { std::slice::from_raw_parts(flags, count) };
    // SAFETY: `ids` holds `count` values.
    let ids = unsafe { std::slice::from_raw_parts(ids, count) };

    let mut changes = Vec::new();
    let mut last = None;
    let mut caught_up = false;
    for ((path, flag), id) in paths.iter().zip(flags).zip(ids) {
        if flag & (USER_DROPPED | KERNEL_DROPPED | EVENT_IDS_WRAPPED | ROOT_CHANGED) != 0 {
            (shared.on_event)(JournalEvent::Lost);
            return;
        }
        last = Some(*id);
        if flag & HISTORY_DONE != 0 {
            caught_up = true;
            continue;
        }
        // SAFETY: each path is a NUL-terminated string that lives through this call.
        let path = unsafe { std::ffi::CStr::from_ptr(*path) };
        changes.push(Change {
            path: PathBuf::from(std::ffi::OsStr::from_bytes(path.to_bytes())),
            // A folder renamed or moved in, or one the system says to scan again, has contents
            // that need listing too.
            moved_in: flag & MUST_SCAN_SUB_DIRS != 0
                || (flag & ITEM_RENAMED != 0 && flag & ITEM_IS_DIR != 0),
        });
    }
    if !changes.is_empty()
        && let Some(id) = last.and_then(|id| i64::try_from(id).ok())
    {
        (shared.on_event)(JournalEvent::Changed {
            changes,
            cursor: Cursor {
                journal: shared.journal,
                usn: id,
            },
        });
    }
    if caught_up {
        (shared.on_event)(JournalEvent::CaughtUp);
    }
}
