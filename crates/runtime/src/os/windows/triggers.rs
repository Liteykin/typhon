//! What the system does when a signal comes. The C library makes signals of a few keys and faults.

use super::*;
use core::sync::atomic::AtomicPtr;

#[link(name = "ucrtbase", kind = "raw-dylib")]
unsafe extern "C" {
    fn signal(number: c_int, action: usize) -> usize;
}

#[link(name = "kernel32", kind = "raw-dylib")]
unsafe extern "system" {
    fn CreateEventW(security: *const c_void, stays: c_int, is_set: c_int, name: *const u16) -> Handle;
    safe fn SetEvent(event: Handle) -> c_int;
    safe fn ResetEvent(event: Handle) -> c_int;
}

const USUAL: usize = 0;
const IGNORE: usize = 1;
/// Changes nothing.
const ASK: usize = 2;
const FAILED: usize = usize::MAX;

/// The system sets this when a signal comes, for a program that waits.
static CAME: AtomicPtr<c_void> = AtomicPtr::new(null_mut());

/// Something to wait for until the next signal comes.
pub fn next_signal() -> Handle {
    let mut event = CAME.load(Relaxed);
    if event.is_null() {
        // SAFETY: the event has no name.
        event = unsafe { CreateEventW(null(), 1, 0, null()) };
        CAME.store(event, Relaxed);
    }
    ResetEvent(event);
    event
}

/// The system calls this in another thread for a key.
extern "C" fn note(number: c_int) {
    // SAFETY: this function may run at any moment. The C library forgets it after each signal.
    unsafe { signal(number, note as extern "C" fn(c_int) as usize) };
    signals::note(number);
    let event = CAME.load(Relaxed);
    if !event.is_null() {
        SetEvent(event);
    }
}

/// Decides what a signal does: 0 for what it usually does, 1 for nothing, and 2 for a note. With 3,
/// nothing changes. Returns what it did before in the same way, or -1 after a failure.
pub fn set(number: c_int, action: i64) -> i64 {
    let own = note as extern "C" fn(c_int) as usize;
    // SAFETY: `note` may run at any moment.
    match unsafe { signal(number, [USUAL, IGNORE, own, ASK][action as usize % 4]) } {
        FAILED => fail_with(WRONG_ARGUMENT).into(),
        USUAL => 0,
        IGNORE => 1,
        _ => 2,
    }
}
