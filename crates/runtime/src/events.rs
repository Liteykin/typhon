//! Which of many files are ready: a queue of the system that is told once what to look at, and
//! `select`, which is told every time.

use crate::Context;
use crate::calls::{clear_failure, noted};
use crate::objects::Ref;
use crate::os::events::{queue, select};
use crate::text::{self, Text};
use alloc::{format, string::String, vec::Vec};
use core::ffi::c_int;

/// A queue: a new one, a change of what it looks at in a file, or a wait. That results in a text
/// with each file and what it is ready for.
pub fn use_queue(cx: &mut Context, what: i64, queue: i64, first: i64, second: i64, third: i64) -> Ref {
    let file = queue as c_int;
    clear_failure();
    let result = match what {
        0 => format!("{}", noted(queue::open().into())),
        1 => format!("{}", noted(queue::change(file, first as c_int, second, third).into())),
        _ => listed(queue::wait(file, first.clamp(1, 65536) as usize, second)),
    };
    text::new(cx, &[&result])
}

/// `select`, with a text that has each file and what to wait for: 1 to read, 2 to write and 4 for
/// something special. The answer has the same form.
pub fn choose(cx: &mut Context, files: Text, microseconds: i64) -> Ref {
    let numbers: Vec<i64> = files.str().split_whitespace().filter_map(|number| number.parse().ok()).collect();
    clear_failure();
    let result = listed(select(numbers.as_chunks().0, microseconds));
    text::new(cx, &[&result])
}

/// An empty text stands for a failure as well.
fn listed(all: Option<Vec<(i64, i64)>>) -> String {
    let Some(all) = all else {
        noted(-1);
        return String::new();
    };
    let all: Vec<String> = all.iter().map(|(file, events)| format!("{file} {events}")).collect();
    all.join(" ")
}
