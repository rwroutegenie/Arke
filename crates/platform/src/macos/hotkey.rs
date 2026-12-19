//! Keys that work in every program, through Carbon's `RegisterEventHotKey`: it needs no
//! permission, and the system delivers a press to the app even when another program has the
//! focus. Presses arrive on the main thread's event loop, which GPUI runs.

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};

use parking_lot::Mutex;

use crate::hotkey::{Chord, HotkeyError};

#[repr(C)]
struct EventTypeSpec {
    class: u32,
    kind: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct EventHotKeyId {
    signature: u32,
    id: u32,
}

type Handler = extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> i32;

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    fn GetApplicationEventTarget() -> *mut c_void;
    fn InstallEventHandler(
        target: *mut c_void,
        handler: Handler,
        count: u32,
        list: *const EventTypeSpec,
        user_data: *mut c_void,
        out: *mut *mut c_void,
    ) -> i32;
    fn RegisterEventHotKey(
        code: u32,
        modifiers: u32,
        id: EventHotKeyId,
        target: *mut c_void,
        options: u32,
        out: *mut *mut c_void,
    ) -> i32;
    fn UnregisterEventHotKey(hotkey: *mut c_void) -> i32;
    fn GetEventParameter(
        event: *mut c_void,
        name: u32,
        kind: u32,
        actual_kind: *mut u32,
        size: u32,
        actual_size: *mut u32,
        data: *mut c_void,
    ) -> i32;
}

const fn four(code: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*code)
}

const CMD: u32 = 0x0100;
const SHIFT: u32 = 0x0200;
const OPTION: u32 = 0x0800;
const CONTROL: u32 = 0x1000;
/// `eventHotKeyExistsErr`.
const TAKEN: i32 = -9878;
/// `eventNotHandledErr`.
const NOT_HANDLED: i32 = -9874;

/// Who gets the presses of each registered key, by its number.
static LISTENERS: Mutex<Option<HashMap<u32, flume::Sender<()>>>> = Mutex::new(None);
static NEXT: AtomicU32 = AtomicU32::new(1);

/// The macOS virtual key code of a key name (the ANSI layout's positions), `None` for a name
/// that has none.
fn key_code(key: &str) -> Option<u32> {
    let mut chars = key.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        return Some(match c {
            'a' => 0,
            's' => 1,
            'd' => 2,
            'f' => 3,
            'h' => 4,
            'g' => 5,
            'z' => 6,
            'x' => 7,
            'c' => 8,
            'v' => 9,
            'b' => 11,
            'q' => 12,
            'w' => 13,
            'e' => 14,
            'r' => 15,
            'y' => 16,
            't' => 17,
            '1' => 18,
            '2' => 19,
            '3' => 20,
            '4' => 21,
            '6' => 22,
            '5' => 23,
            '=' => 24,
            '9' => 25,
            '7' => 26,
            '-' => 27,
            '8' => 28,
            '0' => 29,
            ']' => 30,
            'o' => 31,
            'u' => 32,
            '[' => 33,
            'i' => 34,
            'p' => 35,
            'l' => 37,
            'j' => 38,
            '\'' => 39,
            'k' => 40,
            ';' => 41,
            '\\' => 42,
            ',' => 43,
            '/' => 44,
            'n' => 45,
            'm' => 46,
            '.' => 47,
            '`' => 50,
            _ => return None,
        });
    }
    if let Some(n) = key.strip_prefix('f').and_then(|n| n.parse::<u32>().ok()) {
        return Some(match n {
            1 => 122,
            2 => 120,
            3 => 99,
            4 => 118,
            5 => 96,
            6 => 97,
            7 => 98,
            8 => 100,
            9 => 101,
            10 => 109,
            11 => 103,
            12 => 111,
            13 => 105,
            14 => 107,
            15 => 113,
            16 => 106,
            17 => 64,
            18 => 79,
            19 => 80,
            20 => 90,
            _ => return None,
        });
    }
    Some(match key {
        "enter" => 36,
        "tab" => 48,
        "space" => 49,
        "backspace" => 51,
        "escape" => 53,
        "insert" => 114,
        "home" => 115,
        "pageup" => 116,
        "delete" => 117,
        "end" => 119,
        "pagedown" => 121,
        "left" => 123,
        "right" => 124,
        "down" => 125,
        "up" => 126,
        _ => return None,
    })
}

extern "C" fn pressed(_next: *mut c_void, event: *mut c_void, _user: *mut c_void) -> i32 {
    let mut id = EventHotKeyId {
        signature: 0,
        id: 0,
    };
    // SAFETY: `event` is the live event the system gave us, and `id` has the size passed.
    let status = unsafe {
        GetEventParameter(
            event,
            four(b"----"),
            four(b"hkid"),
            std::ptr::null_mut(),
            size_of::<EventHotKeyId>() as u32,
            std::ptr::null_mut(),
            (&raw mut id).cast(),
        )
    };
    if status != 0 {
        return NOT_HANDLED;
    }
    let sender = LISTENERS.lock().as_ref().and_then(|m| m.get(&id.id).cloned());
    match sender {
        Some(sender) => {
            let _ = sender.send(());
            0
        }
        None => NOT_HANDLED,
    }
}

/// Installs the one handler for every key's press, the first time.
fn install_handler() -> Result<(), HotkeyError> {
    static INSTALLED: OnceLock<bool> = OnceLock::new();
    let ok = *INSTALLED.get_or_init(|| {
        let spec = EventTypeSpec {
            class: four(b"keyb"),
            kind: 5,
        };
        // SAFETY: no arguments.
        let target = unsafe { GetApplicationEventTarget() };
        // SAFETY: `spec` is one live event type; the handler is a plain function.
        let status = unsafe {
            InstallEventHandler(
                target,
                pressed,
                1,
                &raw const spec,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        status == 0
    });
    if ok {
        Ok(())
    } else {
        Err(HotkeyError::Failed("the key handler could not start".to_owned()))
    }
}

/// A registered key; dropping it gives the key back.
pub struct Registration {
    hotkey: *mut c_void,
    id: u32,
}

// SAFETY: the reference is only given back to the system, which allows it from any thread.
unsafe impl Send for Registration {}

impl Drop for Registration {
    fn drop(&mut self) {
        // SAFETY: made by `RegisterEventHotKey`, given back once.
        unsafe { UnregisterEventHotKey(self.hotkey) };
        if let Some(map) = LISTENERS.lock().as_mut() {
            map.remove(&self.id);
        }
    }
}

/// Registers `chord`; each press sends `()` to `presses`. The key is Control, Option, Shift and
/// Command for `ctrl`, `alt`, `shift` and `win` (the Windows key's place).
///
/// # Errors
/// [`HotkeyError::Taken`] when another program has the key, [`HotkeyError::Unsupported`] for a
/// key with no macOS code.
pub fn register(chord: &Chord, presses: flume::Sender<()>) -> Result<Registration, HotkeyError> {
    let code = key_code(&chord.key).ok_or(HotkeyError::Unsupported)?;
    install_handler()?;
    let mut modifiers = 0;
    for (on, flag) in [
        (chord.ctrl, CONTROL),
        (chord.alt, OPTION),
        (chord.shift, SHIFT),
        (chord.win, CMD),
    ] {
        if on {
            modifiers |= flag;
        }
    }
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    LISTENERS
        .lock()
        .get_or_insert_with(HashMap::new)
        .insert(id, presses);
    let mut hotkey: *mut c_void = std::ptr::null_mut();
    // SAFETY: `hotkey` is valid for the call to write the reference to.
    let status = unsafe {
        RegisterEventHotKey(
            code,
            modifiers,
            EventHotKeyId {
                signature: four(b"ARKE"),
                id,
            },
            GetApplicationEventTarget(),
            0,
            &raw mut hotkey,
        )
    };
    if status != 0 || hotkey.is_null() {
        if let Some(map) = LISTENERS.lock().as_mut() {
            map.remove(&id);
        }
        return Err(if status == TAKEN {
            HotkeyError::Taken
        } else {
            HotkeyError::Failed(format!("the system refused the key (error {status})"))
        });
    }
    Ok(Registration { hotkey, id })
}
