//! Memory that is initialized from the start to the end.

use core::mem::MaybeUninit;

pub struct Room<'r> {
    all: &'r mut [MaybeUninit<u8>],
    /// The number of initialized bytes at the start.
    used: usize,
}

impl<'r> Room<'r> {
    pub fn new(all: &'r mut [MaybeUninit<u8>]) -> Room<'r> {
        Room { all, used: 0 }
    }

    pub fn push(&mut self, bytes: &[u8]) {
        self.free()[..bytes.len()].write_copy_of_slice(bytes);
        self.used += bytes.len();
    }

    /// The part that isn't initialized.
    pub fn free(&mut self) -> &mut [MaybeUninit<u8>] {
        &mut self.all[self.used..]
    }

    /// Notes that the next bytes are initialized.
    ///
    /// # Safety
    /// This many bytes must have been written at the start of [`Room::free`].
    pub unsafe fn note(&mut self, count: usize) {
        self.used += count;
    }

    /// Fills all of it with zeros.
    pub fn zeros(&mut self) -> &mut [u8] {
        self.all.fill(MaybeUninit::new(0));
        self.used = self.all.len();
        // SAFETY: every byte is initialized at this point.
        unsafe { self.all.assume_init_mut() }
    }

    pub fn is_full(&self) -> bool {
        self.used == self.all.len()
    }

    /// The initialized part.
    pub fn filled(&self) -> &[u8] {
        // SAFETY: `used` only grows when these bytes were written.
        unsafe { self.all[..self.used].assume_init_ref() }
    }
}
