//! The memory for objects.
//!
//! Small pieces come from lists of free pieces, one list for each size, so getting one and giving
//! it back takes a few instructions. A program has a single heap and a single thread, so no locks
//! are needed.

use crate::clib;
use crate::memory::Mapping;
use alloc::alloc::{Layout, handle_alloc_error};
use alloc::boxed::Box;
use alloc::collections::BTreeSet;
use alloc::vec::Vec;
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
    /// Only a program that runs inside the compiler has to return its memory to the process.
    storage: Option<Box<Storage>>,
}

#[derive(Default)]
struct Storage {
    chunks: Vec<Mapping>,
    /// Large pieces can outlive the stack if the program stops early. The C allocator
    /// already knows their sizes, so each entry only needs an address.
    large: BTreeSet<usize>,
    /// Only debug builds also check that the program gives back the small pieces.
    small: Option<Box<Watched>>,
}

impl Drop for Storage {
    fn drop(&mut self) {
        for &address in &self.large {
            // SAFETY: only live allocations from the C allocator remain.
            unsafe { clib::free(address as *mut _) };
        }
    }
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
        Heap { free: [null_mut(); SIZES], next: 0, end: 0, chunk: 0, storage: None }
    }

    /// The offset of the address of the first free piece for so many bytes.
    pub fn place_of_free(size: usize) -> Option<usize> {
        let index = size.div_ceil(STEP);
        (size <= LARGEST).then_some(offset_of!(Heap, free) + index * size_of::<*mut Free>())
    }

    /// The number of pieces in use, in a debug build.
    pub fn used(&self) -> usize {
        let Some(storage) = &self.storage else { return 0 };
        // Compiled code always takes the first of two that are ready, but maybe not the second.
        let ready = self.free.iter().filter(|first| !first.is_null()).count();
        storage.large.len() + storage.small.as_ref().map_or(0, |small| small.used.len() - ready)
    }

    /// Whether this is the address of a piece in use, in a debug build.
    pub fn has(&self, address: usize) -> bool {
        self.storage.as_ref().is_some_and(|storage| {
            storage.large.contains(&address)
                || storage.small.as_ref().is_some_and(|small| small.used.contains(&address))
        })
    }

    fn watched(&mut self) -> &mut Watched {
        self.storage
            .get_or_insert_default()
            .small
            .get_or_insert_with(|| Box::new(Watched { used: BTreeSet::new(), free: [null_mut(); SIZES] }))
    }

    #[inline(always)]
    fn tracked(&mut self, size: usize) -> Option<&mut BTreeSet<usize>> {
        if cfg!(standalone) {
            None
        } else if size > LARGEST {
            Some(&mut self.storage.get_or_insert_default().large)
        } else if cfg!(debug_assertions) {
            Some(&mut self.watched().used)
        } else {
            None
        }
    }

    #[inline(always)]
    fn note(&mut self, memory: *mut u8, size: usize) -> *mut u8 {
        if let Some(used) = self.tracked(size) {
            used.insert(memory as usize);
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
            return self.note(new, size);
        }
        // SAFETY: only `give_back` puts pieces on the list, and it writes this first.
        *self.first(index) = unsafe { (*first).next };
        self.note(first.cast(), size)
    }

    /// The same for a size that the program chose, which can be more than there is.
    #[inline]
    pub fn try_get(&mut self, size: usize) -> Option<*mut u8> {
        if size > LARGEST { self.large(size) } else { Some(self.get(size)) }
    }

    /// The same with zeros everywhere. Large pieces only take up space where they are touched.
    pub fn try_get_zeros(&mut self, size: usize) -> Option<*mut u8> {
        if size > LARGEST {
            // SAFETY: the size isn't zero. The C allocator aligns memory to 16 bytes.
            return self.system(unsafe { clib::calloc(1, size) }.cast(), size);
        }
        let memory = self.get(size);
        // SAFETY: there is room for this much, and nothing else accesses it.
        unsafe { memory.write_bytes(0, size) };
        Some(memory)
    }

    /// Memory from the system, if it has that much.
    fn large(&mut self, size: usize) -> Option<*mut u8> {
        // SAFETY: the size isn't zero. The C allocator aligns memory to 16 bytes.
        self.system(unsafe { clib::malloc(size) }.cast(), size)
    }

    fn system(&mut self, memory: *mut u8, size: usize) -> Option<*mut u8> {
        (!memory.is_null()).then(|| self.note(memory, size))
    }

    /// Returns memory of another size with the same contents, as far as they fit. The old memory is
    /// given back, unless there isn't enough for the new one. `memory` can be null if `old` is 0.
    pub fn resize(&mut self, memory: *mut u8, old: usize, new: usize) -> Option<*mut u8> {
        if old > LARGEST && new > LARGEST {
            // SAFETY: this is a live allocation from the C allocator, and the size isn't zero.
            let moved = unsafe { clib::realloc(memory.cast(), new) }.cast::<u8>();
            if moved.is_null() {
                return None;
            }
            self.forget(memory, old);
            return Some(self.note(moved, new));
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
    fn forget(&mut self, memory: *mut u8, size: usize) {
        if let Some(used) = self.tracked(size) {
            assert!(used.remove(&(memory as usize)), "this memory was given back twice");
        }
    }

    /// Takes a piece that was never used.
    fn cut(&mut self, size: usize) -> *mut u8 {
        if self.next + size > self.end {
            self.chunk = (self.chunk * 2).clamp(FIRST_CHUNK, LAST_CHUNK);
            let chunk = Mapping::new(self.chunk);
            let range = chunk.range();
            (self.next, self.end) = (range.start, range.end);
            if cfg!(standalone) {
                chunk.keep();
            } else {
                self.storage.get_or_insert_default().chunks.push(chunk);
            }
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
        self.forget(memory, size);
        if size > LARGEST {
            // SAFETY: this is a live allocation from the C allocator.
            return unsafe { clib::free(memory.cast()) };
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

#[cfg(test)]
mod tests {
    use super::{LARGEST, STEP};
    use crate::Machine;

    #[test]
    fn the_machine_owns_only_live_allocations() {
        let mut machine = Machine::new(0, &[]);
        let heap = &mut machine.context().heap;
        let small = heap.get(STEP);
        assert_eq!(heap.storage.as_ref().unwrap().chunks.len(), 1);
        let large = heap.resize(small, STEP, 2 * LARGEST).unwrap();
        assert!(!heap.has(small as usize));
        let grown = heap.resize(large, 2 * LARGEST, 4 * LARGEST).unwrap();
        assert!(heap.has(grown as usize));
        assert_eq!(heap.used(), 1);
        let _small = heap.resize(grown, 4 * LARGEST, STEP).unwrap();
        assert!(!heap.has(grown as usize));
        // When the program stops early, both kinds of memory can still be in use.
        let other = heap.try_get_zeros(2 * LARGEST).unwrap();
        assert!(heap.has(other as usize));
    }
}
