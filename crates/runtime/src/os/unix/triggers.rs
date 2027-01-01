//! What the system does when a signal comes.

use super::signals;
use crate::late::late;
use core::ffi::{c_int, c_void};

late! {
    safe fn siginterrupt(number: c_int, ends_calls: c_int) -> c_int;
}

late! {
    fn signal(number: c_int, action: usize) -> usize;
}

const USUAL: usize = 0;
const IGNORE: usize = 1;
const FAILED: usize = usize::MAX;

extern "C" fn note(number: c_int) {
    signals::note(number);
}

/// Decides what a signal does: 0 for what it usually does, 1 for nothing, and 2 for a note. With 3,
/// nothing changes. Returns what it did before in the same way, or -1 after a failure.
pub fn set(number: c_int, action: i64) -> i64 {
    let own = note as *const c_void as usize;
    let set = |action| {
        // SAFETY: `note` only changes a number, which is fine at any moment, and all other actions
        // were set before.
        unsafe { signal(number, action) }
    };
    let old = set([USUAL, IGNORE, own, USUAL][action as usize % 4]);
    if old == FAILED {
        return -1;
    }
    match action {
        2 => _ = siginterrupt(number, 1),
        3 => {
            set(old);
            siginterrupt(number, (old == own).into());
        }
        _ => {}
    }
    match old {
        USUAL => 0,
        IGNORE => 1,
        _ => 2,
    }
}

/// Whoever writes to a pipe that nobody reads gets a failure and no signal, or the signal again.
pub fn ignore_broken_pipes(ignores: bool) {
    const BROKEN_PIPE: c_int = 13;
    // SAFETY: neither of the two calls code of the program.
    unsafe { signal(BROKEN_PIPE, if ignores { IGNORE } else { USUAL }) };
}
