//! The text of a traceback, in the same format as Python's, so that other tools can read it.

use alloc::collections::VecDeque;
use alloc::{
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use typhon_abi::Failure;
use typhon_abi::near::ONLY_SHOWN;

/// How many places are shown from each end of a long traceback.
const SHOWN: usize = 10;
/// How often the same place is shown in a row.
const REPEATS: usize = 3;

/// How many exceptions of a group are shown, and how many groups that are in each other.
const WIDTH: usize = 15;
pub const DEPTH: usize = 10;

/// An exception and where it was raised.
pub struct Raised<T> {
    pub trace: Trace<T>,
    pub kind: String,
    pub message: String,
    /// More lines for below the message.
    pub notes: String,
    /// Whether it is the cause of the next one. Otherwise, the next one was raised while it was
    /// handled.
    pub is_cause: bool,
    /// The exit code if this is a `SystemExit`, which has no traceback.
    pub status: Option<i32>,
    /// What an `ExceptionGroup` contains, each with what led to it.
    pub inner: Vec<Vec<Raised<T>>>,
}

/// The text for exceptions that led to each other. `entry` returns the lines for a place.
pub fn show<T: Copy + PartialEq>(all: &[Raised<T>], entry: impl Fn(T) -> String, color: bool) -> String {
    let mut page = Page { out: String::new(), entry, color, depth: 0, needs_end: false };
    page.add_all(all);
    page.out
}

struct Page<E> {
    out: String,
    entry: E,
    color: bool,
    /// How many groups are around this point. The first one counts for itself too.
    depth: usize,
    /// Whether the last group still needs a line below it.
    needs_end: bool,
}

impl<E> Page<E> {
    fn add_all<T: Copy + PartialEq>(&mut self, all: &[Raised<T>])
    where
        E: Fn(T) -> String,
    {
        for (index, raised) in all.iter().enumerate() {
            if index > 0 {
                self.add(match all[index - 1].is_cause {
                    true => "\nThe above exception was the direct cause of the following exception:\n\n",
                    false => "\nDuring handling of the above exception, another exception occurred:\n\n",
                });
            }
            let is_group = !raised.inner.is_empty();
            if is_group && self.depth > DEPTH {
                self.add(&format!("... (max_group_depth is {DEPTH})\n"));
                continue;
            }
            let is_first = is_group && self.depth == 0;
            self.depth += is_first as usize;
            let mut text = String::new();
            raised.trace.show(&mut text, &self.entry);
            if !text.is_empty() {
                let title = if is_group { "Exception Group Traceback" } else { "Traceback" };
                self.add_after(if is_first { '+' } else { '|' }, &format!("{title} (most recent call last):\n"));
            }
            let kind = &raised.kind;
            text += &if self.color { format!("\x1b[1;31m{kind}\x1b[0m") } else { kind.clone() };
            text += &if raised.message.is_empty() { "\n".to_string() } else { format!(": {}\n", raised.message) };
            text += &raised.notes;
            self.add(&text);
            if is_group {
                self.add_inner(&raised.inner);
            }
            self.depth -= is_first as usize;
        }
    }

    /// What is in a group, with a line above each part.
    fn add_inner<T: Copy + PartialEq>(&mut self, inner: &[Vec<Raised<T>>])
    where
        E: Fn(T) -> String,
    {
        let count = inner.len().min(WIDTH + 1);
        for (index, part) in inner[..count].iter().enumerate() {
            // If this ends with a group, the line below that is enough.
            self.needs_end = index + 1 == count;
            let indent = "  ".repeat(self.depth);
            let start = if index == 0 { "+-" } else { "  " };
            let title = if index < WIDTH { (index + 1).to_string() } else { "...".into() };
            self.out += &format!("{indent}{start}+---------------- {title} ----------------\n");
            self.depth += 1;
            if index < WIDTH {
                self.add_all(part);
            } else {
                let more = inner.len() - WIDTH;
                self.add(&format!("and {more} more exception{}\n", if more > 1 { "s" } else { "" }));
            }
            if core::mem::take(&mut self.needs_end) {
                self.out += &format!("{indent}  +------------------------------------\n");
            }
            self.depth -= 1;
        }
    }

    fn add(&mut self, text: &str) {
        self.add_after('|', text);
    }

    /// Adds lines. In a group, each of them has this in front of it.
    fn add_after(&mut self, margin: char, text: &str) {
        for line in text.split_inclusive('\n') {
            if self.depth > 0 {
                self.out += &format!("{}{margin} ", "  ".repeat(self.depth));
            }
            self.out += line;
        }
    }
}

impl<T: Copy + PartialEq> Raised<T> {
    /// A failure that stops the program without becoming an exception.
    pub fn plain(trace: Trace<T>, failure: Failure, message: Option<String>) -> Raised<T> {
        let kind = failure.exception().unwrap_or("Typhon stopped").to_string();
        let message = message.unwrap_or(failure.message().to_string()).replace(ONLY_SHOWN, "");
        Raised { trace, kind, message, notes: String::new(), is_cause: false, status: None, inner: vec![] }
    }
}

/// The places that an error passed through, from the innermost to the outermost. It stays small
/// even for a million nested calls.
pub struct Trace<T> {
    inner: Vec<(T, usize)>,
    outer: VecDeque<(T, usize)>,
    hidden: usize,
}

impl<T: Copy + PartialEq> Default for Trace<T> {
    fn default() -> Trace<T> {
        Trace::new()
    }
}

impl<T: Copy + PartialEq> Trace<T> {
    pub const fn new() -> Trace<T> {
        Trace { inner: vec![], outer: VecDeque::new(), hidden: 0 }
    }

    pub fn add(&mut self, place: T) {
        let last = self.outer.back_mut().or(self.inner.last_mut());
        if let Some((_, times)) = last.filter(|(last, _)| *last == place) {
            *times += 1;
        } else if self.inner.len() < SHOWN {
            self.inner.push((place, 1));
        } else {
            self.outer.push_back((place, 1));
            if self.outer.len() > SHOWN {
                self.outer.pop_front();
                self.hidden += 1;
            }
        }
    }

    fn show(&self, out: &mut String, entry: impl Fn(T) -> String) {
        let show = |out: &mut String, &(place, times): &(T, usize)| {
            *out += &entry(place).repeat(times.min(REPEATS));
            if times > REPEATS {
                let more = times - REPEATS;
                *out += &format!("  [Previous line repeated {more} more time{}]\n", if more > 1 { "s" } else { "" });
            }
        };
        self.outer.iter().rev().for_each(|step| show(out, step));
        if self.hidden > 0 {
            *out += &format!("  [{} more lines]\n", self.hidden);
        }
        self.inner.iter().rev().for_each(|step| show(out, step));
    }
}

/// The exit code of the program: 1 for an exception, and 3 if only Typhon has to stop.
pub fn exit_code(failure: Failure) -> i32 {
    if failure.exception().is_some() { 1 } else { 3 }
}

#[test]
fn long_traces_keep_both_ends() {
    let mut trace = Trace::new();
    (0..1000).for_each(|n| trace.add(n));
    (0..5).for_each(|_| trace.add(7));
    let text = show(&[Raised::plain(trace, Failure::DivideByZero, None)], |n| format!("{n}\n"), false);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[1..5], ["7", "7", "7", "  [Previous line repeated 2 more times]"]);
    assert_eq!(lines[5..14], ["999", "998", "997", "996", "995", "994", "993", "992", "991"]);
    assert_eq!(lines[14], "  [981 more lines]");
    assert_eq!((lines[15], lines[24], lines[25]), ("9", "0", "ZeroDivisionError: division by zero"));
}
