//! Signals. One can come at any moment, so all that happens then is a note. The program looks for
//! notes in its loops, and after each system function that a signal interrupted.

use super::{INTERRUPTED, fail_with, was_interrupted};
use core::ffi::c_int;
use core::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// A bit for each signal that came and that nobody has asked for yet. The first signal is 1.
static CAME: AtomicU64 = AtomicU64::new(0);

/// Notes a signal. This only changes a number, which is fine at any moment.
pub fn note(number: c_int) {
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
