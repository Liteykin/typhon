//! The memory for objects.
//!
//! Small pieces come from lists of free pieces, one list for each size, so getting one and giving
//! it back takes a few instructions. A program has a single heap and a single thread, so no locks
//! are needed.

use crate::memory::Mapping;
use alloc::alloc::{Layout, alloc, alloc_zeroed, dealloc, handle_alloc_error, realloc};
use alloc::boxed::Box;
use alloc::collections::BTreeSet;
use core::mem::{MaybeUninit, offset_of};
use core::ptr::null_mut;

/// Sizes are rounded up to a multiple of this.
pub const STEP: usize = 16;
/// Anything larger comes from the system's allocator.
pub const LARGEST: usize = 1024;
const SIZES: usize = LARGEST / STEP + 1;
/// How much memory to ask the system for at first. It doubles each time.
const FIRST_CHUNK: usize = 1 << 18;
const LAST_CHUNK: usize = 1 << 26;

/// Up to so many blocks are copied one by one.
const FEW_BLOCKS: usize = 8;

/// The memory between two multiples of [`STEP`]. Nobody has to have written all of it.
type Block = MaybeUninit<[u64; STEP / 8]>;

/// A free piece starts with the address of the next one.
struct Free {
    next: *mut Free,
}

#[repr(C)]
pub struct Heap {
    free: [*mut Free; SIZES],
    /// The memory from here to `end` was never used.
    next: usize,
    end: usize,
    chunk: usize,
    /// Only debug builds have this.
    watched: Option<Box<Watched>>,
}

/// What a debug build knows about the pieces, for finding leaks.
struct Watched {
    /// The pieces in use.
    used: BTreeSet<usize>,
    /// The free pieces. The usual lists only have what [`Heap::ready`] puts there.
    free: [*mut Free; SIZES],
}

impl Heap {
    pub const fn new() -> Heap {
        Heap { free: [null_mut(); SIZES], next: 0, end: 0, chunk: 0, watched: None }
    }

    /// The offset of the address of the first free piece for so many bytes.
    pub fn place_of_free(size: usize) -> Option<usize> {
        let index = size.div_ceil(STEP);
        (size <= LARGEST).then_some(offset_of!(Heap, free) + index * size_of::<*mut Free>())
    }

    /// The number of pieces in use, in a debug build.
    pub fn used(&self) -> usize {
        // Compiled code always takes the first of two that are ready, but maybe not the second.
        let ready = self.free.iter().filter(|first| !first.is_null()).count();
        self.watched.as_ref().map_or(0, |watched| watched.used.len() - ready)
    }

    /// Whether this is the address of a piece in use, in a debug build.
    pub fn has(&self, address: usize) -> bool {
        self.watched.as_ref().is_some_and(|watched| watched.used.contains(&address))
    }

    fn watched(&mut self) -> &mut Watched {
        self.watched.get_or_insert_with(|| Box::new(Watched { used: BTreeSet::new(), free: [null_mut(); SIZES] }))
    }

    /// Keeps track of a piece in a debug build.
    #[inline(always)]
    fn note(&mut self, memory: *mut u8) -> *mut u8 {
        if cfg!(debug_assertions) {
            self.watched().used.insert(memory as usize);
        }
        memory
    }

    /// The first of the free pieces with this index.
    #[inline(always)]
    fn first(&mut self, index: usize) -> &mut *mut Free {
        if cfg!(debug_assertions) { &mut self.watched().free[index] } else { &mut self.free[index] }
    }

    /// Makes sure that there is a free piece for `size` bytes where compiled code looks for it, and
    /// returns the first one. It stays there.
    pub fn ready(&mut self, size: usize) -> *mut u8 {
        let index = size.div_ceil(STEP);
        if self.free[index].is_null() {
            // In a debug build, only this puts pieces there. Compiled code finds the second one by
            // itself, as it does with most of them otherwise.
            for _ in 0..if cfg!(debug_assertions) { 2 } else { 1 } {
                let piece = self.get(size).cast::<Free>();
                // SAFETY: every piece has room for an address, and nobody else uses this one.
                unsafe { (*piece).next = self.free[index] };
                self.free[index] = piece;
            }
        }
        self.free[index].cast()
    }

    /// Memory for `size` bytes, aligned to 16. Its contents are undefined.
    #[inline]
    pub fn get(&mut self, size: usize) -> *mut u8 {
        if size > LARGEST {
            return self.large(size).unwrap_or_else(|| handle_alloc_error(layout(size)));
        }
        let index = size.div_ceil(STEP);
        let first = *self.first(index);
        if first.is_null() {
            let new = self.cut(index * STEP);
            return self.note(new);
        }
        // SAFETY: only `give_back` puts pieces on the list, and it writes this first.
        *self.first(index) = unsafe { (*first).next };
        self.note(first.cast())
    }

    /// The same for a size that the program chose, which can be more than there is.
    #[inline]
    pub fn try_get(&mut self, size: usize) -> Option<*mut u8> {
        if size > LARGEST { self.large(size) } else { Some(self.get(size)) }
    }

    /// The same with zeros everywhere. Large pieces only take up space where they are touched.
    pub fn try_get_zeros(&mut self, size: usize) -> Option<*mut u8> {
        if size > LARGEST {
            // SAFETY: the size isn't zero.
            return self.system(unsafe { alloc_zeroed(layout(size)) });
        }
        let memory = self.get(size);
        // SAFETY: there is room for this much, and nothing else accesses it.
        unsafe { memory.write_bytes(0, size) };
        Some(memory)
    }

    /// Memory from the system, if it has that much.
    fn large(&mut self, size: usize) -> Option<*mut u8> {
        // SAFETY: the size isn't zero.
        self.system(unsafe { alloc(layout(size)) })
    }

    fn system(&mut self, memory: *mut u8) -> Option<*mut u8> {
        (!memory.is_null()).then(|| self.note(memory))
    }

    /// Returns memory of another size with the same contents, as far as they fit. The old memory is
    /// given back, unless there isn't enough for the new one. `memory` can be null if `old` is 0.
    pub fn resize(&mut self, memory: *mut u8, old: usize, new: usize) -> Option<*mut u8> {
        if old > LARGEST && new > LARGEST {
            // SAFETY: `large` made it with the same layout.
            let moved = unsafe { realloc(memory, layout(old), new) };
            if moved.is_null() {
                return None;
            }
            self.forget(memory);
            return Some(self.note(moved));
        }
        self.replace(memory, old.min(new), old, new)
    }

    /// Like [`Heap::resize`], but only with the first `used` bytes of the contents, and always at
    /// another address. When a program uses large pieces of the same sizes again and again, macOS
    /// only reuses their memory if each of them was new. Otherwise, it keeps all of them.
    pub fn replace(&mut self, memory: *mut u8, used: usize, old: usize, new: usize) -> Option<*mut u8> {
        let moved = self.try_get(new)?;
        if old > 0 {
            // SAFETY: both pieces are large enough, and the caller gives up the old one.
            unsafe {
                if used <= FEW_BLOCKS * STEP {
                    // Every piece consists of whole blocks. A call would take longer than this.
                    let (from, to) = (memory.cast::<Block>(), moved.cast::<Block>());
                    (0..used.div_ceil(STEP)).for_each(|index| to.add(index).write(from.add(index).read()));
                } else {
                    moved.copy_from_nonoverlapping(memory, used);
                }
                self.give_back(memory, old);
            }
        }
        Some(moved)
    }

    #[inline(always)]
    fn forget(&mut self, memory: *mut u8) {
        if cfg!(debug_assertions) {
            let known = self.watched().used.remove(&(memory as usize));
            assert!(known, "this memory was given back twice");
        }
    }

    /// Takes a piece that was never used.
    fn cut(&mut self, size: usize) -> *mut u8 {
        if self.next + size > self.end {
            self.chunk = (self.chunk * 2).clamp(FIRST_CHUNK, LAST_CHUNK);
            let chunk = Mapping::new(self.chunk).keep();
            (self.next, self.end) = (chunk.start, chunk.end);
        }
        let start = self.next;
        self.next += size;
        start as *mut u8
    }

    /// Takes back what [`Heap::get`] returned for the same size.
    ///
    /// # Safety
    /// The memory must not be used any more.
    #[inline]
    pub unsafe fn give_back(&mut self, memory: *mut u8, size: usize) {
        self.forget(memory);
        if size > LARGEST {
            // SAFETY: `large` made it with the same layout.
            return unsafe { dealloc(memory, layout(size)) };
        }
        if cfg!(debug_assertions) {
            // SAFETY: the caller gave up the memory. The pattern exposes code that still reads it.
            unsafe { memory.write_bytes(0xDD, size) };
        }
        let (memory, first) = (memory.cast::<Free>(), self.first(size.div_ceil(STEP)));
        // SAFETY: every piece has room for an address, and the caller gave up this one.
        unsafe { (*memory).next = *first };
        *first = memory;
    }
}

fn layout(size: usize) -> Layout {
    Layout::from_size_align(size, STEP).expect("nothing is that large")
}
