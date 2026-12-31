//! Signals that a program has a function for.

use crate::Context;
use crate::calls::noted;
use crate::os::{signals, triggers};

/// Decides what a signal does: 0 for what it usually does, 1 for nothing, and 2 for a note. With 3,
/// nothing changes. Returns what it did before in the same way, or -1 after a failure.
pub fn catch(_: &mut Context, number: i64, action: i64) -> i64 {
    noted(triggers::set(number as i32, action))
}

/// The lowest signal that came, or 0. After that, it counts as seen.
pub fn next(_: &mut Context) -> i64 {
    signals::take()
}
