//! The menu bar icon of the resident Routgenie Explorer: an `NSStatusItem` with a menu. AppKit wants all of it
//! on the main thread, so what other threads ask is handed over to it.
//!
//! A click on a menu entry reaches Rust through a small Objective-C class made at run time
//! (`RoutgenieTrayTarget`), whose one method reads the entry's tag.

use std::ffi::{c_char, c_void};
use std::sync::OnceLock;

use parking_lot::Mutex;

use super::cg::CGSize;
use super::icons::{Object, class, pooled, selector, send_fn, send0, send1, string};
use crate::tray::TrayCommand;

/// The menu's words.
#[derive(Clone, Debug)]
pub struct Labels {
    /// "Open Routgenie Explorer".
    pub open: String,
    /// "Open folders in Routgenie Explorer".
    pub takeover: String,
    /// "Quit".
    pub quit: String,
    /// "Update to version x", when one was found.
    pub update: Option<String>,
}

/// The menu's words in the current language; `update` is the version of an update found.
pub type LabelFn = fn(Option<&str>) -> Labels;

#[link(name = "objc")]
#[link(name = "AppKit", kind = "framework")]
unsafe extern "C" {
    fn objc_allocateClassPair(superclass: Object, name: *const c_char, extra: usize) -> Object;
    fn objc_registerClassPair(class: Object);
    fn class_addMethod(class: Object, sel: Object, imp: *const c_void, types: *const c_char) -> u8;
    fn pthread_main_np() -> i32;
    static _dispatch_main_q: u8;
    fn dispatch_async_f(
        queue: *const c_void,
        context: *mut c_void,
        work: extern "C" fn(*mut c_void),
    );
}

/// What the icon shows now, and the objects that show it (pointers kept as numbers).
struct State {
    labels: LabelFn,
    icon: &'static [u8],
    commands: flume::Sender<TrayCommand>,
    visible: bool,
    takeover: bool,
    update: Option<String>,
    item: usize,
    target: usize,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

const TAG_OPEN: isize = 1;
const TAG_TAKEOVER: isize = 2;
const TAG_QUIT: isize = 3;
const TAG_UPDATE: isize = 4;

extern "C" fn run_job(context: *mut c_void) {
    // SAFETY: made by `Box::into_raw` in `on_main`, run once.
    let job = unsafe { Box::from_raw(context.cast::<Box<dyn FnOnce() + Send>>()) };
    (*job)();
}

/// Runs `job` on the main thread: now if this is it, else queued there.
fn on_main(job: impl FnOnce() + Send + 'static) {
    // SAFETY: no arguments.
    if unsafe { pthread_main_np() } == 1 {
        job();
        return;
    }
    let boxed: Box<Box<dyn FnOnce() + Send>> = Box::new(Box::new(job));
    // SAFETY: the main queue's address, and a job freed by `run_job`.
    unsafe {
        dispatch_async_f(
            (&raw const _dispatch_main_q).cast(),
            Box::into_raw(boxed).cast(),
            run_job,
        );
    }
}

/// The method of `RoutgenieTrayTarget` a menu entry calls: `command:`.
extern "C" fn command(_this: Object, _sel: Object, sender: Object) {
    let tag: unsafe extern "C" fn(Object, Object) -> isize = send_fn();
    // SAFETY: `sender` is the NSMenuItem, and `tag` has this signature.
    let tag = unsafe { tag(sender, selector(c"tag")) };
    let what = match tag {
        TAG_OPEN => TrayCommand::Open,
        TAG_TAKEOVER => TrayCommand::ToggleTakeover,
        TAG_QUIT => TrayCommand::Quit,
        TAG_UPDATE => TrayCommand::Update,
        _ => return,
    };
    if let Some(state) = STATE.lock().as_ref() {
        let _ = state.commands.send(what);
    }
}

/// An instance of `RoutgenieTrayTarget`, the class made on first use.
fn make_target() -> Object {
    static CLASS: OnceLock<usize> = OnceLock::new();
    let class_ptr = *CLASS.get_or_init(|| {
        // SAFETY: a NUL-terminated name for a new subclass of NSObject.
        let new = unsafe {
            objc_allocateClassPair(class(c"NSObject"), c"RoutgenieTrayTarget".as_ptr(), 0)
        };
        if new.is_null() {
            return 0;
        }
        // SAFETY: `command` takes (self, _cmd, sender) and returns nothing, as "v@:@" says.
        unsafe {
            class_addMethod(
                new,
                selector(c"command:"),
                command as extern "C" fn(Object, Object, Object) as *const c_void,
                c"v@:@".as_ptr(),
            );
        }
        // SAFETY: the class is complete.
        unsafe { objc_registerClassPair(new) };
        new as usize
    });
    if class_ptr == 0 {
        return std::ptr::null_mut();
    }
    send0(send0(class_ptr as Object, c"alloc"), c"init")
}

fn menu_item(title: &str, tag: isize, target: Object) -> Object {
    let make: unsafe extern "C" fn(Object, Object, Object, Object, Object) -> Object = send_fn();
    // SAFETY: the signature of `initWithTitle:action:keyEquivalent:` on a fresh NSMenuItem.
    let item = unsafe {
        make(
            send0(class(c"NSMenuItem"), c"alloc"),
            selector(c"initWithTitle:action:keyEquivalent:"),
            string(title),
            selector(c"command:"),
            string(""),
        )
    };
    let set_tag: unsafe extern "C" fn(Object, Object, isize) = send_fn();
    // SAFETY: `item` is an NSMenuItem and `setTag:` takes an integer.
    unsafe { set_tag(item, selector(c"setTag:"), tag) };
    send1(item, c"setTarget:", target);
    item
}

fn set_flag(object: Object, sel: &std::ffi::CStr, on: bool) {
    let f: unsafe extern "C" fn(Object, Object, u8) = send_fn();
    // SAFETY: a setter that takes a `BOOL`.
    unsafe { f(object, selector(sel), u8::from(on)) };
}

fn status_bar() -> Object {
    send0(class(c"NSStatusBar"), c"systemStatusBar")
}

/// Brings the icon and its menu in line with the state. Main thread.
fn refresh() {
    pooled(|| {
        let mut guard = STATE.lock();
        let Some(state) = guard.as_mut() else {
            return;
        };
        if !state.visible {
            if state.item != 0 {
                send1(status_bar(), c"removeStatusItem:", state.item as Object);
                state.item = 0;
            }
            return;
        }
        if state.target == 0 {
            state.target = make_target() as usize;
        }
        let target = state.target as Object;
        if target.is_null() {
            return;
        }
        if state.item == 0 {
            let make: unsafe extern "C" fn(Object, Object, f64) -> Object = send_fn();
            // SAFETY: `statusItemWithLength:` takes a length; -1 is the variable length.
            let item = unsafe { make(status_bar(), selector(c"statusItemWithLength:"), -1.0) };
            if item.is_null() {
                return;
            }
            send0(item, c"retain");
            state.item = item as usize;
            let bytes: unsafe extern "C" fn(Object, Object, *const u8, usize) -> Object = send_fn();
            // SAFETY: `dataWithBytes:length:` copies `icon`.
            let data = unsafe {
                bytes(
                    class(c"NSData"),
                    selector(c"dataWithBytes:length:"),
                    state.icon.as_ptr(),
                    state.icon.len(),
                )
            };
            let image = send1(send0(class(c"NSImage"), c"alloc"), c"initWithData:", data);
            if !image.is_null() {
                let set_size: unsafe extern "C" fn(Object, Object, CGSize) = send_fn();
                // SAFETY: `image` is an NSImage, and `setSize:` takes an NSSize.
                unsafe {
                    set_size(
                        image,
                        selector(c"setSize:"),
                        CGSize {
                            width: 18.0,
                            height: 18.0,
                        },
                    );
                }
                send1(send0(item, c"button"), c"setImage:", image);
            }
        }
        let labels = (state.labels)(state.update.as_deref());
        let menu = send0(send0(class(c"NSMenu"), c"alloc"), c"init");
        let add = |entry: Object| {
            send1(menu, c"addItem:", entry);
        };
        add(menu_item(&labels.open, TAG_OPEN, target));
        let takeover = menu_item(&labels.takeover, TAG_TAKEOVER, target);
        let set_state: unsafe extern "C" fn(Object, Object, isize) = send_fn();
        // SAFETY: `setState:` takes an integer: 1 is "on".
        unsafe {
            set_state(
                takeover,
                selector(c"setState:"),
                isize::from(state.takeover),
            )
        };
        add(takeover);
        if let Some(text) = &labels.update {
            add(menu_item(text, TAG_UPDATE, target));
        }
        add(send0(class(c"NSMenuItem"), c"separatorItem"));
        add(menu_item(&labels.quit, TAG_QUIT, target));
        send1(state.item as Object, c"setMenu:", menu);
        set_flag(state.item as Object, c"setVisible:", true);
    });
}

/// Sets up the commands the menu sends (once); the icon is shown separately with
/// [`set_visible`]. `icon` is a PNG.
pub fn install(labels: LabelFn, icon: &'static [u8]) -> Option<flume::Receiver<TrayCommand>> {
    let mut state = STATE.lock();
    if state.is_some() {
        return None;
    }
    let (commands, receiver) = flume::unbounded();
    *state = Some(State {
        labels,
        icon,
        commands,
        visible: false,
        takeover: false,
        update: None,
        item: 0,
        target: 0,
    });
    Some(receiver)
}

fn change(update: impl FnOnce(&mut State)) {
    if let Some(state) = STATE.lock().as_mut() {
        update(state);
    }
    on_main(refresh);
}

/// Shows or hides the icon.
pub fn set_visible(visible: bool) -> bool {
    change(|s| s.visible = visible);
    visible
}

/// Checks or unchecks "Open folders in Routgenie Explorer".
pub fn set_takeover(on: bool) {
    change(|s| s.takeover = on);
}

/// Shows the update entry for `version`, or none.
pub fn set_update(version: Option<String>) {
    change(|s| s.update = version);
}

/// Takes the icon away.
pub fn remove() {
    change(|s| s.visible = false);
}

/// Shows a notification (through the system's `osascript`, which needs no setup).
pub fn notify(title: &str, text: &str) {
    let quote = |s: &str| {
        let mut out = String::from("\"");
        for c in s.chars() {
            if c == '\\' || c == '"' {
                out.push('\\');
            }
            out.push(c);
        }
        out.push('"');
        out
    };
    let script = format!(
        "display notification {} with title {}",
        quote(text),
        quote(title)
    );
    let _ = std::process::Command::new("osascript")
        .arg("-e")
        .arg(script)
        .spawn();
}
