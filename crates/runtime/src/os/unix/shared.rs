//! Files as memory, and memory that processes share.

use super::{FROM_NO_FILE, mmap, munmap};
use crate::late::late;
use core::ffi::c_int;
use core::ops::Range;
use core::ptr::null_mut;
use core::slice;

late! {
    fn msync(at: *mut u8, size: usize, how: c_int) -> c_int;
    fn madvise(at: *mut u8, size: usize, what: c_int) -> c_int;
}

/// What a program can ask for.
const READ: c_int = 1;
const WRITE: c_int = 2;

/// What a program can't ask for: a place where something else can be.
const FIXED: c_int = 0x10;

/// Memory that can be read. It is given back when this is dropped.
pub struct Shared {
    start: *mut u8,
    size: usize,
    is_writable: bool,
}

impl Shared {
    /// A part of a file, or empty memory if its number is -1. Returns `None` after a failure.
    pub fn new(size: usize, allow: c_int, flags: c_int, file: c_int, offset: i64) -> Option<Shared> {
        let flags = flags & !FIXED | if file < 0 { FROM_NO_FILE } else { 0 };
        // SAFETY: a new mapping doesn't touch any existing memory.
        let start = unsafe { mmap(null_mut(), size, allow | READ, flags, file, offset) };
        (start as isize != -1).then(|| Shared { start, size, is_writable: allow & WRITE != 0 })
    }

    pub fn bytes(&self) -> &[u8] {
        // SAFETY: all of it can be read until this is dropped. What other processes write there meanwhile only
        // changes which bytes are found.
        unsafe { slice::from_raw_parts(self.start, self.size) }
    }

    pub fn bytes_mut(&mut self) -> &mut [u8] {
        assert!(self.is_writable, "the library asks before");
        // SAFETY: as above, and it can be written too.
        unsafe { slice::from_raw_parts_mut(self.start, self.size) }
    }

    /// Writes a part to the file. Returns a negative number after a failure.
    pub fn save(&self, range: Range<usize>, how: c_int) -> c_int {
        let part = &self.bytes()[range];
        // SAFETY: the part is inside of this.
        unsafe { msync(part.as_ptr().cast_mut(), part.len(), how) }
    }

    /// Tells the system what happens next to a part. Returns a negative number after a failure.
    pub fn advise(&mut self, range: Range<usize>, what: c_int) -> c_int {
        let part = &self.bytes()[range];
        // SAFETY: the part is inside of this, and nobody else has a reference to it.
        unsafe { madvise(part.as_ptr().cast_mut(), part.len(), what) }
    }
}

impl Drop for Shared {
    fn drop(&mut self) {
        // SAFETY: the mapping was made in `new`, and nothing refers to it any more.
        unsafe { munmap(self.start, self.size) };
    }
}
