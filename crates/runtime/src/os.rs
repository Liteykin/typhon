//! What the runtime needs from the operating system. Each kind has its own file with the same
//! functions, so that nothing outside of here has to know where it runs. What is the same
//! everywhere is here.

use crate::room::Room;
use alloc::vec::Vec;
use core::ffi::{CStr, c_int};
use core::mem::MaybeUninit;

pub mod signals;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;
#[cfg(unix)]
pub use unix::*;
#[cfg(windows)]
pub use windows::*;

/// What a program may do with some memory.
#[derive(Clone, Copy)]
pub enum Access {
    Nothing,
    Change,
    Run,
}

/// Where a program was when an instruction couldn't run.
pub struct Fault {
    /// The address of the instruction.
    pub at: usize,
    /// The registers that lead to the callers. Only ARM has a `link`.
    pub frame: usize,
    pub link: usize,
    pub stack: usize,
    /// The address that the instruction may not access, if that is why.
    pub address: Option<usize>,
}

/// Decides what happens after a fault.
pub trait Handler {
    /// Returns where the program goes on. `None` says that the fault isn't one of the program, and
    /// it crashes as it would without a handler.
    fn handle(fault: &Fault) -> Option<usize>;
}

/// The most bytes to read or to write at once. With more, macOS fails, and Windows takes no larger
/// numbers.
pub const MOST_AT_ONCE: usize = c_int::MAX as usize;

/// Whether a signal interrupted the last system function.
pub fn was_interrupted() -> bool {
    last_error() == INTERRUPTED
}

/// Repeats a system function until no signal interrupts it.
pub fn again(mut call: impl FnMut() -> isize) -> isize {
    loop {
        let result = call();
        if result >= 0 || !was_interrupted() {
            return result;
        }
    }
}

/// Opens a file. Returns its number, or a negative one after a failure.
pub fn open_file(path: &CStr, flags: c_int, mode: c_int) -> c_int {
    again(|| open_once(path, flags, mode)) as c_int
}

/// Reads once. Returns the number of bytes, or a negative one after a failure.
pub fn read_to(file: c_int, room: &mut Room) -> isize {
    filled(room, |free| again(|| read_once(file, free)))
}

/// The same, but this fails if the program has to look at a signal first.
pub fn read_unless_signal(file: c_int, room: &mut Room) -> isize {
    filled(room, |free| signals::wait_until_signal(|| read_once(file, free)))
}

/// Notes what [`read_once`] has written.
fn filled(room: &mut Room, read: impl FnOnce(&mut [MaybeUninit<u8>]) -> isize) -> isize {
    let count = read(room.free());
    // SAFETY: `read_once` returns how many bytes it has written.
    unsafe { room.note(count.max(0) as usize) };
    count
}

/// Reads once with `read`, and appends to `all`, which gets room for at least `least` more bytes.
pub fn read_more(file: c_int, all: &mut Vec<u8>, least: usize, read: fn(c_int, &mut Room) -> isize) -> isize {
    all.reserve(least);
    let mut room = Room::new(all.spare_capacity_mut());
    let count = read(file, &mut room);
    let size = room.filled().len();
    // SAFETY: the room was the unused part of `all`, and this many bytes of it are written.
    unsafe { all.set_len(all.len() + size) };
    count
}

/// Writes everything. Returns whether that worked.
pub fn write_all(file: c_int, mut bytes: &[u8]) -> bool {
    while !bytes.is_empty() {
        let Ok(count) = usize::try_from(again(|| write_once(file, bytes))) else { return false };
        bytes = &bytes[count..];
    }
    true
}

/// Writes a message to standard error.
pub fn complain(text: &str) {
    write_text(2, text.as_bytes());
}
