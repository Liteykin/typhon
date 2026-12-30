//! Signals. One can come at any moment, so all that happens then is a note. The program looks for
//! notes in its loops, and after each system function that a signal interrupted.

use super::{INTERRUPTED, fail_with, was_interrupted};
use core::ffi::{c_int, c_void};
use core::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// A bit for each signal that came and that nobody has asked for yet. The first signal is 1.
static CAME: AtomicU64 = AtomicU64::new(0);

unsafe extern "C" {
    fn signal(number: c_int, action: usize) -> usize;
    safe fn siginterrupt(number: c_int, ends_calls: c_int) -> c_int;
}

const USUAL: usize = 0;
const IGNORE: usize = 1;
const FAILED: usize = usize::MAX;

extern "C" fn note(number: c_int) {
    CAME.fetch_or(1 << ((number as u32 - 1) % 64), Relaxed);
}

pub fn has_come() -> bool {
    CAME.load(Relaxed) != 0
}

/// The lowest signal that came, or 0. After that, it counts as seen.
pub fn take() -> i64 {
    let all = CAME.load(Relaxed);
    if all == 0 {
        return 0;
    }
    let lowest = all.trailing_zeros();
    CAME.fetch_and(!(1 << lowest), Relaxed);
    i64::from(lowest) + 1
}

/// Repeats a system function until no signal interrupts it, or the program has to look at that
/// signal first.
pub fn until_signal(mut call: impl FnMut() -> isize) -> isize {
    loop {
        let result = call();
        if result >= 0 || !was_interrupted() || has_come() {
            return result;
        }
    }
}

/// The same for a function that waits. A signal that is already there comes first, because it doesn't
/// end the waiting anymore.
pub fn wait_until_signal(call: impl FnMut() -> isize) -> isize {
    if has_come() { fail_with(INTERRUPTED) as isize } else { until_signal(call) }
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
