//! System calls for the library, which decides itself what a failure means.
//!
//! A call that fails returns less than 0 or something empty, and [`last_failure`] says why.

use crate::lists::List;
use crate::objects::Ref;
use crate::os::signals::{until_signal, wait_until_signal};
use crate::os::{self, numbered};
use crate::room::Room;
use crate::text::{self, Text};
use crate::{Context, bytes};
use alloc::{ffi::CString, string::String, vec};
use core::ffi::c_int;
use core::mem::MaybeUninit;
use core::sync::atomic::{AtomicI32, Ordering::Relaxed};

/// Why the last call failed.
static FAILURE: AtomicI32 = AtomicI32::new(0);

/// Keeps the reason if a call failed.
pub fn noted(result: i64) -> i64 {
    if result < 0 {
        FAILURE.store(os::last_error(), Relaxed);
    }
    result
}

/// A text of the system, or an empty one if there is none, which is a failure.
pub fn noted_text(text: Option<String>) -> String {
    text.unwrap_or_else(|| {
        noted(-1);
        String::new()
    })
}

pub fn clear_failure() {
    FAILURE.store(0, Relaxed);
}

/// The number for why the last call failed.
pub fn last_failure(_: &mut Context) -> i64 {
    FAILURE.load(Relaxed).into()
}

/// The number that says that something would have to wait.
pub fn busy_number(_: &mut Context) -> i64 {
    os::BUSY.into()
}

/// Stands for the routines that the library doesn't use on this system.
pub fn miss(_: &mut Context) {
    os::complain("Typhon has a bug: the program needs a function that this system doesn't have.\n");
    os::leave(70);
}

/// A call that takes only numbers.
pub fn call(_: &mut Context, what: i64, a: i64, b: i64) -> i64 {
    let call = || numbered::call(what, a, b) as isize;
    noted(if numbered::waits(what) { wait_until_signal(call) } else { until_signal(call) } as i64)
}

/// Moves the place in a file. Returns the new one.
pub fn seek(_: &mut Context, file: i64, offset: i64, whence: i64) -> i64 {
    noted(os::lseek(file as c_int, offset, whence as c_int))
}

/// Opens a file for its number.
pub fn open(_: &mut Context, path: Text, flags: i64, mode: i64) -> i64 {
    let Ok(path) = CString::new(path.str()) else { return -1 };
    let flags = flags as c_int | os::CLOSE_ON_EXEC;
    noted(wait_until_signal(|| os::open_once(&path, flags, mode as c_int)) as i64)
}

/// Reads once, at most this many bytes.
pub fn read(cx: &mut Context, file: i64, size: i64) -> Ref {
    let mut data = vec![MaybeUninit::uninit(); size.clamp(0, 1 << 30) as usize];
    let mut room = Room::new(&mut data);
    let count = os::read_unless_signal(file as c_int, &mut room);
    clear_failure();
    noted(count as i64);
    let data = room.filled();
    bytes::new(cx, data.len(), |all| all.copy_from_slice(data))
}

/// Writes once, from a place in the data on. Returns the number of bytes.
pub fn write(cx: &mut Context, file: i64, data: List, start: i64) -> i64 {
    let data = data.bytes(cx).get(start as usize..).unwrap_or_default();
    noted(wait_until_signal(|| os::write_once(file as c_int, data)) as i64)
}

/// Something that the system can say: what a failure or a signal means, who has logged in, what the
/// system is, or where a terminal is.
pub fn say(cx: &mut Context, what: i64, number: i64) -> Ref {
    let found = noted_text(numbered::say(what, number as c_int));
    text::new(cx, &[&found])
}

/// Ends the program without doing anything else.
pub fn leave(_: &mut Context, code: i64) {
    os::leave(code as i32)
}
