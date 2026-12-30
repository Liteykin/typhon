//! Things that a program only knows by their numbers.

use alloc::vec::Vec;

/// A number that is free again goes to the next one.
pub struct Slots<T>(Vec<Option<T>>);

impl<T> Default for Slots<T> {
    fn default() -> Self {
        Slots(Vec::new())
    }
}

impl<T> Slots<T> {
    pub fn add(&mut self, new: T) -> i64 {
        let free = self.0.iter().position(Option::is_none).unwrap_or(self.0.len());
        if free == self.0.len() {
            self.0.push(None);
        }
        self.0[free] = Some(new);
        free as i64
    }

    pub fn at(&mut self, number: i64) -> &mut T {
        self.0[number as usize].as_mut().expect("it is there until its end")
    }

    /// Takes it out, until something else gets the number.
    pub fn take(&mut self, number: i64) -> Option<T> {
        self.0[number as usize].take()
    }

    pub fn put_back(&mut self, number: i64, old: T) {
        self.0[number as usize] = Some(old);
    }
}
