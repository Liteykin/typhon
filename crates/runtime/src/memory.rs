//! Memory straight from the system: for compiled code, and for the program's stack.

use crate::os::{self, Access};
use core::ops::Range;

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
        Mapping::with(size, Access::Change)
    }

    /// The same, but nothing may be done with it yet.
    pub fn reserved(size: usize) -> Mapping {
        Mapping::with(size, Access::Nothing)
    }

    fn with(size: usize, access: Access) -> Mapping {
        let size = size.next_multiple_of(PAGE).max(PAGE);
        let start = os::new_memory(size, access);
        assert!(!start.is_null(), "the system has no memory left");
        Mapping { start, size }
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

    /// Changes what may be done with a part of it.
    pub fn allow(&self, part: Range<usize>, access: Access) {
        assert!(part.start <= part.end && part.end <= self.size);
        // SAFETY: the part is inside of this mapping, and only `self` knows its address.
        let is_done = unsafe { os::allow(self.start.add(part.start), part.len(), access) };
        assert!(is_done, "the system refused to change the memory's protection");
    }
}

impl Drop for Mapping {
    fn drop(&mut self) {
        // SAFETY: the mapping was made in `new`, and nothing refers to it any more.
        unsafe { os::free_memory(self.start, self.size) };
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
        memory.allow(0..memory.size, Access::Run);
        os::publish_code(memory.start(), size);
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
