//! Memory straight from the system: for compiled code, and for the program's stack.

use crate::os::*;
use core::ops::Range;
use core::ptr::null_mut;

/// The largest page size of the supported systems.
pub const PAGE: usize = 1 << 14;

/// A stretch of memory that is given back when this is dropped.
pub struct Mapping {
    start: *mut u8,
    size: usize,
}

impl Mapping {
    /// Zeroed memory. It only takes up space where it is touched.
    pub fn new(size: usize) -> Mapping {
        let size = size.next_multiple_of(PAGE).max(PAGE);
        let flags = MAP_PRIVATE | MAP_ANONYMOUS | MAP_NORESERVE;
        // SAFETY: a new mapping doesn't touch any existing memory.
        let start = unsafe { mmap(null_mut(), size, PROT_READ | PROT_WRITE, flags, -1, 0) };
        assert!(start as isize != -1, "the system has no memory left");
        Mapping { start: start.cast(), size }
    }

    pub fn range(&self) -> Range<usize> {
        self.start as usize..self.start as usize + self.size
    }

    pub fn start(&self) -> *mut u8 {
        self.start
    }

    /// Keeps the memory for as long as the program runs.
    pub fn keep(self) -> Range<usize> {
        let range = self.range();
        core::mem::forget(self);
        range
    }

    /// Changes what may be done with the first `size` bytes.
    pub fn protect(&self, size: usize, allow: i32) {
        assert!(size <= self.size);
        // SAFETY: the range is inside of this mapping, and only `self` knows its address.
        let result = unsafe { mprotect(self.start.cast(), size, allow) };
        assert!(result == 0, "the system refused to change the memory's protection");
    }
}

impl Drop for Mapping {
    fn drop(&mut self) {
        // SAFETY: the mapping was made in `new`, and nothing refers to it any more.
        unsafe { munmap(self.start.cast(), self.size) };
    }
}

/// Machine code that is ready to run. It can't be changed.
pub struct Code {
    memory: Mapping,
    size: usize,
}

// SAFETY: the memory belongs to the mapping alone, whichever thread has it.
unsafe impl Send for Mapping {}
// SAFETY: the memory can't be written to, so any thread may read it.
unsafe impl Sync for Code {}

impl Code {
    /// Gets memory of `size` bytes, lets `fill` write the code, and locks it.
    pub fn new(size: usize, fill: impl FnOnce(&mut [u8])) -> Code {
        let memory = Mapping::new(size);
        // SAFETY: the mapping is new, zeroed and at least `size` bytes long.
        fill(unsafe { core::slice::from_raw_parts_mut(memory.start(), size) });
        memory.protect(memory.size, PROT_READ | PROT_EXEC);
        publish_code(memory.start(), size);
        Code { memory, size }
    }

    pub fn range(&self) -> Range<usize> {
        self.memory.range()
    }

    pub fn bytes(&self) -> &[u8] {
        // SAFETY: the first `size` bytes were filled in `new`, and they can't be changed.
        unsafe { core::slice::from_raw_parts(self.memory.start(), self.size) }
    }
}
